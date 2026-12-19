//! Capped, eager local LAS/COPC table for small correctness-reference queries.

use std::fmt;
use std::fs::File;
use std::future::Future;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

use datafusion::arrow::datatypes::SchemaRef;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::{MemTable, Session, TableProvider};
use datafusion::error::{DataFusionError, Result};
use datafusion::logical_expr::{Expr, TableProviderFilterPushDown, TableType};
use datafusion::physical_plan::ExecutionPlan;

use crate::copc::{self, CopcScanStats, RootCube};
use crate::reader::{CoordinateMetadata, LocalPointReader, MAX_BATCH_SIZE, point_schema};

const MAX_MATERIALIZED_ROWS: usize = 10_000;
const MAX_ARRAY_BYTES: usize = 1024 * 1024;

#[derive(PartialEq, Eq)]
struct SourceStamp {
    bytes: u64,
    modified: SystemTime,
}

impl SourceStamp {
    fn read(path: &Path) -> Result<Self> {
        let metadata = std::fs::metadata(path)?;
        Ok(Self {
            bytes: metadata.len(),
            modified: metadata.modified()?,
        })
    }
}

/// Candidate policy for a table opened with [`LocalPointTable::open_copc`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopcScanMode {
    /// Offer accepted x/y/z bounds as Inexact and let copc-rs skip disjoint nodes.
    Selective,
    /// Reference mode: report every filter Unsupported and decode every point.
    FullScan,
}

#[derive(Debug, Clone, Copy)]
enum SourceFormat {
    Las,
    Copc { mode: CopcScanMode, cube: RootCube },
}

/// Admits batches until the actual row or summed Arrow array byte ceiling is
/// exceeded; the batch that would exceed either is rejected, never truncated.
struct Materialized {
    batches: Vec<RecordBatch>,
    rows: usize,
    bytes: usize,
    row_limit: usize,
    byte_limit: usize,
}

impl Materialized {
    fn new(row_limit: usize, byte_limit: usize) -> Self {
        Self {
            batches: Vec::new(),
            rows: 0,
            bytes: 0,
            row_limit,
            byte_limit,
        }
    }

    fn push(&mut self, batch: RecordBatch) -> Result<()> {
        self.rows = self
            .rows
            .checked_add(batch.num_rows())
            .filter(|total| *total <= self.row_limit)
            .ok_or_else(|| {
                DataFusionError::ResourcesExhausted(
                    "local point scan exceeds its materialized row ceiling".into(),
                )
            })?;
        self.bytes = self
            .bytes
            .checked_add(batch.get_array_memory_size())
            .filter(|total| *total <= self.byte_limit)
            .ok_or_else(|| {
                DataFusionError::ResourcesExhausted(
                    "local point scan exceeds its Arrow array byte ceiling".into(),
                )
            })?;
        self.batches.push(batch);
        Ok(())
    }
}

/// Read-only TableProvider for an explicitly immutable, tiny local LAS or COPC source.
///
/// [`open`](Self::open) inherits [`LocalPointReader`]'s LAS format, size, coordinate
/// and validation limits and leaves every filter Unsupported. [`open_copc`](Self::open_copc)
/// accepts a single-page COPC file up to 1 MiB (ADR 0003): in Selective mode it
/// reports finite `x|y|z >= / <=` Float64 filters as Inexact, passes their clamped
/// intersection to copc-rs, and decodes every level of the selected nodes. Exact
/// answers always come from DataFusion's retained residual filter.
/// Metadata retains native coordinates and unknown CRS/units without conversion.
/// Each scan opens a fresh reader and materializes at most 10,000 actual rows and
/// 1 MiB of summed Arrow array memory before delegating to a one-partition MemTable.
/// Scan limits do not truncate input.
///
/// Loading is synchronous during physical planning, blocking its polling worker.
/// The array ceiling excludes a transient batch, decoder/container overhead,
/// engine intermediates and concurrent scans; it is not a process memory limit.
/// File length/mtime and metadata checks reject detected changes, but do not prove
/// an atomic snapshot or detect every same-size replacement. Keep the source
/// immutable. No cancellation responsiveness or production streaming is promised.
pub struct LocalPointTable {
    path: PathBuf,
    schema: SchemaRef,
    metadata: CoordinateMetadata,
    stamp: SourceStamp,
    format: SourceFormat,
    last_copc_scan: Mutex<Option<CopcScanStats>>,
}

