//! Bounded, read-only LAS decoding into owned Arrow batches in native coordinates.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::error::{DataFusionError, Result};

/// Maximum supported number of rows requested in one batch.
pub const MAX_BATCH_SIZE: usize = 1024;
pub(crate) const MAX_SOURCE_BYTES: u64 = 1024 * 1024;

/// The four non-null output columns shared by the LAS and COPC sources.
pub(crate) fn point_schema() -> SchemaRef {
    Arc::new(Schema::new(vec![
        Field::new("x", DataType::Float64, false),
        Field::new("y", DataType::Float64, false),
        Field::new("z", DataType::Float64, false),
        Field::new("classification", DataType::UInt8, false),
    ]))
}

/// Source interpretation retained separately from the four Arrow columns.
///
/// Scales/offsets are original X/Y/Z transforms, already applied to output values.
/// CRS records retain opaque bytes and identifiers; units and CRS axis semantics
/// remain unknown. No reprojection, unit conversion or axis reordering occurs.
#[derive(Debug, Clone)]
pub struct CoordinateMetadata {
    /// Supplied path, not a content identity; absent for private in-memory tests.
    pub source_path: Option<PathBuf>,
    pub las_version: (u8, u8),
    pub point_format: u8,
    pub declared_point_count: u64,
    pub scales: [f64; 3],
    pub offsets: [f64; 3],
    /// All regular LASF_Projection VLRs, without parsing or text normalization.
    pub crs_vlrs: Vec<las::Vlr>,
}

/// Synchronous reader for local regular files up to 1 MiB, LAS 1.4 format 6.
///
/// Compression, extra record bytes and EVLRs are unsupported. Output is exactly
/// non-null Float64 x/y/z and UInt8 classification, preserving file order and
/// duplicate occurrences. Classification is the original byte, not an enum label.
/// The caller must keep the source immutable while reading. No SQL or runtime is
/// required; this small-source boundary is not a complete LAS conformance check.
pub struct LocalPointReader {
    reader: las::Reader,
    metadata: CoordinateMetadata,
    schema: SchemaRef,
    remaining: u64,
    failed: bool,
}

