use datafusion::arrow::array::{Array, Float64Array, Int64Array};
use spatial_core::query::{Bounds3D, query_filtered_points};
use spatial_core::tools::point_cloud::{GENERATOR_VERSION, PointCloudGenerator};

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seed = 0;
    let point_count = 4;
    let mut generator = PointCloudGenerator::new(seed, point_count);
    let schema = generator.schema();
    let mut batches = Vec::new();
    while let Some(batch) = generator.next_batch(2)? {
        batches.push(batch);
    }
    let results = query_filtered_points(
        schema,
        batches,
        Bounds3D {
            min: [500.0, -600.0, 0.0],
            max: [600.0, -500.0, 100.0],
        },
        30,
    )
    .await?;
    println!("generator={GENERATOR_VERSION} seed={seed} point_count={point_count}");
    for result in results {
        let counts = result
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("unexpected count type")?;
        let means = result
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or("unexpected mean type")?;
        for row in 0..result.num_rows() {
            let mean = if means.is_null(row) {
                "NULL".to_owned()
            } else {
                means.value(row).to_string()
            };
            println!("point_count={} mean_z={mean}", counts.value(row));
        }
    }
    Ok(())
}
