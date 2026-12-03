use std::sync::Arc;

use datafusion::arrow::array::{Array, Float64Array, Int64Array};
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use spatial_core::query::query_points;

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Hand-authored synthetic XYZ coordinates, in metres; first two rows are duplicates.
    let schema = Arc::new(Schema::new(vec![
        Field::new("x", DataType::Float64, false),
        Field::new("y", DataType::Float64, false),
        Field::new("z", DataType::Float64, false),
    ]));
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            Arc::new(Float64Array::from(vec![0.0, 0.0, 1.0, 2.0])),
            Arc::new(Float64Array::from(vec![0.0, 0.0, 1.0, 2.0])),
            Arc::new(Float64Array::from(vec![0.0, 0.0, 2.0, 6.0])),
        ],
    )?;
    let results = query_points(schema, vec![batch]).await?;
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
