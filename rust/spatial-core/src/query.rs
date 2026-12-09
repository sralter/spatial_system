//! Fixed SQL aggregates over trusted, in-memory synthetic point batches.

use std::sync::Arc;

use datafusion::arrow::datatypes::{DataType, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::MemTable;
use datafusion::common::ScalarValue;
use datafusion::error::{DataFusionError, Result};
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

/// Inclusive Cartesian XYZ bounds in metres, with no geographic CRS.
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

    let table = MemTable::try_new(schema, vec![batches])?;
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context.register_table("points", Arc::new(table))?;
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
mod tests {
    use super::*;
    use datafusion::arrow::array::{Array, Float64Array, Int64Array, UInt8Array};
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
            // DataFusion may propagate metadata; only field structure is contracted.
            assert_eq!(batch.num_columns(), expected_schema.fields().len());
            for (actual, expected) in batch.schema().fields().iter().zip(expected_schema.fields()) {
                assert_eq!(actual.name(), expected.name());
                assert_eq!(actual.data_type(), expected.data_type());
                assert_eq!(actual.is_nullable(), expected.is_nullable());
            }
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

    const CUBE: Bounds3D = Bounds3D {
        min: [0.0; 3],
        max: [2.0; 3],
    };
    // Independently selected cases from 003a, including duplicate occurrences.
    const FILTER_ROWS: [([f64; 3], u8); 18] = [
        ([1.0, 1.0, 1.0], 2),
        ([1.0, 1.0, 1.0], 2),
        ([0.0, 1.0, 1.0], 2),
        ([2.0, 1.0, 1.0], 2),
        ([1.0, 0.0, 1.0], 2),
        ([1.0, 2.0, 1.0], 2),
        ([1.0, 1.0, 0.0], 2),
        ([1.0, 1.0, 2.0], 2),
        ([0.0, 0.0, 1.0], 2),
        ([0.0, 0.0, 0.0], 2),
        ([2.0, 2.0, 2.0], 2),
        ([1.0, 1.0, 2.0], 3),
        ([-0.25, 1.0, 1.0], 2),
        ([2.25, 1.0, 1.0], 2),
        ([1.0, -0.25, 1.0], 2),
        ([1.0, 2.25, 1.0], 2),
        ([1.0, 1.0, -0.25], 2),
        ([1.0, 1.0, 2.25], 2),
    ];

    fn filtered_schema() -> SchemaRef {
        let mut fields = schema().fields().to_vec();
        fields.push(Arc::new(Field::new(
            "classification",
            DataType::UInt8,
            false,
        )));
        Arc::new(Schema::new(fields))
    }

    fn filtered_batch(rows: &[([f64; 3], u8)]) -> RecordBatch {
        let mut columns: Vec<Arc<dyn Array>> = (0..3)
            .map(|axis| {
                Arc::new(Float64Array::from_iter_values(
                    rows.iter().map(|(xyz, _)| xyz[axis]),
                )) as Arc<dyn Array>
            })
            .collect();
        columns.push(Arc::new(UInt8Array::from_iter_values(
            rows.iter().map(|(_, class)| *class),
        )));
        RecordBatch::try_new(filtered_schema(), columns).unwrap()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_fixture_preserves_duplicates_and_batch_independence() {
        for batches in [
            vec![filtered_batch(&FILTER_ROWS)],
            vec![
                filtered_batch(&FILTER_ROWS[..3]),
                filtered_batch(&FILTER_ROWS[3..]),
            ],
        ] {
            let result = query_filtered_points(filtered_schema(), batches, CUBE, 2)
                .await
                .unwrap();
            assert_result(&result, 11, Some(1.0));
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_individual_faces_edges_corners_and_outside() {
        // Explicit membership expectations, not computed by the predicate under test.
        let included = [
            true, true, true, true, true, true, true, true, true, true, true, false, false, false,
            false, false, false, false,
        ];
        for (row, included) in FILTER_ROWS.iter().zip(included) {
            let result =
                query_filtered_points(filtered_schema(), vec![filtered_batch(&[*row])], CUBE, 2)
                    .await
                    .unwrap();
            assert_result(&result, i64::from(included), included.then_some(row.0[2]));
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_asymmetric_bounds_bind_each_axis_in_order() {
        let rows = [([3.0, 12.0, 22.0], 2), ([4.0, 13.0, 24.0], 2)];
        let bounds = Bounds3D {
            min: [3.0, 12.0, 21.0],
            max: [3.0, 14.0, 23.0],
        };
        let result =
            query_filtered_points(filtered_schema(), vec![filtered_batch(&rows)], bounds, 2)
                .await
                .unwrap();
        assert_result(&result, 1, Some(22.0));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_degenerate_bounds_and_second_class() {
        let bounds = Bounds3D {
            min: [1.0; 3],
            max: [1.0; 3],
        };
        let result = query_filtered_points(
            filtered_schema(),
            vec![filtered_batch(&FILTER_ROWS)],
            bounds,
            2,
        )
        .await
        .unwrap();
        assert_result(&result, 2, Some(1.0));
        let result = query_filtered_points(
            filtered_schema(),
            vec![filtered_batch(&FILTER_ROWS)],
            CUBE,
            3,
        )
        .await
        .unwrap();
        assert_result(&result, 1, Some(2.0));
        // UInt8 endpoints are valid synthetic codes, not reserved values.
        for class in [0, 255] {
            let result = query_filtered_points(
                filtered_schema(),
                vec![filtered_batch(&[([1.0; 3], class)])],
                CUBE,
                class,
            )
            .await
            .unwrap();
            assert_result(&result, 1, Some(1.0));
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_empty_inputs_and_selections() {
        for (batches, bounds, class) in [
            (vec![], CUBE, 2),
            (vec![filtered_batch(&[])], CUBE, 2),
            (
                vec![filtered_batch(&FILTER_ROWS)],
                Bounds3D {
                    min: [10.0; 3],
                    max: [20.0; 3],
                },
                2,
            ),
            (vec![filtered_batch(&FILTER_ROWS)], CUBE, 255),
        ] {
            let result = query_filtered_points(filtered_schema(), batches, bounds, class)
                .await
                .unwrap();
            assert_result(&result, 0, None);
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_rejects_invalid_bounds_even_without_batches() {
        for axis in 0..3 {
            let mut reversed = CUBE;
            reversed.min[axis] = 3.0;
            let error = query_filtered_points(filtered_schema(), vec![], reversed, 2)
                .await
                .unwrap_err();
            assert!(matches!(error, DataFusionError::Plan(_)));
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                for minimum in [true, false] {
                    let mut bounds = CUBE;
                    if minimum {
                        bounds.min[axis] = value;
                    } else {
                        bounds.max[axis] = value;
                    }
                    let error = query_filtered_points(filtered_schema(), vec![], bounds, 2)
                        .await
                        .unwrap_err();
                    assert!(matches!(error, DataFusionError::Plan(_)));
                }
            }
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_rejects_incompatible_declared_schemas_without_batches() {
        let fields = filtered_schema().fields().to_vec();
        let mut invalid = vec![fields[..3].to_vec()];
        let mut extra = fields.clone();
        extra.push(Arc::new(Field::new("extra", DataType::Float64, false)));
        invalid.push(extra);
        let mut reordered = fields.clone();
        reordered.swap(0, 1);
        invalid.push(reordered);
        for index in 0..4 {
            for replacement in [
                Field::new(
                    fields[index].name(),
                    fields[index].data_type().clone(),
                    true,
                ),
                Field::new(fields[index].name(), DataType::Int64, false),
                Field::new("wrong_name", fields[index].data_type().clone(), false),
            ] {
                let mut changed = fields.clone();
                changed[index] = Arc::new(replacement);
                invalid.push(changed);
            }
        }
        for fields in invalid {
            let error = query_filtered_points(Arc::new(Schema::new(fields)), vec![], CUBE, 2)
                .await
                .unwrap_err();
            assert!(matches!(error, DataFusionError::Plan(_)));
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_accepts_unconstrained_schema_and_field_metadata() {
        let metadata = std::collections::HashMap::from([("synthetic".into(), "test".into())]);
        let fields: Vec<_> = filtered_schema()
            .fields()
            .iter()
            .map(|field| field.as_ref().clone().with_metadata(metadata.clone()))
            .collect();
        let declared = Arc::new(Schema::new_with_metadata(fields, metadata));
        let input = RecordBatch::try_new(
            Arc::clone(&declared),
            filtered_batch(&FILTER_ROWS).columns().to_vec(),
        )
        .unwrap();
        let result = query_filtered_points(declared, vec![input], CUBE, 2)
            .await
            .unwrap();
        assert_result(&result, 11, Some(1.0));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn filtered_propagates_batch_schema_mismatch() {
        let error = query_filtered_points(filtered_schema(), vec![batch(&ROWS)], CUBE, 2)
            .await
            .unwrap_err();
        assert!(matches!(error, DataFusionError::Plan(_)));
    }
}