impl fmt::Debug for LocalPointTable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalPointTable")
            .field("fields", &self.schema.fields().len())
            .field("declared_point_count", &self.metadata.declared_point_count)
            .field("format", &self.format)
            .finish_non_exhaustive()
    }
}

impl LocalPointTable {
    /// Validate an existing source and retain its schema/metadata, without reading
    /// point rows. Reader errors propagate; detected change returns Execution.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let stamp = SourceStamp::read(path)?;
        let reader = LocalPointReader::open(path)?;
        let table = Self {
            path: path.to_path_buf(),
            schema: reader.schema(),
            metadata: reader.metadata().clone(),
            stamp,
            format: SourceFormat::Las,
            last_copc_scan: Mutex::new(None),
        };
        table.check_stamp()?;
        Ok(table)
    }

    /// Validate an existing COPC source and retain its schema, metadata and root
    /// cube, without decoding points. [`open`](Self::open) still rejects COPC.
    ///
    /// Unsupported shape, size or a multi-page hierarchy returns NotImplemented;
    /// inconsistent metadata returns Execution; I/O and decoder failures External.
    pub fn open_copc(path: impl AsRef<Path>, mode: CopcScanMode) -> Result<Self> {
        let path = path.as_ref();
        let stamp = SourceStamp::read(path)?;
        let source = copc::inspect(path)?;
        let table = Self {
            path: path.to_path_buf(),
            schema: point_schema(),
            metadata: source.coordinates,
            stamp,
            format: SourceFormat::Copc {
                mode,
                cube: source.cube,
            },
            last_copc_scan: Mutex::new(None),
        };
        table.check_stamp()?;
        Ok(table)
    }

    /// Skipped-work evidence from this table's most recent completed COPC scan.
    ///
    /// A diagnostic, not per-query attribution: concurrent scans overwrite it. None
    /// for LAS tables and before the first successful COPC scan.
    pub fn last_copc_scan(&self) -> Option<CopcScanStats> {
        self.last_copc_scan.lock().ok().and_then(|stats| *stats)
    }

    /// Borrow the original coordinate metadata; scales/offsets are already applied
    /// to scan values. The stored path is not a verified content identity.
    pub fn metadata(&self) -> &CoordinateMetadata {
        &self.metadata
    }

    fn metadata_matches(&self, current: &CoordinateMetadata) -> bool {
        current.las_version == self.metadata.las_version
            && current.point_format == self.metadata.point_format
            && current.declared_point_count == self.metadata.declared_point_count
            && current.scales == self.metadata.scales
            && current.offsets == self.metadata.offsets
            && current.crs_vlrs == self.metadata.crs_vlrs
    }

    fn check_stamp(&self) -> Result<()> {
        if SourceStamp::read(&self.path)? != self.stamp {
            return Err(DataFusionError::Execution(
                "local point source changed since registration".into(),
            ));
        }
        Ok(())
    }

    fn load_batches(
        &self,
        batch_size: usize,
        row_limit: usize,
        byte_limit: usize,
    ) -> Result<Vec<RecordBatch>> {
        self.check_stamp()?;
        // Keep the non-Send decoder inside this synchronous scope, before await.
        let mut reader = LocalPointReader::open(&self.path)?;
        self.check_stamp()?;
        if reader.schema() != self.schema || !self.metadata_matches(reader.metadata()) {
            return Err(DataFusionError::Execution(
                "local point source metadata changed since registration".into(),
            ));
        }
        let mut materialized = Materialized::new(row_limit, byte_limit);
        while let Some(batch) = reader.next_batch(batch_size)? {
            materialized.push(batch)?;
        }
        self.check_stamp()?;
        Ok(materialized.batches)
    }

    /// COPC counterpart of `load_batches`: revalidate, select candidates from the
    /// accepted filters (Selective mode only) and materialize them under the same
    /// ceilings. Records skipped-work evidence only for a scan that completes.
    fn load_copc_batches(
        &self,
        filters: &[Expr],
        batch_size: usize,
        row_limit: usize,
        byte_limit: usize,
    ) -> Result<Vec<RecordBatch>> {
        let SourceFormat::Copc { mode, cube } = self.format else {
            return Err(DataFusionError::Internal(
                "COPC load requested for a LAS table".into(),
            ));
        };
        let revalidation = Instant::now();
        self.check_stamp()?;
        let current = copc::inspect(&self.path)?;
        self.check_stamp()?;
        if current.cube != cube || !self.metadata_matches(&current.coordinates) {
            return Err(DataFusionError::Execution(
                "local point source metadata changed since registration".into(),
            ));
        }
        let revalidate_ns = copc::nanos(revalidation.elapsed());
        let bounds = match mode {
            CopcScanMode::Selective => copc::query_bounds(&cube, filters),
            CopcScanMode::FullScan => None,
        };
        let source = BufReader::new(File::open(&self.path)?);
        let mut materialized = Materialized::new(row_limit, byte_limit);
        let mut stats = copc::scan(source, bounds, batch_size, &self.schema, &mut |batch| {
            materialized.push(batch)
        })?;
        stats.revalidate_ns = Some(revalidate_ns);
        self.check_stamp()?;
        if let Ok(mut last) = self.last_copc_scan.lock() {
            *last = Some(stats);
        }
        Ok(materialized.batches)
    }
}

