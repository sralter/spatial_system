//! Query an explicit local source using the 004a fixture's native box and class 2.

use std::error::Error;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use datafusion::arrow::array::{Array, Float64Array, Int64Array};
use spatial_core::query::{Bounds3D, query_filtered_source};
use spatial_core::source::LocalPointTable;

async fn query_source(path: &Path, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let source = Arc::new(LocalPointTable::open(path)?);
    // Native coordinates, from the independent synthetic fixture recipe in 004a.
    let bounds = Bounds3D {
        min: [1000.0, -2000.0, 100.0],
        max: [1002.0, -1998.0, 102.0],
    };
    let results = query_filtered_source(Arc::clone(&source), bounds, 2).await?;
    if results.iter().map(|batch| batch.num_rows()).sum::<usize>() != 1 {
        return Err("expected one aggregate result row".into());
    }
    writeln!(
        output,
        "scan=full frame=native_xyz units=unknown crs_records={} classification=2",
        source.metadata().crs_vlrs.len(),
    )?;
    for batch in results {
        let counts = batch
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("unexpected count type")?;
        let means = batch
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or("unexpected mean type")?;
        for row in 0..batch.num_rows() {
            if counts.is_null(row) {
                return Err("unexpected null count".into());
            }
            let mean = if means.is_null(row) {
                "NULL".to_owned()
            } else {
                means.value(row).to_string()
            };
            writeln!(output, "point_count={} mean_z={mean}", counts.value(row))?;
        }
    }
    writeln!(output, "complete result_rows=1")?;
    Ok(())
}

async fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let path = arguments.next().ok_or("usage: file_query <source.las>")?;
    if arguments.next().is_some() {
        return Err("usage: file_query <source.las>".into());
    }
    query_source(Path::new(&path), &mut std::io::stdout().lock()).await
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("file_query failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
#[path = "file_query/tests.rs"]
mod tests;
