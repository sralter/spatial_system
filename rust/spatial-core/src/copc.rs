//! Conservative COPC candidate selection over copc-rs 0.5.0 (ADR 0003, Lesson 006b).
//!
//! Owns three small pieces and no COPC traversal or index:
//! - [`axis_bound`]: the accepted filter subset, `x|y|z >= / <= finite Float64`.
//! - [`query_bounds`]: intersects those bounds and clamps them into the root cube.
//! - [`inspect`] and [`scan`]: validate a small single-page COPC source, then let
//!   copc-rs select hierarchy nodes and decode every level of the chosen candidates.
//!
//! Candidates may include non-matching points; the caller's DataFusion residual
//! filter decides the exact answer. copc-rs unwraps decoder errors inside its
//! iterator, so every copc-rs call runs under `catch_unwind` and a panic becomes a
//! query error; the default panic hook still prints the panic to stderr.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use copc_rs::{Bounds, BoundsSelection, CopcReader, LodSelection, Vector};
use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::arrow::datatypes::SchemaRef;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::ScalarValue;
use datafusion::error::{DataFusionError, Result};
use datafusion::logical_expr::{Expr, Operator};

use crate::reader::{CoordinateMetadata, MAX_SOURCE_BYTES};

const AXES: [&str; 3] = ["x", "y", "z"];
/// Bytes per COPC hierarchy entry: key (4 × i32), offset u64, byte size i32, count i32.
const ENTRY_BYTES: usize = 32;
/// Offset of `root_hier_size` (u64) inside the 160-byte COPC info VLR.
const ROOT_HIER_SIZE_AT: usize = 48;

/// Closed native-frame octree root cube: `centre ± halfsize` on every axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RootCube {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// One accepted bound extracted from a filter: `axis >= value` or `axis <= value`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AxisBound {
    pub axis: usize,
    pub lower: bool,
    pub value: f64,
}

/// Skipped-work evidence for one scan, at the layers accepted in 006a §6.
///
/// Neither byte count is file-system or disk I/O: they are what the copc-rs/laz
/// decoder requested from its `Read` after the header and hierarchy were loaded.
/// A `BufReader<File>` underneath may read the file in coarser blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopcScanStats {
    /// Whether a bounds selection was passed to copc-rs (false: full scan).
    pub bounded: bool,
    /// Points the source declares.
    pub declared_points: u64,
    /// Points copc-rs planned to decode from its selected nodes (`size_hint`).
    pub planned_points: u64,
    /// Rows copc-rs returned after its inclusive point filter; not a skip signal.
    pub candidate_rows: u64,
    /// Bytes the decoder requested while decoding points.
    pub requested_bytes: u64,
    /// `Read::read` calls the decoder made while decoding points.
    pub read_calls: u64,
    /// Monotonic wall time of this decode step, in nanoseconds: copc-rs open
    /// (header and hierarchy), pruning, point decode and batch building, including
    /// the caller's batch sink. Measured inside `copc::scan` (ADR 0004).
    pub decode_ns: u64,
    /// Arrow array memory (`get_array_memory_size`) of every batch this scan
    /// emitted, in bytes: engine data only, not process memory.
    pub arrow_bytes: u64,
    /// Monotonic wall time of the provider's revalidation before decoding, in
    /// nanoseconds. `None` when `copc::scan` is called without the provider.
    pub revalidate_ns: Option<u64>,
}

/// A validated small COPC source: coordinate metadata plus its root cube.
#[derive(Debug, Clone)]
pub(crate) struct CopcSource {
    pub coordinates: CoordinateMetadata,
    pub cube: RootCube,
}

/// Recognize exactly `col(x|y|z) >= Float64(finite)` or `<=`; anything else None.
///
/// DataFusion 56 already splits AND, coerces integer literals to Float64 and
/// normalizes BETWEEN, reversed operands and `NOT (x < c)` before offering filters
/// (observed in 006a). `>`, `<`, `=`, OR, casts, arithmetic and non-finite literals
/// stay unrecognized: NaN would become a raw bound that drops rows.
pub(crate) fn axis_bound(expr: &Expr) -> Option<AxisBound> {
    let Expr::BinaryExpr(binary) = expr else {
        return None;
    };
    let Expr::Column(column) = binary.left.as_ref() else {
        return None;
    };
    let axis = AXES.iter().position(|name| *name == column.name)?;
    let lower = match binary.op {
        Operator::GtEq => true,
        Operator::LtEq => false,
        _ => return None,
    };
    let Expr::Literal(ScalarValue::Float64(Some(value)), _) = binary.right.as_ref() else {
        return None;
    };
    value.is_finite().then_some(AxisBound {
        axis,
        lower,
        value: *value,
    })
}

