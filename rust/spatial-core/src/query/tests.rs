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
    assert_result_with_tolerance(batches, count, mean, 0.0);
}

fn assert_result_with_tolerance(
    batches: &[RecordBatch],
    count: i64,
    mean: Option<f64>,
    tolerance: f64,
) {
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
            // Existing binary-exact cases use zero tolerance; 005c permits 1e-12 only for 302/3.
            assert!((means.value(0) - expected).abs() <= tolerance);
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
    let result = query_filtered_points(filtered_schema(), vec![filtered_batch(&rows)], bounds, 2)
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

mod source;
