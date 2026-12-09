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
const MAX_SOURCE_BYTES: u64 = 1024 * 1024;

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
            schema: Arc::new(Schema::new(vec![
                Field::new("x", DataType::Float64, false),
                Field::new("y", DataType::Float64, false),
                Field::new("z", DataType::Float64, false),
                Field::new("classification", DataType::UInt8, false),
            ])),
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
mod tests {
    use super::*;
    use std::io::Cursor;

    // Independently decoded from the raw-integer table in Lesson 004a.
    const ROWS: [([f64; 3], u8); 5] = [
        ([1000.0, -2000.0, 100.0], 2),
        ([1001.0, -1999.0, 101.0], 2),
        ([1001.0, -1999.0, 101.0], 2),
        ([1002.0, -1998.0, 102.0], 3),
        ([1002.25, -1999.0, 101.0], 2),
    ];

    fn fixture(rows: &[([f64; 3], u8)]) -> Vec<u8> {
        let mut builder = las::Builder::from((1, 4));
        builder.point_format = las::point::Format::new(6).unwrap();
        builder.transforms = las::Vector {
            x: las::Transform {
                scale: 0.25,
                offset: 1000.0,
            },
            y: las::Transform {
                scale: 0.25,
                offset: -2000.0,
            },
            z: las::Transform {
                scale: 0.25,
                offset: 100.0,
            },
        };
        let mut writer =
            las::Writer::new(Cursor::new(Vec::new()), builder.into_header().unwrap()).unwrap();
        for &(xyz, class) in rows {
            writer
                .write_point(las::Point {
                    x: xyz[0],
                    y: xyz[1],
                    z: xyz[2],
                    classification: las::point::Classification::new(class).unwrap(),
                    gps_time: Some(0.0),
                    ..Default::default()
                })
                .unwrap();
        }
        writer.into_inner().unwrap().into_inner()
    }

    fn from_bytes(bytes: Vec<u8>) -> Result<LocalPointReader> {
        LocalPointReader::from_read(Cursor::new(bytes), None)
    }

    fn rewrite_header(bytes: Vec<u8>, change: impl FnOnce(&mut las::raw::Header)) -> Vec<u8> {
        let mut cursor = Cursor::new(bytes);
        let mut raw = las::raw::Header::read_from(&mut cursor).unwrap();
        change(&mut raw);
        cursor.rewind().unwrap();
        raw.write_to(&mut cursor).unwrap();
        cursor.into_inner()
    }

    fn rows(batch: &RecordBatch) -> Vec<([f64; 3], u8)> {
        let coordinates: Vec<_> = (0..3)
            .map(|axis| {
                batch
                    .column(axis)
                    .as_any()
                    .downcast_ref::<Float64Array>()
                    .unwrap()
            })
            .collect();
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .unwrap();
        for column in batch.columns() {
            assert_eq!(column.null_count(), 0);
        }
        (0..batch.num_rows())
            .map(|row| {
                (
                    [
                        coordinates[0].value(row),
                        coordinates[1].value(row),
                        coordinates[2].value(row),
                    ],
                    classes.value(row),
                )
            })
            .collect()
    }

