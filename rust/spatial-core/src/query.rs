//! The first fixed SQL query over trusted, in-memory synthetic XYZ batches.

use std::sync::Arc;

use datafusion::arrow::datatypes::SchemaRef;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::MemTable;
use datafusion::error::Result;
use datafusion::prelude::{SessionConfig, SessionContext};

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

#[cfg(test)]
mod tests {
    use super::*;
    use datafusion::arrow::array::{Array, Float64Array, Int64Array};
    use datafusion::arrow::datatypes::{DataType, Field, Schema};

    fn schema() -> SchemaRef {
        Arc::new(Schema::new(vec![
            Field::new("x", DataType::Float64, false),
            Field::new("y", DataType::Float64, false),
            Field::new("z", DataType::Float64, false),
        ]))
    }

    fn batch(rows: &[[f64; 3]]) -> RecordBatch {
        let columns = (0..3)
            .map(|axis| {
                Arc::new(Float64Array::from_iter_values(
                    rows.iter().map(|row| row[axis]),
                )) as Arc<dyn Array>
            })
            .collect();
        RecordBatch::try_new(schema(), columns).unwrap()
    }

    fn assert_result(batches: &[RecordBatch], count: i64, mean: Option<f64>) {
        assert_eq!(batches.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);
        let expected_schema = Schema::new(vec![
            Field::new("point_count", DataType::Int64, false),
            Field::new("mean_z", DataType::Float64, true),
        ]);
        for batch in batches {
            assert_eq!(batch.schema().as_ref(), &expected_schema);
        }
        let result = batches.iter().find(|batch| batch.num_rows() == 1).unwrap();
        let counts = result
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        let means = result
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .unwrap();
        assert!(!counts.is_null(0));
        assert_eq!(counts.value(0), count);
        match mean {
            Some(expected) => {
                assert!(!means.is_null(0));
                // These selected integer values and their mean are exactly representable.
                assert_eq!(means.value(0), expected);
            }
            None => assert!(means.is_null(0)),
        }
    }

    const ROWS: [[f64; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 2.0],
        [2.0, 2.0, 6.0],
    ];

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn preserves_duplicates_in_aggregate() {
        let result = query_points(schema(), vec![batch(&ROWS)]).await.unwrap();
        assert_result(&result, 4, Some(2.0));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn empty_table_has_zero_count_and_null_mean() {
        let result = query_points(schema(), vec![]).await.unwrap();
        assert_result(&result, 0, None);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn empty_batch_has_zero_count_and_null_mean() {
        let result = query_points(schema(), vec![batch(&[])]).await.unwrap();
        assert_result(&result, 0, None);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn aggregate_is_independent_of_batch_boundaries() {
        let result = query_points(schema(), vec![batch(&ROWS[..1]), batch(&ROWS[1..])])
            .await
            .unwrap();
        assert_result(&result, 4, Some(2.0));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mismatched_batch_schema_is_an_error() {
        let wrong_schema = Arc::new(Schema::new(vec![
            Field::new("x", DataType::Float64, false),
            Field::new("y", DataType::Float64, false),
            Field::new("z", DataType::Int64, false),
        ]));
        let wrong_batch = RecordBatch::try_new(
            wrong_schema,
            vec![
                Arc::new(Float64Array::from(vec![0.0])),
                Arc::new(Float64Array::from(vec![0.0])),
                Arc::new(Int64Array::from(vec![0])),
            ],
        )
        .unwrap();
        let error = query_points(schema(), vec![wrong_batch]).await.unwrap_err();
        assert!(matches!(error, datafusion::error::DataFusionError::Plan(_)));
    }
}
