use std::sync::Arc;

use datafusion::arrow::array::{Array, Float64Array, Int64Array, UInt8Array};
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use spatial_core::query::{Bounds3D, query_filtered_points};

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Original, hand-authored Cartesian metre coordinates; no geographic CRS.
    // 003a derives the expected count 11 and mean 1 independently.
    let rows = [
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
    let schema = Arc::new(Schema::new(vec![
        Field::new("x", DataType::Float64, false),
        Field::new("y", DataType::Float64, false),
        Field::new("z", DataType::Float64, false),
        Field::new("classification", DataType::UInt8, false),
    ]));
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
    let batch = RecordBatch::try_new(Arc::clone(&schema), columns)?;
    let bounds = Bounds3D {
        min: [0.0; 3],
        max: [2.0; 3],
    };
    let results = query_filtered_points(schema, vec![batch], bounds, 2).await?;
    for result in results {
        let count = result
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("unexpected count type")?;
        let mean = result
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or("unexpected mean type")?;
        for row in 0..result.num_rows() {
            let mean_z = if mean.is_null(row) {
                "NULL".to_owned()
            } else {
                mean.value(row).to_string()
            };
            println!("point_count={} mean_z={mean_z}", count.value(row));
        }
    }
    Ok(())
}