    #[test]
    fn exact_rows_schema_metadata_and_batch_boundaries() {
        let expected_schema = Schema::new(vec![
            Field::new("x", DataType::Float64, false),
            Field::new("y", DataType::Float64, false),
            Field::new("z", DataType::Float64, false),
            Field::new("classification", DataType::UInt8, false),
        ]);
        for size in [1, 2, 10, MAX_BATCH_SIZE] {
            let mut reader = from_bytes(fixture(&ROWS)).unwrap();
            assert_eq!(reader.schema().as_ref(), &expected_schema);
            let metadata = reader.metadata();
            assert_eq!(metadata.las_version, (1, 4));
            assert_eq!(metadata.point_format, 6);
            assert_eq!(metadata.declared_point_count, 5);
            assert_eq!(metadata.scales, [0.25; 3]);
            assert_eq!(metadata.offsets, [1000.0, -2000.0, 100.0]);
            assert!(metadata.source_path.is_none());
            assert!(metadata.crs_vlrs.is_empty());
            let mut lengths = Vec::new();
            let mut actual = Vec::new();
            while let Some(batch) = reader.next_batch(size).unwrap() {
                assert_eq!(batch.schema(), reader.schema());
                assert!((1..=size).contains(&batch.num_rows()));
                lengths.push(batch.num_rows());
                actual.extend(rows(&batch));
            }
            assert_eq!(actual, ROWS);
            if size == 2 {
                assert_eq!(lengths, [2, 2, 1]);
            }
            assert!(reader.next_batch(size).unwrap().is_none());
        }
    }

    #[test]
    fn earlier_batch_and_cloned_metadata_survive_reader_progress_and_drop() {
        let (first, metadata) = {
            let mut reader = from_bytes(fixture(&ROWS)).unwrap();
            let first = reader.next_batch(2).unwrap().unwrap();
            let metadata = reader.metadata().clone();
            assert_eq!(rows(&reader.next_batch(10).unwrap().unwrap()), ROWS[2..]);
            assert!(reader.next_batch(1).unwrap().is_none());
            (first, metadata)
        };
        assert_eq!(rows(&first), ROWS[..2]);
        assert_eq!(metadata.scales, [0.25; 3]);
    }

    #[test]
    fn invalid_requests_do_not_advance_and_remain_invalid_at_eof() {
        let mut reader = from_bytes(fixture(&ROWS)).unwrap();
        for size in [0, MAX_BATCH_SIZE + 1, usize::MAX] {
            assert!(matches!(
                reader.next_batch(size),
                Err(DataFusionError::Plan(_))
            ));
        }
        assert_eq!(rows(&reader.next_batch(1).unwrap().unwrap()), ROWS[..1]);
        assert!(matches!(
            reader.next_batch(0),
            Err(DataFusionError::Plan(_))
        ));
        assert_eq!(rows(&reader.next_batch(10).unwrap().unwrap()), ROWS[1..]);
        for size in [0, MAX_BATCH_SIZE + 1] {
            assert!(matches!(
                reader.next_batch(size),
                Err(DataFusionError::Plan(_))
            ));
        }
        assert!(reader.next_batch(1).unwrap().is_none());
    }

    #[test]
    fn valid_empty_retains_schema_but_empty_bytes_are_an_error() {
        let mut reader = from_bytes(fixture(&[])).unwrap();
        assert_eq!(
            reader.schema(),
            from_bytes(fixture(&ROWS)).unwrap().schema()
        );
        assert_eq!(reader.metadata().declared_point_count, 0);
        assert!(reader.next_batch(2).unwrap().is_none());
        assert!(matches!(
            reader.next_batch(0),
            Err(DataFusionError::Plan(_))
        ));
        assert!(reader.next_batch(2).unwrap().is_none());
        assert!(matches!(
            from_bytes(Vec::new()),
            Err(DataFusionError::External(_))
        ));
        assert!(matches!(
            from_bytes(vec![0; 375]),
            Err(DataFusionError::External(_))
        ));
    }

    #[test]
    fn classification_preserves_all_bytes_including_overlap_code() {
        let mut cursor = Cursor::new(fixture(&[(ROWS[0].0, 2); 256]));
        let raw_header = las::raw::Header::read_from(&mut cursor).unwrap();
        cursor.set_position(u64::from(raw_header.offset_to_point_data));
        let format = las::point::Format::new(6).unwrap();
        for class in 0..=255u8 {
            let start = cursor.position();
            let mut point = las::raw::Point::read_from(&mut cursor, &format).unwrap();
            // Use library raw APIs so the Classification enum cannot normalize 12.
            point.flags = las::raw::point::Flags::ThreeByte(0, 0, class);
            cursor.set_position(start);
            point.write_to(&mut cursor, &format).unwrap();
        }
        let mut reader = from_bytes(cursor.into_inner()).unwrap();
        let actual = rows(&reader.next_batch(1024).unwrap().unwrap());
        assert_eq!(
            actual.iter().map(|row| row.1).collect::<Vec<_>>(),
            (0..=255u8).collect::<Vec<_>>()
        );
        assert!(actual.iter().all(|row| row.0 == ROWS[0].0));
    }