/// Intersect every recognized bound in `filters` (unrecognized filters are ignored,
/// which only widens the box) and clamp the result into the root cube.
///
/// Returns None when no bound was recognized, meaning a full scan. Clamping is
/// conservative under the containment assumption (no point lies outside the root
/// cube) and keeps copc-rs's raw conversion in range. A contradictory box
/// (min > max) is passed through: copc-rs then returns no rows.
pub(crate) fn query_bounds(cube: &RootCube, filters: &[Expr]) -> Option<Bounds> {
    let mut min = cube.min;
    let mut max = cube.max;
    let mut any = false;
    for bound in filters.iter().filter_map(axis_bound) {
        any = true;
        let value = bound
            .value
            .clamp(cube.min[bound.axis], cube.max[bound.axis]);
        if bound.lower {
            min[bound.axis] = min[bound.axis].max(value);
        } else {
            max[bound.axis] = max[bound.axis].min(value);
        }
    }
    any.then_some(Bounds {
        min: Vector {
            x: min[0],
            y: min[1],
            z: min[2],
        },
        max: Vector {
            x: max[0],
            y: max[1],
            z: max[2],
        },
    })
}

fn external(error: impl std::error::Error + Send + Sync + 'static) -> DataFusionError {
    DataFusionError::External(Box::new(error))
}

fn unsupported(message: &str) -> DataFusionError {
    DataFusionError::NotImplemented(format!("COPC source: {message}"))
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-text panic payload")
}

/// Run copc-rs work, converting a panic into an Execution error. The closure owns
/// its reader, so a panicking reader is dropped rather than reused.
fn guarded<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| {
        Err(DataFusionError::Execution(format!(
            "COPC reader panicked and was discarded: {}",
            panic_message(payload.as_ref())
        )))
    })
}

/// Validate a local COPC file without decoding points; see [`inspect_read`].
pub(crate) fn inspect(path: &Path) -> Result<CopcSource> {
    if !std::fs::metadata(path).map_err(external)?.is_file() {
        return Err(unsupported("requires a local regular file"));
    }
    let open = || Ok(BufReader::new(File::open(path).map_err(external)?));
    inspect_read(open, Some(path.to_path_buf()))
}

