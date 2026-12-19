use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use datafusion::arrow::array::{Array, Float64Array, Int64Array, UInt8Array};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::TableProvider;
use datafusion::physical_plan::collect;
use datafusion::prelude::{SessionConfig, SessionContext};

use super::*;

/// Fixture v2 written into a fresh, collision-safe temporary run directory, removed
/// on drop. Names combine process id and a counter, as v1's `TempFixture` does.
struct TempV2 {
    directory: PathBuf,
    path: PathBuf,
    layout: String,
}

impl TempV2 {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "spatial-copc-v2-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let (path, layout) = write_fixture(&directory).expect("write fixture v2");
        Self {
            directory,
            path,
            layout,
        }
    }
}

impl Drop for TempV2 {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn batch_rows(batches: &[RecordBatch]) -> Vec<Row> {
    let mut rows = Vec::new();
    for batch in batches {
        let axis = |index: usize| {
            batch
                .column(index)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap()
        };
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .unwrap();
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

#[test]
fn rows_are_repeatable_mapped_and_exact_on_the_quarter_grid() {
    let rows = rows().unwrap();
    assert_eq!(rows.len(), POINT_COUNT);
    assert_eq!(rows, super::rows().unwrap());

    // The only difference from the generator is class 12 -> 1.
    let mut generator = PointCloudGenerator::new(SEED, POINT_COUNT);
    let batch = generator.next_batch(POINT_COUNT).unwrap().unwrap();
    let generated = batch_rows(&[batch]);
    let mut remapped = 0;
    for (row, original) in rows.iter().zip(&generated) {
        assert_eq!(row.0, original.0);
        if original.1 == UNWRITABLE_CLASS {
            remapped += 1;
            assert_eq!(row.1, REPLACEMENT_CLASS);
        } else {
            assert_eq!(row.1, original.1);
        }
    }
    assert!(remapped > 0, "seed 7 should exercise the class-12 mapping");
    assert!(rows.iter().all(|row| row.1 != UNWRITABLE_CLASS));
    assert!(rows.iter().all(|row| {
        row.0
            .iter()
            .all(|value| (-1024.0..=1023.75).contains(value) && (value * 4.0).fract() == 0.0)
    }));
}

#[test]
fn oracle_helpers_count_repeats_and_keep_means_exact() {
    let a = ([1.0, 2.0, 3.0], 2);
    let b = ([1.0, 2.0, 3.25], 2);
    assert!(same_multiset(&[a, b, a], &[a, a, b]));
    assert!(!same_multiset(&[a, b, b], &[a, a, b]));
    assert!(!same_multiset(&[a], &[a, a]));
    assert!(!same_multiset(&[a], &[([1.0, 2.0, 3.0], 6)]));

    assert_eq!(count_and_mean_z(&[]), (0, None));
    let rows = rows().unwrap();
    let mut reversed = rows.clone();
    reversed.reverse();
    // Summation order cannot change the bits (see `count_and_mean_z`).
    assert_eq!(count_and_mean_z(&rows), count_and_mean_z(&reversed));
    for case in &CASES {
        let selected = expected(case, &rows);
        let mut reordered = selected.clone();
        reordered.sort_unstable_by(row_order);
        assert_eq!(count_and_mean_z(&selected), count_and_mean_z(&reordered));
    }
}

#[test]
fn every_case_selects_a_nonempty_proper_or_whole_subset() {
    let rows = rows().unwrap();
    let count = |name: &str| {
        let case = CASES.iter().find(|case| case.name == name).unwrap();
        expected(case, &rows).len()
    };
    let (small, octant, slab) = (count("v2-small"), count("v2-octant"), count("v2-slab"));
    assert!(small > 0 && small < octant && octant < POINT_COUNT / 4);
    assert!(slab > 0 && slab < POINT_COUNT / 4);
    assert_eq!(count("v2-whole"), POINT_COUNT);
    let class = count("v2-class");
    assert!(class > 0 && class < POINT_COUNT);
}

#[test]
fn written_fixture_decodes_independently_and_is_multi_level_single_page() {
    let fixture = TempV2::new();
    assert!(!fixture.directory.join("fixture.copc.laz.partial").exists());
    assert!(same_multiset(
        &independent_decode(&fixture.path).unwrap(),
        &rows().unwrap()
    ));
    let bytes = fs::metadata(&fixture.path).unwrap().len();
    assert!(bytes <= 1024 * 1024, "fixture is {bytes} bytes");

    let header = fixture.layout.lines().next().unwrap();
    assert!(header.contains("recipe=synthetic_copc_v2"));
    assert!(header.contains("source=chacha8-grid-v1 seed=7 count=10000 class12->1"));
    let nodes: Vec<&str> = fixture
        .layout
        .lines()
        .filter(|line| line.starts_with("node "))
        .collect();
    assert!(nodes.iter().any(|line| line.contains("level=2")));
    assert!(nodes.len() > 9, "only {} nodes", nodes.len());
    // open_copc (single hierarchy page, ceilings) already accepted the partial file.
    LocalPointTable::open_copc(&fixture.path, CopcScanMode::FullScan).unwrap();
    assert!(write_fixture(&fixture.directory).is_err());
}

async fn query(
    table: &Arc<LocalPointTable>,
    sql: &str,
) -> (Vec<RecordBatch>, crate::copc::CopcScanStats) {
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context
        .register_table("points", Arc::clone(table) as Arc<dyn TableProvider>)
        .unwrap();
    let frame = context.sql(sql).await.unwrap();
    let task_ctx = Arc::new(frame.task_ctx());
    let plan = frame.create_physical_plan().await.unwrap();
    let batches = collect(plan, task_ctx).await.unwrap();
    (batches, table.last_copc_scan().unwrap())
}

#[tokio::test]
async fn sql_answers_equal_the_oracle_in_both_modes() {
    let fixture = TempV2::new();
    let rows = rows().unwrap();
    let full = Arc::new(LocalPointTable::open_copc(&fixture.path, CopcScanMode::FullScan).unwrap());
    let selective =
        Arc::new(LocalPointTable::open_copc(&fixture.path, CopcScanMode::Selective).unwrap());
    for case in &CASES {
        let wanted = expected(case, &rows);
        let (count, mean) = count_and_mean_z(&wanted);
        let mut plans = Vec::new();
        for table in [&full, &selective] {
            let select = format!(
                "SELECT x, y, z, classification FROM points WHERE {}",
                case.clause
            );
            let (batches, stats) = query(table, &select).await;
            assert!(
                same_multiset(&batch_rows(&batches), &wanted),
                "{}",
                case.name
            );
            assert_eq!(stats.declared_points, POINT_COUNT as u64);

            let aggregate = format!("SELECT COUNT(*), AVG(z) FROM points WHERE {}", case.clause);
            let (batches, _) = query(table, &aggregate).await;
            let n = batches[0]
                .column(0)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .value(0);
            let avg = batches[0]
                .column(1)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap();
            assert_eq!(n as u64, count, "{}", case.name);
            // Exact, not approximate: see `count_and_mean_z`.
            assert_eq!(
                (!avg.is_null(0)).then(|| avg.value(0)),
                mean,
                "{}",
                case.name
            );
            plans.push(stats.planned_points);
        }
        let (full_plan, selective_plan) = (plans[0], plans[1]);
        assert_eq!(full_plan, POINT_COUNT as u64, "{}", case.name);
        match case.name {
            "v2-whole" | "v2-class" => assert_eq!(selective_plan, full_plan, "{}", case.name),
            _ => assert!(
                selective_plan < full_plan,
                "{} planned {selective_plan}",
                case.name
            ),
        }
    }
}