    #[test]
    fn truncated_block_is_not_a_successful_prefix_and_failure_is_terminal() {
        for first_size in [0, 2] {
            let mut bytes = fixture(&ROWS);
            bytes.pop();
            let mut reader = from_bytes(bytes).unwrap();
            if first_size != 0 {
                assert_eq!(
                    rows(&reader.next_batch(first_size).unwrap().unwrap()),
                    ROWS[..first_size]
                );
            }
            let error = reader.next_batch(10).unwrap_err();
            match error {
                DataFusionError::External(cause) => {
                    assert!(
                        matches!(cause.downcast_ref::<las::Error>(), Some(las::Error::Io(error)) if error.kind() == std::io::ErrorKind::UnexpectedEof)
                    );
                }
                other => panic!("expected decoder I/O failure, got {other}"),
            }
            for size in [0, MAX_BATCH_SIZE + 1] {
                assert!(matches!(
                    reader.next_batch(size),
                    Err(DataFusionError::Plan(_))
                ));
            }
            assert!(matches!(
                reader.next_batch(1),
                Err(DataFusionError::Execution(_))
            ));
            assert!(matches!(
                reader.next_batch(10),
                Err(DataFusionError::Execution(_))
            ));
        }
    }

    #[test]
    fn invalid_transforms_are_rejected_before_decoding() {
        for value in [0.0, -0.25, f64::NAN, f64::INFINITY] {
            let bytes = rewrite_header(fixture(&ROWS), |raw| raw.x_scale_factor = value);
            assert!(matches!(
                from_bytes(bytes),
                Err(DataFusionError::Execution(_))
            ));
        }
        for value in [f64::NAN, f64::NEG_INFINITY] {
            let bytes = rewrite_header(fixture(&ROWS), |raw| raw.z_offset = value);
            assert!(matches!(
                from_bytes(bytes),
                Err(DataFusionError::Execution(_))
            ));
        }
    }

    #[test]
    fn finite_transform_can_overflow_a_row_and_poison_the_reader() {
        let bytes = rewrite_header(fixture(&ROWS), |raw| raw.x_scale_factor = f64::MAX);
        let mut reader = from_bytes(bytes).unwrap();
        assert!(
            matches!(reader.next_batch(2), Err(DataFusionError::Execution(message)) if message.contains("finite"))
        );
        assert!(
            matches!(reader.next_batch(1), Err(DataFusionError::Execution(message)) if message.contains("previously failed"))
        );
    }

    #[test]
    fn preflight_rejects_unsupported_format_size_and_overflow() {
        let bytes = rewrite_header(fixture(&ROWS), |raw| raw.point_data_record_format = 0);
        assert!(matches!(
            from_bytes(bytes),
            Err(DataFusionError::NotImplemented(_))
        ));
        assert!(matches!(
            from_bytes(vec![0; MAX_SOURCE_BYTES as usize + 1]),
            Err(DataFusionError::NotImplemented(_))
        ));
        let bytes = rewrite_header(fixture(&ROWS), |raw| {
            raw.number_of_point_records = 0;
            raw.large_file.as_mut().unwrap().number_of_point_records = u64::MAX;
        });
        assert!(
            matches!(from_bytes(bytes), Err(DataFusionError::NotImplemented(message)) if message.contains("overflows"))
        );
    }
}