/// Validate a small COPC source with the project's las 0.11 reader first, then
/// copc-rs, and return its metadata and root cube.
///
/// Accepts LAS 1.4, compressed point format 6 with 30-byte records, at most 1 MiB,
/// finite positive scales, finite offsets and one hierarchy page whose point counts
/// sum to the declared count. A multi-page hierarchy is NotImplemented: copc-rs
/// 0.5.0 appears to seek child pages incorrectly (ADR 0003), so this check runs
/// before copc-rs follows any page pointer. `open` must return a fresh reader over
/// the same immutable bytes each time; it is called once per decoder.
pub(crate) fn inspect_read<R: Read + Seek + Send + Sync + 'static>(
    open: impl Fn() -> Result<R>,
    source_path: Option<PathBuf>,
) -> Result<CopcSource> {
    let mut source = open()?;
    let size = source.seek(SeekFrom::End(0)).map_err(external)?;
    if size > MAX_SOURCE_BYTES {
        return Err(unsupported("source exceeds 1 MiB"));
    }
    source.rewind().map_err(external)?;
    let raw = las::raw::Header::read_from(&mut source).map_err(external)?;
    let version = las::Version::new(1, 4);
    // Bit 7 marks LAZ compression; bit 6 is reserved and must be clear.
    if raw.version != version
        || raw.header_size != version.header_size()
        || raw.point_data_record_format != (6 | 0x80)
        || raw.point_data_record_length != 30
    {
        return Err(unsupported(
            "expected LAS 1.4 compressed point format 6 with 30-byte records",
        ));
    }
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
    let declared_points = raw
        .large_file
        .map_or(u64::from(raw.number_of_point_records), |file| {
            file.number_of_point_records
        });

    source.rewind().map_err(external)?;
    let header = guarded(move || {
        las::Reader::new(source)
            .map(|reader| reader.header().clone())
            .map_err(external)
    })?;
    // copc-rs keeps the last matching record, so inspect that same one.
    let find = |record_id: u16| {
        header
            .all_vlrs()
            .filter(|vlr| vlr.user_id.eq_ignore_ascii_case("copc") && vlr.record_id == record_id)
            .last()
    };
    let info = find(1).ok_or_else(|| unsupported("COPC info VLR not found"))?;
    let hierarchy = find(1000).ok_or_else(|| unsupported("COPC hierarchy EVLR not found"))?;
    let root_size = info
        .data
        .get(ROOT_HIER_SIZE_AT..ROOT_HIER_SIZE_AT + 8)
        .map(|bytes| u64::from_le_bytes(bytes.try_into().expect("8-byte slice")))
        .ok_or_else(|| unsupported("COPC info VLR is too short"))?;
    let root_page = usize::try_from(root_size)
        .ok()
        .filter(|size| size % ENTRY_BYTES == 0)
        .and_then(|size| hierarchy.data.get(..size))
        .ok_or_else(|| unsupported("root hierarchy page size is invalid"))?;
    let mut hierarchy_points = 0_u64;
    // The page size was checked to be a whole number of entries.
    for entry in root_page.as_chunks::<ENTRY_BYTES>().0 {
        let count = i32::from_le_bytes([entry[28], entry[29], entry[30], entry[31]]);
        match count {
            -1 => {
                return Err(unsupported(
                    "multi-page hierarchies are outside the verified copc-rs envelope",
                ));
            }
            count if count < -1 => {
                return Err(DataFusionError::Execution(
                    "COPC hierarchy has an invalid point count".into(),
                ));
            }
            count => hierarchy_points += u64::from(count.unsigned_abs()), // count >= 0
        }
    }
    if hierarchy_points != declared_points {
        return Err(DataFusionError::Execution(format!(
            "COPC hierarchy holds {hierarchy_points} points but the header declares \
             {declared_points}"
        )));
    }
    let coordinates = CoordinateMetadata {
        source_path,
        las_version: (1, 4),
        point_format: 6,
        declared_point_count: declared_points,
        scales,
        offsets,
        crs_vlrs: header
            .vlrs()
            .iter()
            .filter(|vlr| vlr.user_id == "LASF_Projection")
            .cloned()
            .collect(),
    };
    let cube = root_cube(open()?, &coordinates)?;
    Ok(CopcSource { coordinates, cube })
}

/// Derive the root cube with copc-rs, checking that it reads the same transforms
/// as las 0.11. Runs only after the single-page check.
fn root_cube<R: Read + Seek>(source: R, coordinates: &CoordinateMetadata) -> Result<RootCube> {
    let (centre, halfsize, transforms) = guarded(move || {
        let reader = CopcReader::new(source).map_err(external)?;
        let info = reader.copc_info();
        let t = reader.header().transforms();
        Ok((
            [info.center.x, info.center.y, info.center.z],
            info.halfsize,
            [
                (t.x.scale, t.x.offset),
                (t.y.scale, t.y.offset),
                (t.z.scale, t.z.offset),
            ],
        ))
    })?;
    if transforms
        .iter()
        .zip(coordinates.scales.iter().zip(&coordinates.offsets))
        .any(|((scale, offset), (expected_scale, expected_offset))| {
            scale != expected_scale || offset != expected_offset
        })
    {
        return Err(DataFusionError::Execution(
            "copc-rs and las disagree on coordinate transforms".into(),
        ));
    }
    if !halfsize.is_finite() || halfsize <= 0.0 || centre.iter().any(|c| !c.is_finite()) {
        return Err(DataFusionError::Execution(
            "COPC root cube must have a finite centre and positive halfsize".into(),
        ));
    }
    Ok(RootCube {
        min: centre.map(|c| c - halfsize),
        max: centre.map(|c| c + halfsize),
    })
}

/// Counts what the decoder requests; counters are shared so they stay readable
/// after the wrapper moves into copc-rs.
struct Counting<R> {
    inner: R,
    bytes: Arc<AtomicU64>,
    calls: Arc<AtomicU64>,
}

impl<R: Read> Read for Counting<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.inner.read(buffer)?;
        self.bytes.fetch_add(count as u64, Relaxed);
        self.calls.fetch_add(1, Relaxed);
        Ok(count)
    }
}

impl<R: Seek> Seek for Counting<R> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.inner.seek(position)
    }
}

