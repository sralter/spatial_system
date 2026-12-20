//! Lesson 006c evidence table for one existing fixture v1 file (read-only).
//!
//! For every hand-derived case in `copc_fixture::QUERIES`, runs the same SQL through
//! `LocalPointTable` in FullScan and Selective modes and prints: exact rows versus
//! the hand-derived labels, whether a residual `FilterExec` is in the Selective
//! plan, candidate rows, planned decodes and decoder-requested bytes for both
//! modes. Also checks an independent las 0.11 + laz decode of the whole file
//! against the recipe. Requested bytes are decoder reads from a `BufReader<File>`,
//! not disk I/O. This is correctness and work evidence, not a benchmark.

use std::error::Error;
use std::sync::Arc;

use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::TableProvider;
use datafusion::physical_plan::{collect, displayable};
use datafusion::prelude::{SessionConfig, SessionContext};
use spatial_core::copc::CopcScanStats;
use spatial_core::source::{CopcScanMode, LocalPointTable};
use spatial_core::tools::copc_fixture::{self as recipe, Row};

fn rows(batches: &[RecordBatch]) -> Vec<Row> {
    let mut rows = Vec::new();
    for batch in batches {
        let axis = |index: usize| {
            batch
                .column(index)
                .as_any()
                .downcast_ref::<Float64Array>()
                .expect("Float64 axis")
        };
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .expect("UInt8 class");
        for index in 0..batch.num_rows() {
            rows.push((
                [
                    axis(0).value(index),
                    axis(1).value(index),
                    axis(2).value(index),
                ],
                classes.value(index),
            ));
        }
    }
    rows
}

struct Run {
    labels: Option<Vec<&'static str>>,
    residual: bool,
    stats: CopcScanStats,
}

async fn run(table: &Arc<LocalPointTable>, clause: &str) -> Result<Run, Box<dyn Error>> {
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context.register_table("points", Arc::clone(table) as Arc<dyn TableProvider>)?;
    let frame = context
        .sql(&format!(
            "SELECT x, y, z, classification FROM points WHERE {clause}"
        ))
        .await?;
    // Execute the plan just built: `DataFrame::collect` would plan, and decode, again.
    let task_ctx = Arc::new(frame.task_ctx());
    let plan = frame.create_physical_plan().await?;
    let residual = displayable(plan.as_ref())
        .indent(false)
        .to_string()
        .contains("FilterExec");
    let batches = collect(plan, task_ctx).await?;
    Ok(Run {
        labels: recipe::labels_for(&rows(&batches)),
        residual,
        stats: table.last_copc_scan().ok_or("no completed COPC scan")?,
    })
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let usage = "usage: copc_query_evidence <fixture.copc.laz>";
    let path = arguments.next().ok_or(usage)?;
    if arguments.next().is_some() {
        return Err(usage.into());
    }

    // Independent decoder: the whole file must be exactly the recipe's occurrences.
    let points = las::Reader::from_path(&path)?.read_all()?;
    let independent: Vec<Row> = points
        .x()
        .zip(points.y())
        .zip(points.z())
        .zip(points.classification())
        .map(|(((x, y), z), class)| ([x, y, z], class))
        .collect();
    let mut ok =
        independent.len() == recipe::POINTS.len() && recipe::labels_for(&independent).is_some();
    println!("independent_las_decode_equals_recipe={ok}");

    let full = Arc::new(LocalPointTable::open_copc(&path, CopcScanMode::FullScan)?);
    let selective = Arc::new(LocalPointTable::open_copc(&path, CopcScanMode::Selective)?);
    println!(
        "case | exact rows (hand) | full = hand | selective = hand | residual | \
         candidates sel/full | planned sel/full | bytes sel/full | verdict"
    );
    for case in recipe::QUERIES {
        let mut expected = case.rows.to_vec();
        expected.sort_unstable();
        let f = run(&full, case.clause).await?;
        let s = run(&selective, case.clause).await?;
        let pass = f.labels.as_ref() == Some(&expected)
            && s.labels.as_ref() == Some(&expected)
            && s.residual
            && s.stats.planned_points == case.selective_plan
            && f.stats.planned_points == f.stats.declared_points
            && s.stats.requested_bytes <= f.stats.requested_bytes;
        ok &= pass;
        println!(
            "{} | {} | {} | {} | {} | {}/{} | {}/{} | {}/{} | {}",
            case.name,
            expected.len(),
            f.labels.as_ref() == Some(&expected),
            s.labels.as_ref() == Some(&expected),
            s.residual,
            s.stats.candidate_rows,
            f.stats.candidate_rows,
            s.stats.planned_points,
            f.stats.planned_points,
            s.stats.requested_bytes,
            f.stats.requested_bytes,
            if pass { "PASS" } else { "FAIL" }
        );
    }
    println!(
        "result={}",
        if ok {
            "all checks passed"
        } else {
            "checks failed"
        }
    );
    if !ok {
        std::process::exit(2);
    }
    Ok(())
}