impl LocalPointReader {
    /// Open an existing source read-only, preserving its supplied path.
    ///
    /// Unsupported shape/size returns NotImplemented, invalid transforms return
    /// Execution, and I/O/decoder failures return External with their cause.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !std::fs::metadata(path).map_err(external)?.is_file() {
            return Err(DataFusionError::NotImplemented(
                "reader requires a local regular file".into(),
            ));
        }
        let file = File::open(path).map_err(external)?;
        Self::from_read(BufReader::new(file), Some(path.to_path_buf()))
    }

    fn from_read<R: Read + Seek + Send + Sync + 'static>(
        mut source: R,
        source_path: Option<PathBuf>,
    ) -> Result<Self> {
        let source_size = source.seek(SeekFrom::End(0)).map_err(external)?;
        if source_size > MAX_SOURCE_BYTES {
            return Err(DataFusionError::NotImplemented(
                "reader source exceeds 1 MiB".into(),
            ));
        }
        source.rewind().map_err(external)?;
        // High-level Header::new may upgrade inconsistent declared versions.
        let raw = las::raw::Header::read_from(&mut source).map_err(external)?;
        let version = las::Version::new(1, 4);
        let point_offset = u64::from(raw.offset_to_point_data);
        if raw.version != version
            || raw.point_data_record_format != 6
            || raw.point_data_record_length != 30
            || raw.header_size != version.header_size()
            || point_offset < u64::from(raw.header_size)
            || point_offset > source_size
            || raw.evlr.is_some()
        {
            return Err(DataFusionError::NotImplemented(
                "expected LAS 1.4 format 6, 30-byte records, no EVLRs, and valid header offsets"
                    .into(),
            ));
        }
        let declared_point_count = if raw.number_of_point_records != 0 {
            u64::from(raw.number_of_point_records)
        } else {
            raw.large_file
                .map_or(0, |file| file.number_of_point_records)
        };
        // Check arithmetic before the decoder computes this offset internally.
        declared_point_count
            .checked_mul(u64::from(raw.point_data_record_length))
            .and_then(|bytes| point_offset.checked_add(bytes))
            .ok_or_else(|| {
                DataFusionError::NotImplemented("point data offset overflows u64".into())
            })?;
        let scales = [raw.x_scale_factor, raw.y_scale_factor, raw.z_scale_factor];
        let offsets = [raw.x_offset, raw.y_offset, raw.z_offset];
        if scales
            .iter()
            .any(|scale| !scale.is_finite() || *scale <= 0.0)
            || offsets.iter().any(|offset| !offset.is_finite())
        {
            return Err(DataFusionError::Execution(
                "coordinate scales must be finite and positive; offsets must be finite".into(),
            ));
        }
        source.rewind().map_err(external)?;
        let reader = las::Reader::new(source).map_err(external)?;
        let header = reader.header();
        if header.version() != version
            || *header.point_format() != las::point::Format::new(6).map_err(external)?
            || header.vlrs().iter().any(|vlr| vlr.user_id == "copc")
        {
            return Err(DataFusionError::NotImplemented(
                "reader header interpretation or COPC metadata is unsupported".into(),
            ));
        }
        let metadata = CoordinateMetadata {
            source_path,
            las_version: (1, 4),
            point_format: 6,
            declared_point_count,
            scales,
            offsets,
            crs_vlrs: header
                .vlrs()
                .iter()
                .filter(|vlr| vlr.user_id == "LASF_Projection")
                .cloned()
                .collect(),
        };
        Ok(Self {
            reader,
            metadata,
            schema: point_schema(),
            remaining: declared_point_count,
            failed: false,
        })
    }

    /// Share the declared schema, even for an empty, exhausted or failed source.
    pub fn schema(&self) -> SchemaRef {
        Arc::clone(&self.schema)
    }

    /// Borrow preserved metadata; clone it if it must outlive this reader.
    pub fn metadata(&self) -> &CoordinateMetadata {
        &self.metadata
    }

    /// Return at most batch_size owned rows, or stable None at declared EOF.
    ///
    /// Requests outside 1..=1024 return Plan before any progress, even at EOF or
    /// after failure. Column reservation failure returns ResourcesExhausted before
    /// reading and is retryable. Once a read/row/Arrow error occurs, discard that
    /// whole batch and permanently fail: later valid requests return Execution.
    /// Retaining all returned batches uses O(total rows) memory; per-call row
    /// storage is O(batch_size). No full-file buffering or filtering occurs.
    pub fn next_batch(&mut self, batch_size: usize) -> Result<Option<RecordBatch>> {
        if !(1..=MAX_BATCH_SIZE).contains(&batch_size) {
            return Err(DataFusionError::Plan(format!(
                "batch size must be in 1..={MAX_BATCH_SIZE}"
            )));
        }
        if self.failed {
            return Err(DataFusionError::Execution(
                "reader previously failed; reopen the source to retry".into(),
            ));
        }
        let count = self.remaining.min(batch_size as u64) as usize;
        if count == 0 {
            return Ok(None);
        }
        let mut x = Vec::<f64>::new();
        let mut y = Vec::<f64>::new();
        let mut z = Vec::<f64>::new();
        let mut classes = Vec::<u8>::new();
        for column in [&mut x, &mut y, &mut z] {
            column.try_reserve_exact(count).map_err(|error| {
                DataFusionError::ResourcesExhausted(format!(
                    "coordinate allocation failed: {error}"
                ))
            })?;
        }
        classes.try_reserve_exact(count).map_err(|error| {
            DataFusionError::ResourcesExhausted(format!(
                "classification allocation failed: {error}"
            ))
        })?;
        // Latch failure before consuming input; clear only after a complete batch.
        self.failed = true;
        let points = self.reader.read_points(count as u64).map_err(external)?;
        for (((px, py), pz), class) in points
            .x()
            .zip(points.y())
            .zip(points.z())
            .zip(points.classification())
        {
            if ![px, py, pz].iter().all(|value| value.is_finite()) {
                return Err(DataFusionError::Execution(
                    "decoded coordinates must be finite".into(),
                ));
            }
            x.push(px);
            y.push(py);
            z.push(pz);
            classes.push(class);
        }
        let batch = RecordBatch::try_new(
            self.schema(),
            vec![
                Arc::new(Float64Array::from(x)),
                Arc::new(Float64Array::from(y)),
                Arc::new(Float64Array::from(z)),
                Arc::new(UInt8Array::from(classes)),
            ],
        )?;
        self.remaining -= points.len() as u64;
        self.failed = false;
        Ok(Some(batch))
    }
}

fn external(error: impl std::error::Error + Send + Sync + 'static) -> DataFusionError {
    DataFusionError::External(Box::new(error))
}

#[cfg(test)]
mod tests;
