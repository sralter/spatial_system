//! Fixed SQL aggregates over synthetic batches and capped native-coordinate sources.

use std::sync::Arc;

use datafusion::arrow::datatypes::{DataType, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::{MemTable, TableProvider};
use datafusion::common::ScalarValue;
use datafusion::error::{DataFusionError, Result};
use datafusion::prelude::{SessionConfig, SessionContext};

use crate::source::LocalPointTable;

/// Return `COUNT(*) AS point_count, AVG(z) AS mean_z` through DataFusion.
///
/// The caller supplies a trusted schema with non-null Float64 `x`, `y`, and `z`
/// columns representing finite synthetic Cartesian coordinates in metres. This
/// narrow contract does not validate arbitrary schemas or external point data.
/// Run the future inside a Tokio runtime; this library creates no runtime.
///
/// An empty batch vector retains the supplied schema and returns one aggregate
/// row with count zero and null mean. Duplicate points count separately. Table
/// construction, registration, planning, and execution errors are propagated.
pub async fn query_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
) -> Result<Vec<RecordBatch>> {
    // Even an empty table needs one partition to distinguish it from invalid setup.
    let table = MemTable::try_new(schema, vec![batches])?;
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context.register_table("points", Arc::new(table))?;
    context
        .sql("SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;")
        .await?
        .collect()
        .await
}

/// Inclusive XYZ bounds in the query input's coordinate frame.
///
/// In-memory queries require synthetic Cartesian metres without a geographic CRS;
/// local-source queries use the source's native coordinates and units.
///
/// Each query call rejects nonfinite endpoints or a minimum above its maximum.
/// Equal endpoints are valid; array indices are X, Y, Z.
#[derive(Debug, Clone, Copy)]
pub struct Bounds3D {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// Aggregate points inside inclusive XYZ bounds and equal to one synthetic class.
///
/// The declared fields must be exactly non-null Float64 `x`, `y`, `z`, followed
/// by non-null UInt8 `classification`. Field/schema metadata is not constrained.
/// Bounds and declared fields are validated even with no batches; invalid requests
/// return a `DataFusionError::Plan`. MemTable checks batch compatibility.
///
/// Callers must supply trusted, finite, non-null coordinate values in metres,
/// with no geographic CRS. This function does not sanitize arbitrary external
/// rows or interpret LAS classification codes. Run inside a caller-owned Tokio
/// runtime. Duplicates count separately; valid empty selections return one row
/// with Int64 count zero and null Float64 mean. Engine errors propagate.
pub async fn query_filtered_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>> {
    validate_bounds(bounds)?;
    validate_filtered_schema(&schema)?;
    let table = MemTable::try_new(schema, vec![batches])?;
    query_filtered_table(Arc::new(table), bounds, classification).await
}

/// Aggregate an immutable local point source inside inclusive native XYZ bounds.
///
/// Bounds and mean Z use the source's native frame and units; inspect
/// `source.metadata()` before calling. CRS/units may be unknown. No reprojection,
/// unit conversion, class normalization or second scale/offset application occurs.
/// Duplicates count separately; a valid empty source/selection returns one row
/// with non-null Int64 point_count zero and null Float64 mean_z.
///
/// Invalid bounds return Plan before scan I/O (the caller has already opened the
/// descriptor). All source/decode/change/ceiling and DataFusion errors propagate;
/// no successful partial aggregate is returned. The provider performs a capped
/// eager full scan during planning; this is not streaming or spatial pruning.
/// Run in a caller-owned Tokio runtime; no arbitrary SQL interface is exposed.
pub async fn query_filtered_source(
    source: Arc<LocalPointTable>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>> {
    validate_bounds(bounds)?;
    validate_filtered_schema(&source.schema())?;
    query_filtered_table(source, bounds, classification).await
}

fn validate_bounds(bounds: Bounds3D) -> Result<()> {
    for (axis, name) in ["x", "y", "z"].iter().enumerate() {
        if !bounds.min[axis].is_finite()
            || !bounds.max[axis].is_finite()
            || bounds.min[axis] > bounds.max[axis]
        {
            return Err(DataFusionError::Plan(format!(
                "{name} bounds must be finite with minimum <= maximum"
            )));
        }
    }
    Ok(())
}

fn validate_filtered_schema(schema: &SchemaRef) -> Result<()> {
    let expected = [
        ("x", DataType::Float64),
        ("y", DataType::Float64),
        ("z", DataType::Float64),
        ("classification", DataType::UInt8),
    ];
    if schema.fields().len() != expected.len()
        || schema
            .fields()
            .iter()
            .zip(&expected)
            .any(|(field, (name, data_type))| {
                field.name() != name || field.data_type() != data_type || field.is_nullable()
            })
    {
        return Err(DataFusionError::Plan(
            "expected non-null fields x/y/z: Float64, classification: UInt8, in that order".into(),
        ));
    }

    Ok(())
}

async fn query_filtered_table(
    table: Arc<dyn TableProvider>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>> {
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context.register_table("points", table)?;
    context
        .sql(
            "SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points
             WHERE x >= $1 AND x <= $2
               AND y >= $3 AND y <= $4
               AND z >= $5 AND z <= $6
               AND classification = $7;",
        )
        .await?
        .with_param_values(vec![
            ScalarValue::Float64(Some(bounds.min[0])),
            ScalarValue::Float64(Some(bounds.max[0])),
            ScalarValue::Float64(Some(bounds.min[1])),
            ScalarValue::Float64(Some(bounds.max[1])),
            ScalarValue::Float64(Some(bounds.min[2])),
            ScalarValue::Float64(Some(bounds.max[2])),
            ScalarValue::UInt8(Some(classification)),
        ])?
        .collect()
        .await
}

#[cfg(test)]
mod tests;
