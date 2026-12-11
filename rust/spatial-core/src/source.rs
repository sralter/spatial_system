//! Capped, eager local LAS table for small correctness-reference queries.

use std::fmt;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::SystemTime;

use datafusion::arrow::datatypes::SchemaRef;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::{MemTable, Session, TableProvider};
use datafusion::error::{DataFusionError, Result};
use datafusion::logical_expr::{Expr, TableType};
use datafusion::physical_plan::ExecutionPlan;

use crate::reader::{CoordinateMetadata, LocalPointReader, MAX_BATCH_SIZE};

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

/// Read-only TableProvider for an explicitly immutable, tiny local LAS source.
///
/// Inherits [`LocalPointReader`]'s format, size, coordinate and validation limits.
/// Metadata retains native coordinates and unknown CRS/units without conversion.
/// Each scan opens a fresh reader and materializes at most 10,000 actual rows and
/// 1 MiB of summed Arrow array memory before delegating to a one-partition MemTable.
/// All predicates remain DataFusion residuals; scan limits do not truncate input.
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
}

impl fmt::Debug for LocalPointTable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalPointTable")
            .field("fields", &self.schema.fields().len())
            .field("declared_point_count", &self.metadata.declared_point_count)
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
        };
        table.check_stamp()?;
        Ok(table)
    }

    /// Borrow the original coordinate metadata; scales/offsets are already applied
    /// to scan values. The stored path is not a verified content identity.
    pub fn metadata(&self) -> &CoordinateMetadata {
        &self.metadata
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
        let current = reader.metadata();
        if reader.schema() != self.schema
            || current.las_version != self.metadata.las_version
            || current.point_format != self.metadata.point_format
            || current.declared_point_count != self.metadata.declared_point_count
            || current.scales != self.metadata.scales
            || current.offsets != self.metadata.offsets
            || current.crs_vlrs != self.metadata.crs_vlrs
        {
            return Err(DataFusionError::Execution(
                "local point source metadata changed since registration".into(),
            ));
        }
        let mut batches = Vec::new();
        let mut rows = 0_usize;
        let mut bytes = 0_usize;
        while let Some(batch) = reader.next_batch(batch_size)? {
            rows = rows
                .checked_add(batch.num_rows())
                .filter(|total| *total <= row_limit)
                .ok_or_else(|| {
                    DataFusionError::ResourcesExhausted(
                        "local point scan exceeds its materialized row ceiling".into(),
                    )
                })?;
            bytes = bytes
                .checked_add(batch.get_array_memory_size())
                .filter(|total| *total <= byte_limit)
                .ok_or_else(|| {
                    DataFusionError::ResourcesExhausted(
                        "local point scan exceeds its Arrow array byte ceiling".into(),
                    )
                })?;
            batches.push(batch);
        }
        self.check_stamp()?;
        Ok(batches)
    }
}

impl TableProvider for LocalPointTable {
    fn schema(&self) -> SchemaRef {
        Arc::clone(&self.schema)
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    // Match DataFusion 56's boxed async-trait signature without a new dependency.
    fn scan<'life0, 'life1, 'life2, 'life3, 'async_trait>(
        &'life0 self,
        state: &'life1 dyn Session,
        projection: Option<&'life2 [usize]>,
        _filters: &'life3 [Expr],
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
            let batches =
                self.load_batches(MAX_BATCH_SIZE, MAX_MATERIALIZED_ROWS, MAX_ARRAY_BYTES)?;
            let table = MemTable::try_new(self.schema(), vec![batches])?;
            table.scan(state, projection, &[], None).await
        })
    }
}

#[cfg(test)]
mod tests;