impl TableProvider for LocalPointTable {
    fn schema(&self) -> SchemaRef {
        Arc::clone(&self.schema)
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    /// Pure: DataFusion may call this more than once per planning. Inexact keeps
    /// DataFusion's exact residual filter; nothing is ever reported Exact.
    fn supports_filters_pushdown(
        &self,
        filters: &[&Expr],
    ) -> Result<Vec<TableProviderFilterPushDown>> {
        let selective = matches!(
            self.format,
            SourceFormat::Copc {
                mode: CopcScanMode::Selective,
                ..
            }
        );
        Ok(filters
            .iter()
            .map(|filter| {
                if selective && copc::axis_bound(filter).is_some() {
                    TableProviderFilterPushDown::Inexact
                } else {
                    TableProviderFilterPushDown::Unsupported
                }
            })
            .collect())
    }

    // Match DataFusion 56's boxed async-trait signature without a new dependency.
    fn scan<'life0, 'life1, 'life2, 'life3, 'async_trait>(
        &'life0 self,
        state: &'life1 dyn Session,
        projection: Option<&'life2 [usize]>,
        filters: &'life3 [Expr],
        _limit: Option<usize>,
    ) -> Pin<Box<dyn Future<Output = Result<Arc<dyn ExecutionPlan>>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        'life3: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            // shortcut: capped eager planning I/O, replace before large-source use.
            // Candidate selection only; the limit never bounds pre-residual input.
            let batches = match self.format {
                SourceFormat::Las => {
                    self.load_batches(MAX_BATCH_SIZE, MAX_MATERIALIZED_ROWS, MAX_ARRAY_BYTES)?
                }
                SourceFormat::Copc { .. } => self.load_copc_batches(
                    filters,
                    MAX_BATCH_SIZE,
                    MAX_MATERIALIZED_ROWS,
                    MAX_ARRAY_BYTES,
                )?,
            };
            let table = MemTable::try_new(self.schema(), vec![batches])?;
            table.scan(state, projection, &[], None).await
        })
    }
}

#[cfg(test)]
mod tests;