/// Decode every level of the candidates selected by `bounds` (None: full scan) into
/// owned batches of at most `batch_size` rows, passing each to `sink`.
///
/// Opens, iterates and drops the copc-rs reader inside this synchronous call; never
/// hold it across `.await`. Errors from `sink` (such as a materialization ceiling)
/// stop the scan. A full scan must return every declared point, and every scan must
/// exhaust its planned decodes, or the result is an Execution error, never a
/// successful partial answer.
pub(crate) fn scan<R: Read + Seek>(
    source: R,
    bounds: Option<Bounds>,
    batch_size: usize,
    schema: &SchemaRef,
    sink: &mut dyn FnMut(RecordBatch) -> Result<()>,
) -> Result<CopcScanStats> {
    if batch_size == 0 {
        return Err(DataFusionError::Plan("batch size must be positive".into()));
    }
    let started = Instant::now();
    let bytes = Arc::new(AtomicU64::new(0));
    let calls = Arc::new(AtomicU64::new(0));
    let counting = Counting {
        inner: source,
        bytes: Arc::clone(&bytes),
        calls: Arc::clone(&calls),
    };
    guarded(move || {
        let mut reader = CopcReader::new(counting).map_err(external)?;
        let declared_points = reader.header().number_of_points();
        // Count only point decoding, not the header and hierarchy already loaded.
        bytes.store(0, Relaxed);
        calls.store(0, Relaxed);
        let bounded = bounds.is_some();
        let selection = bounds.map_or(BoundsSelection::All, BoundsSelection::Within);
        let mut points = reader
            .points(LodSelection::All, selection)
            .map_err(external)?;
        let planned_points = points.size_hint().0 as u64;
        let mut candidate_rows = 0_u64;
        let mut arrow_bytes = 0_u64;
        let mut emit = |batch: RecordBatch| {
            arrow_bytes += batch.get_array_memory_size() as u64;
            sink(batch)
        };
        let mut columns = Columns::with_capacity(batch_size);
        for point in points.by_ref() {
            if ![point.x, point.y, point.z]
                .iter()
                .all(|value| value.is_finite())
            {
                return Err(DataFusionError::Execution(
                    "decoded coordinates must be finite".into(),
                ));
            }
            columns.push(point.x, point.y, point.z, u8::from(point.classification));
            candidate_rows += 1;
            if columns.len() == batch_size {
                emit(columns.take(schema, batch_size)?)?;
            }
        }
        if points.size_hint().0 != 0 {
            return Err(DataFusionError::Execution(
                "COPC scan ended before decoding its planned points".into(),
            ));
        }
        if !bounded && candidate_rows != declared_points {
            return Err(DataFusionError::Execution(format!(
                "COPC full scan returned {candidate_rows} of {declared_points} declared points"
            )));
        }
        if columns.len() > 0 {
            emit(columns.take(schema, batch_size)?)?;
        }
        Ok(CopcScanStats {
            bounded,
            declared_points,
            planned_points,
            candidate_rows,
            requested_bytes: bytes.load(Relaxed),
            read_calls: calls.load(Relaxed),
            decode_ns: nanos(started.elapsed()),
            arrow_bytes,
            revalidate_ns: None,
        })
    })
}

/// Whole nanoseconds of a duration, saturating at `u64::MAX` (about 584 years).
pub(crate) fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

#[derive(Default)]
struct Columns {
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<f64>,
    classes: Vec<u8>,
}

impl Columns {
    fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.min(crate::reader::MAX_BATCH_SIZE);
        Self {
            x: Vec::with_capacity(capacity),
            y: Vec::with_capacity(capacity),
            z: Vec::with_capacity(capacity),
            classes: Vec::with_capacity(capacity),
        }
    }

    fn len(&self) -> usize {
        self.classes.len()
    }

    fn push(&mut self, x: f64, y: f64, z: f64, class: u8) {
        self.x.push(x);
        self.y.push(y);
        self.z.push(z);
        self.classes.push(class);
    }

    fn take(&mut self, schema: &SchemaRef, batch_size: usize) -> Result<RecordBatch> {
        let full = std::mem::replace(self, Self::with_capacity(batch_size));
        Ok(RecordBatch::try_new(
            Arc::clone(schema),
            vec![
                Arc::new(Float64Array::from(full.x)),
                Arc::new(Float64Array::from(full.y)),
                Arc::new(Float64Array::from(full.z)),
                Arc::new(UInt8Array::from(full.classes)),
            ],
        )?)
    }
}

#[cfg(test)]
mod tests;
