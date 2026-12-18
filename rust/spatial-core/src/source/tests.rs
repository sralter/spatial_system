use super::*;
use std::io::{Cursor, Write};
use std::sync::atomic::{AtomicU64, Ordering};

use datafusion::arrow::array::{Array, Float64Array, Int64Array, StringArray, UInt8Array};
use datafusion::common::tree_node::TreeNode;
use datafusion::logical_expr::{TableProviderFilterPushDown, col, lit};
use datafusion::physical_plan::collect;
use datafusion::physical_plan::filter::FilterExec;
use datafusion::prelude::{SessionConfig, SessionContext};

// Independent expected coordinates from the raw-integer table in Lesson 004a.
const ROWS: [([f64; 3], u8); 5] = [
    ([1000.0, -2000.0, 100.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1002.0, -1998.0, 102.0], 3),
    ([1002.25, -1999.0, 101.0], 2),
];

struct Source {
    directory: PathBuf,
    path: PathBuf,
}

impl Source {
    fn new(bytes: &[u8]) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = loop {
            let path = std::env::temp_dir().join(format!(
                "spatial-source-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create task-owned test directory: {error}"),
            }
        };
        let path = directory.join("fixture.las");
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap()
            .write_all(bytes)
            .unwrap();
        Self { directory, path }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_dir(&self.directory);
    }
}

fn fixture(rows: &[([f64; 3], u8)]) -> Vec<u8> {
    let mut builder = las::Builder::from((1, 4));
    builder.point_format = las::point::Format::new(6).unwrap();
    builder.transforms = las::Vector {
        x: las::Transform {
            scale: 0.25,
            offset: 1000.0,
        },
        y: las::Transform {
            scale: 0.25,
            offset: -2000.0,
        },
        z: las::Transform {
            scale: 0.25,
            offset: 100.0,
        },
    };
    // Opaque test bytes, not an asserted real CRS definition.
    builder.vlrs.push(las::Vlr {
        user_id: "LASF_Projection".into(),
        record_id: 2112,
        description: "synthetic metadata test".into(),
        data: b"opaque test CRS bytes\0".to_vec(),
    });
    let mut writer =
        las::Writer::new(Cursor::new(Vec::new()), builder.into_header().unwrap()).unwrap();
    for &(xyz, class) in rows {
        writer
            .write_point(las::Point {
                x: xyz[0],
                y: xyz[1],
                z: xyz[2],
                classification: las::point::Classification::new(class).unwrap(),
                gps_time: Some(0.0),
                ..Default::default()
            })
            .unwrap();
    }
    writer.into_inner().unwrap().into_inner()
}

fn context() -> SessionContext {
    SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1))
}

fn values(batches: &[RecordBatch], column: usize) -> Vec<f64> {
    batches
        .iter()
        .flat_map(|batch| {
            batch
                .column(column)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap()
                .values()
                .iter()
                .copied()
        })
        .collect()
}

#[test]
fn full_load_preserves_rows_batches_metadata_and_source() {
    let bytes = fixture(&ROWS);
    let source = Source::new(&bytes);
    let table = LocalPointTable::open(&source.path).unwrap();
    assert_eq!(table.table_type(), TableType::Base);
    assert_eq!(table.schema().fields().len(), 4);
    assert_eq!(table.metadata().source_path.as_ref(), Some(&source.path));
    assert_eq!(table.metadata().declared_point_count, 5);
    assert_eq!(table.metadata().scales, [0.25; 3]);
    assert_eq!(table.metadata().offsets, [1000.0, -2000.0, 100.0]);
    assert_eq!(
        table.metadata().crs_vlrs[0].data,
        b"opaque test CRS bytes\0"
    );
    for size in [1, 2, 1024] {
        let batches = table
            .load_batches(size, MAX_MATERIALIZED_ROWS, MAX_ARRAY_BYTES)
            .unwrap();
        assert_eq!(values(&batches, 0), ROWS.map(|row| row.0[0]));
        assert_eq!(values(&batches, 1), ROWS.map(|row| row.0[1]));
        assert_eq!(values(&batches, 2), ROWS.map(|row| row.0[2]));
        let classes: Vec<_> = batches
            .iter()
            .flat_map(|batch| {
                batch
                    .column(3)
                    .as_any()
                    .downcast_ref::<UInt8Array>()
                    .unwrap()
                    .values()
                    .iter()
                    .copied()
            })
            .collect();
        assert_eq!(classes, ROWS.map(|row| row.1));
        assert_eq!(
            batches
                .iter()
                .map(|batch| batch.num_rows())
                .collect::<Vec<_>>(),
            match size {
                1 => vec![1, 1, 1, 1, 1],
                2 => vec![2, 2, 1],
                _ => vec![5],
            }
        );
        assert!(batches.iter().all(|batch| batch.schema() == table.schema()));
    }
    assert_eq!(std::fs::read(&source.path).unwrap(), bytes);
    let debug = format!("{table:?}");
    assert!(!debug.contains(&source.path.display().to_string()));
    assert!(!debug.contains("opaque test CRS"));
}

#[tokio::test]
async fn delegated_projection_plan_outlives_provider_and_source() {
    let source = Source::new(&fixture(&ROWS));
    let table = LocalPointTable::open(&source.path).unwrap();
    let context = context();
    let plan = table
        .scan(&context.state(), Some(&[2, 0]), &[], Some(1))
        .await
        .unwrap();
    assert_eq!(plan.properties().output_partitioning().partition_count(), 1);
    assert_eq!(plan.schema().field(0).name(), "z");
    assert_eq!(plan.schema().field(1).name(), "x");
    drop(table);
    drop(source);
    let batches = collect(plan, context.task_ctx()).await.unwrap();
    assert_eq!(values(&batches, 0), ROWS.map(|row| row.0[2]));
    assert_eq!(values(&batches, 1), ROWS.map(|row| row.0[0]));
}

#[tokio::test]
async fn zero_column_projection_preserves_five_rows_and_invalid_projection_errors() {
    let source = Source::new(&fixture(&ROWS));
    let table = LocalPointTable::open(&source.path).unwrap();
    let context = context();
    let plan = table
        .scan(&context.state(), Some(&[]), &[], None)
        .await
        .unwrap();
    let batches = collect(plan, context.task_ctx()).await.unwrap();
    assert_eq!(
        batches.iter().map(|batch| batch.num_rows()).sum::<usize>(),
        5
    );
    assert!(batches.iter().all(|batch| batch.num_columns() == 0));
    assert!(
        table
            .scan(&context.state(), Some(&[4]), &[], None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn real_sql_repeats_count_and_residual_filter_with_limit() {
    let source = Source::new(&fixture(&ROWS));
    let table = Arc::new(LocalPointTable::open(&source.path).unwrap());
    let context = context();
    context.register_table("points", table).unwrap();
    for _ in 0..2 {
        let result = context
            .sql("SELECT COUNT(*) FROM points")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        assert_eq!(
            result[0]
                .column(0)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .value(0),
            5
        );
        let result = context
            .sql("SELECT x FROM points WHERE x > 1001 ORDER BY x LIMIT 1")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        assert_eq!(values(&result, 0), vec![1002.0]);
    }
}

#[tokio::test]
async fn grouping_and_join_keep_sql_duplicate_semantics() {
    let source = Source::new(&fixture(&ROWS));
    let context = context();
    context
        .register_table(
            "points",
            Arc::new(LocalPointTable::open(&source.path).unwrap()),
        )
        .unwrap();
    let groups = context
        .sql("SELECT classification, COUNT(*) FROM points GROUP BY classification ORDER BY classification")
        .await.unwrap().collect().await.unwrap();
    let classes: Vec<_> = groups
        .iter()
        .flat_map(|batch| {
            batch
                .column(0)
                .as_any()
                .downcast_ref::<UInt8Array>()
                .unwrap()
                .values()
                .iter()
                .copied()
        })
        .collect();
    let counts: Vec<_> = groups
        .iter()
        .flat_map(|batch| {
            batch
                .column(1)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .values()
                .iter()
                .copied()
        })
        .collect();
    assert_eq!(classes, vec![2, 3]);
    assert_eq!(counts, vec![4, 1]);
    let joined = context
        .sql("SELECT COUNT(*) FROM points a JOIN points b ON a.x = b.x AND a.y = b.y AND a.z = b.z")
        .await
        .unwrap()
        .collect()
        .await
        .unwrap();
    // A, D and E each match once; duplicate B/C form four ordered pairs.
    assert_eq!(
        joined[0]
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap()
            .value(0),
        7
    );
}

#[tokio::test]
async fn engine_discovery_and_explain_preserve_the_provider_contract() {
    let source = Source::new(&fixture(&ROWS));
    let context = SessionContext::new_with_config(
        SessionConfig::new()
            .with_information_schema(true)
            .with_target_partitions(1),
    );
    context
        .register_table(
            "points",
            Arc::new(LocalPointTable::open(&source.path).unwrap()),
        )
        .unwrap();
    let columns = context
        .sql("SELECT column_name FROM information_schema.columns WHERE table_name = 'points' ORDER BY ordinal_position")
        .await.unwrap().collect().await.unwrap();
    let names: Vec<_> = columns
        .iter()
        .flat_map(|batch| {
            batch
                .column(0)
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap()
                .iter()
                .map(|name| name.unwrap().to_owned())
        })
        .collect();
    assert_eq!(names, vec!["x", "y", "z", "classification"]);
    let explain = context
        .sql("EXPLAIN SELECT x FROM points WHERE x > 1001")
        .await
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert!(explain.iter().any(|batch| batch.num_rows() > 0));
    let plan = context
        .sql("SELECT x FROM points WHERE x > 1001")
        .await
        .unwrap()
        .create_physical_plan()
        .await
        .unwrap();
    assert!(
        plan.exists(|node| Ok(node.downcast_ref::<FilterExec>().is_some()))
            .unwrap()
    );
    assert!(
        plan.exists(|node| Ok(node.name() == "DataSourceExec"))
            .unwrap()
    );
}

#[tokio::test]
async fn zero_point_table_keeps_typed_schema_and_empty_partition() {
    let source = Source::new(&fixture(&[]));
    let table = Arc::new(LocalPointTable::open(&source.path).unwrap());
    let context = context();
    let plan = table.scan(&context.state(), None, &[], None).await.unwrap();
    assert_eq!(plan.schema(), table.schema());
    assert_eq!(plan.properties().output_partitioning().partition_count(), 1);
    assert_eq!(
        collect(plan, context.task_ctx())
            .await
            .unwrap()
            .iter()
            .map(|b| b.num_rows())
            .sum::<usize>(),
        0
    );
    context.register_table("points", table).unwrap();
    let result = context
        .sql("SELECT COUNT(*), AVG(z) FROM points")
        .await
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert_eq!(
        result[0]
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap()
            .value(0),
        0
    );
    assert!(result[0].column(1).is_null(0));
}

#[test]
fn every_filter_is_unsupported() {
    let source = Source::new(&fixture(&ROWS));
    let table = LocalPointTable::open(&source.path).unwrap();
    let filters = [
        col("x").gt(lit(1001.0)),
        col("classification").eq(lit(2_u8)),
    ];
    assert_eq!(
        table
            .supports_filters_pushdown(&filters.iter().collect::<Vec<_>>())
            .unwrap(),
        vec![TableProviderFilterPushDown::Unsupported; 2]
    );
    assert!(table.supports_filters_pushdown(&[]).unwrap().is_empty());
}

#[test]
fn actual_row_and_array_byte_ceilings_reject_prefix_and_allow_equality() {
    let source = Source::new(&fixture(&ROWS));
    let table = LocalPointTable::open(&source.path).unwrap();
    let batches = table.load_batches(2, 5, MAX_ARRAY_BYTES).unwrap();
    let bytes = batches
        .iter()
        .map(RecordBatch::get_array_memory_size)
        .sum::<usize>();
    assert!(table.load_batches(2, 5, bytes).is_ok());
    assert!(
        matches!(table.load_batches(2, 4, bytes), Err(DataFusionError::ResourcesExhausted(message)) if message.contains("row ceiling"))
    );
    assert!(
        matches!(table.load_batches(2, 5, bytes - 1), Err(DataFusionError::ResourcesExhausted(message)) if message.contains("byte ceiling"))
    );
    assert!(matches!(
        table.load_batches(2, 5, 0),
        Err(DataFusionError::ResourcesExhausted(_))
    ));
    // A failed attempt does not cache a prefix or advance the next scan.
    assert_eq!(
        table
            .load_batches(2, 5, bytes)
            .unwrap()
            .iter()
            .map(|b| b.num_rows())
            .sum::<usize>(),
        5
    );
}

#[tokio::test]
async fn production_row_ceiling_cannot_be_bypassed_by_projection_or_limit() {
    let source = Source::new(&fixture(&vec![ROWS[0]; MAX_MATERIALIZED_ROWS + 1]));
    let table = LocalPointTable::open(&source.path).unwrap();
    let context = context();
    assert!(
        matches!(table.scan(&context.state(), Some(&[]), &[], Some(1)).await,
        Err(DataFusionError::ResourcesExhausted(message)) if message.contains("row ceiling"))
    );
}

#[tokio::test]
async fn truncated_source_never_produces_a_successful_plan_or_prefix() {
    let mut bytes = fixture(&ROWS);
    bytes.pop();
    let source = Source::new(&bytes);
    // Opening validates the header, not the point rows.
    let table = LocalPointTable::open(&source.path).unwrap();
    assert!(matches!(
        table.load_batches(2, 5, MAX_ARRAY_BYTES),
        Err(DataFusionError::External(_))
    ));
    assert!(
        table
            .scan(&context().state(), None, &[], Some(1))
            .await
            .is_err()
    );
    assert_eq!(std::fs::read(&source.path).unwrap(), bytes);
}

#[tokio::test]
async fn changed_or_removed_source_is_an_error_before_scan() {
    let source = Source::new(&fixture(&ROWS));
    let table = LocalPointTable::open(&source.path).unwrap();
    std::fs::OpenOptions::new()
        .append(true)
        .open(&source.path)
        .unwrap()
        .write_all(&[0])
        .unwrap();
    assert!(
        matches!(table.scan(&context().state(), None, &[], None).await,
        Err(DataFusionError::Execution(message)) if message.contains("changed since registration"))
    );
    std::fs::remove_file(&source.path).unwrap();
    assert!(
        table
            .scan(&context().state(), None, &[], None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn same_stamp_does_not_hide_changed_coordinate_metadata() {
    let mut bytes = fixture(&ROWS);
    let source = Source::new(&bytes);
    let table = LocalPointTable::open(&source.path).unwrap();
    let mut header = las::raw::Header::read_from(Cursor::new(&bytes)).unwrap();
    header.x_offset += 1.0;
    header.write_to(Cursor::new(&mut bytes)).unwrap();
    // Deliberately mutate this disposable test input to challenge change detection.
    std::fs::write(&source.path, &bytes).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&source.path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(table.stamp.modified))
        .unwrap();
    assert!(SourceStamp::read(&source.path).unwrap() == table.stamp);
    assert!(
        matches!(table.scan(&context().state(), None, &[], None).await,
        Err(DataFusionError::Execution(message)) if message.contains("metadata changed"))
    );
}

#[test]
fn open_preserves_missing_malformed_and_unsupported_failures() {
    let malformed = Source::new(&[]);
    assert!(LocalPointTable::open(malformed.directory.join("missing.las")).is_err());
    assert!(LocalPointTable::open(&malformed.path).is_err());
    assert!(matches!(
        LocalPointTable::open(&malformed.directory),
        Err(DataFusionError::NotImplemented(_))
    ));
    let mut bytes = fixture(&ROWS);
    let mut header = las::raw::Header::read_from(Cursor::new(&bytes)).unwrap();
    header.version = las::Version::new(1, 2);
    header.write_to(Cursor::new(&mut bytes)).unwrap();
    let unsupported = Source::new(&bytes);
    assert!(matches!(
        LocalPointTable::open(&unsupported.path),
        Err(DataFusionError::NotImplemented(_))
    ));
}

// ---- COPC sources (Lesson 006b) ----

use crate::tools::copc_fixture::{self as recipe, TempFixture};

fn copc_context(
    fixture: &TempFixture,
    mode: CopcScanMode,
) -> (SessionContext, Arc<LocalPointTable>) {
    let table = Arc::new(LocalPointTable::open_copc(&fixture.path, mode).unwrap());
    let context = context();
    context
        .register_table("points", Arc::clone(&table) as Arc<dyn TableProvider>)
        .unwrap();
    (context, table)
}

async fn labels(context: &SessionContext, sql: &str) -> Vec<&'static str> {
    let batches = context.sql(sql).await.unwrap().collect().await.unwrap();
    let (x, y, z) = (
        values(&batches, 0),
        values(&batches, 1),
        values(&batches, 2),
    );
    let classes: Vec<u8> = batches
        .iter()
        .flat_map(|batch| {
            batch
                .column(3)
                .as_any()
                .downcast_ref::<UInt8Array>()
                .unwrap()
                .values()
                .to_vec()
        })
        .collect();
    let rows: Vec<recipe::Row> = (0..x.len())
        .map(|index| ([x[index], y[index], z[index]], classes[index]))
        .collect();
    recipe::labels_for(&rows).expect("result rows must be recipe occurrences")
}

/// WHERE clause, hand-derived exact labels (006a §7 plus class/limit cases) and the
/// planned decode count expected from Selective mode (Full scan always plans 10).
const COPC_QUERIES: [(&str, &[&str], u64); 8] = [
    (
        "x >= 1000 AND x <= 1005 AND y <= 2005",
        &[
            "a1_low",
            "a2_low_duplicate",
            "a3_low_class6",
            "r1_min_corner",
        ],
        7,
    ),
    (
        "x BETWEEN 1006 AND 1008 AND y <= 2004 AND z <= 104",
        &["f1_face_x1008"],
        8,
    ),
    (
        "classification = 6",
        &["a3_low_class6", "r4_high_class6"],
        10,
    ),
    (
        "x <= 1001 OR x >= 1015",
        &["r1_min_corner", "r2_max_corner"],
        10,
    ),
    ("x >= 1005 AND x <= 1007 AND y >= 2010", &[], 4),
    (
        "1005 >= x AND x >= 1000 AND y <= 2005 AND classification = 2",
        &["a1_low", "a2_low_duplicate", "r1_min_corner"],
        7,
    ),
    // Strict comparisons stay Unsupported: correct answer, no pruning.
    (
        "x > 1000 AND x < 1005",
        &["a1_low", "a2_low_duplicate", "a3_low_class6"],
        10,
    ),
    // Clamped to the face x = 1016: root (4) + (1,0,0) (1) + (1,1,1) (2) touch it.
    ("x >= 1.0e12", &[], 7),
];

#[tokio::test]
async fn copc_selective_and_full_scan_sql_agree_with_hand_expectations() {
    let fixture = TempFixture::new();
    let (selective, selective_table) = copc_context(&fixture, CopcScanMode::Selective);
    let (full, full_table) = copc_context(&fixture, CopcScanMode::FullScan);
    assert!(selective_table.last_copc_scan().is_none());
    for (clause, expected, planned) in COPC_QUERIES {
        let sql = format!("SELECT x, y, z, classification FROM points WHERE {clause}");
        let mut expected = expected.to_vec();
        expected.sort_unstable();
        assert_eq!(
            labels(&selective, &sql).await,
            expected,
            "selective: {clause}"
        );
        let selective_stats = selective_table.last_copc_scan().unwrap();
        assert_eq!(labels(&full, &sql).await, expected, "full: {clause}");
        let full_stats = full_table.last_copc_scan().unwrap();
        assert_eq!(selective_stats.planned_points, planned, "{clause}");
        assert_eq!(selective_stats.bounded, planned < 10, "{clause}");
        assert_eq!(full_stats.planned_points, 10, "{clause}");
        assert!(!full_stats.bounded, "{clause}");
        if planned < 10 {
            assert!(
                selective_stats.requested_bytes < full_stats.requested_bytes,
                "{clause}"
            );
        }
    }
}

#[tokio::test]
async fn copc_count_mean_limit_and_projection_keep_exact_semantics() {
    let fixture = TempFixture::new();
    for mode in [CopcScanMode::Selective, CopcScanMode::FullScan] {
        let (context, _) = copc_context(&fixture, mode);
        let result = context
            .sql("SELECT COUNT(*), AVG(z) FROM points WHERE x >= 1000 AND x <= 1005 AND y <= 2005")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        let count = result[0]
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        let mean = result[0]
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .unwrap();
        // r1, a1, a2, a3: z = 100, 102, 102, 103.
        assert_eq!((count.value(0), mean.value(0)), (4, 101.75), "{mode:?}");

        let result = context
            .sql("SELECT COUNT(*) FROM points WHERE x <= 1005")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        let count = result[0]
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        assert_eq!(count.value(0), 4, "{mode:?}");

        // A LIMIT never bounds pre-residual input: the one match is still found.
        let result = context
            .sql("SELECT x FROM points WHERE x >= 1006 AND x <= 1008 AND y <= 2004 AND z <= 104 LIMIT 1")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        assert_eq!(values(&result, 0), vec![1008.0], "{mode:?}");
    }
}

#[test]
fn copc_filter_support_is_inexact_only_for_accepted_bounds_and_pure() {
    let fixture = TempFixture::new();
    let selective = LocalPointTable::open_copc(&fixture.path, CopcScanMode::Selective).unwrap();
    let full = LocalPointTable::open_copc(&fixture.path, CopcScanMode::FullScan).unwrap();
    let filters = [
        col("x").gt_eq(lit(1000.0)),
        col("z").lt_eq(lit(104.0)),
        col("x").gt(lit(1000.0)),
        col("x").eq(lit(1002.0)),
        col("x").lt_eq(lit(f64::NAN)),
        col("classification").eq(lit(2_u8)),
        col("x").lt_eq(lit(1001.0)).or(col("x").gt_eq(lit(1015.0))),
    ];
    let filters: Vec<_> = filters.iter().collect();
    use TableProviderFilterPushDown::{Inexact, Unsupported};
    let expected = vec![
        Inexact,
        Inexact,
        Unsupported,
        Unsupported,
        Unsupported,
        Unsupported,
        Unsupported,
    ];
    for _ in 0..2 {
        assert_eq!(
            selective.supports_filters_pushdown(&filters).unwrap(),
            expected
        );
    }
    assert_eq!(
        full.supports_filters_pushdown(&filters).unwrap(),
        vec![Unsupported; filters.len()]
    );
    assert!(selective.supports_filters_pushdown(&[]).unwrap().is_empty());
}

#[tokio::test]
async fn copc_inexact_filters_keep_the_residual_filter_exec() {
    let fixture = TempFixture::new();
    let (context, _) = copc_context(&fixture, CopcScanMode::Selective);
    let plan = context
        .sql("SELECT * FROM points WHERE x >= 1000 AND x <= 1005")
        .await
        .unwrap()
        .create_physical_plan()
        .await
        .unwrap();
    assert!(
        plan.exists(|node| Ok(node.downcast_ref::<FilterExec>().is_some()))
            .unwrap()
    );
}

#[tokio::test]
async fn copc_ceilings_changes_and_format_boundaries_are_errors() {
    let las = Source::new(&fixture(&ROWS));
    let fixture = TempFixture::new();
    let table = LocalPointTable::open_copc(&fixture.path, CopcScanMode::FullScan).unwrap();
    assert!(table.load_copc_batches(&[], 3, 10, MAX_ARRAY_BYTES).is_ok());
    assert!(matches!(
        table.load_copc_batches(&[], 3, 9, MAX_ARRAY_BYTES),
        Err(DataFusionError::ResourcesExhausted(message)) if message.contains("row ceiling")
    ));
    assert!(matches!(
        table.load_copc_batches(&[], 3, 10, 0),
        Err(DataFusionError::ResourcesExhausted(message)) if message.contains("byte ceiling")
    ));
    assert!(matches!(
        table.load_batches(3, 10, MAX_ARRAY_BYTES),
        Err(DataFusionError::NotImplemented(_))
    ));

    // The accepted 005 entry point still rejects COPC; the COPC one rejects plain LAS.
    assert!(matches!(
        LocalPointTable::open(&fixture.path),
        Err(DataFusionError::NotImplemented(_))
    ));
    assert!(matches!(
        LocalPointTable::open_copc(&las.path, CopcScanMode::Selective),
        Err(DataFusionError::NotImplemented(_))
    ));
    let las_table = LocalPointTable::open(&las.path).unwrap();
    assert!(
        las_table
            .load_copc_batches(&[], 3, 10, MAX_ARRAY_BYTES)
            .is_err()
    );
    assert!(las_table.last_copc_scan().is_none());

    // A detected change after registration fails the scan instead of answering.
    let (context, _) = copc_context(&fixture, CopcScanMode::Selective);
    std::fs::OpenOptions::new()
        .append(true)
        .open(&fixture.path)
        .unwrap()
        .write_all(&[0])
        .unwrap();
    let result = context
        .sql("SELECT COUNT(*) FROM points")
        .await
        .unwrap()
        .collect()
        .await;
    assert!(matches!(result, Err(error) if error.to_string().contains("changed")));
}
