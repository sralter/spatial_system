//! Lesson 007c measurement runner: one process measures one (source, case, mode).
//!
//! Implements the accepted 007a contract v1 and ADR 0004. Each observation opens a
//! fresh table and `SessionContext` (`target_partitions = 1`), times the query
//! phases with `Instant`, executes the physical plan it just built (never
//! re-planning, so never decoding twice), checks the answer against the oracle and
//! appends one CSV row. One warm-up plus five measured repetitions, then one
//! untimed row-multiset check whose status is printed for the orchestration script.
//!
//! Memory and disk-read readings use macOS calls through `libc` (dev-dependency only); the
//! runner refuses other platforms rather than mislabel units. Empty CSV fields are
//! unavailable values, never zero. Build with `--release` for recorded runs.
//!
//! usage: engine_measurements <run-id> <copc-v1|copc-v2> <fixture> <case>
//!        <selective|full> <process> <observations.csv>

use std::error::Error;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use datafusion::arrow::array::{Array, Float64Array, Int64Array, UInt8Array};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::TableProvider;
use datafusion::common::tree_node::TreeNode;
use datafusion::error::DataFusionError;
use datafusion::physical_plan::filter::FilterExec;
use datafusion::physical_plan::{ExecutionPlan, collect};
use datafusion::prelude::{SessionConfig, SessionContext};
use spatial_core::copc::CopcScanStats;
use spatial_core::source::{CopcScanMode, LocalPointTable};
use spatial_core::tools::copc_fixture::{self as v1, Row};
use spatial_core::tools::copc_fixture_v2 as v2;

/// Bump when a column is added, removed or changes meaning (ADR 0004).
/// v2 (2026-12-19, 007d): adds the `disk_read_*_bytes` columns.
const SCHEMA_VERSION: u32 = 2;
const WARMUPS: usize = 1;
const REPETITIONS: usize = 5;

const HEADER: &str = "schema_version,run_id,source,case,mode,process,repetition,warmup,\
status,rows,mean_z,open_ns,register_ns,logical_ns,physical_ns,execute_ns,query_ns,\
revalidate_ns,decode_ns,arrow_bytes,planned_points,candidate_rows,requested_bytes,\
read_calls,footprint_open_bytes,footprint_physical_bytes,footprint_execute_bytes,\
peak_rss_bytes,disk_read_open_bytes,disk_read_physical_bytes,disk_read_execute_bytes";

/// v1 cases from the 007a contract, mapped to their hand-derived `QUERIES` names.
const V1_CASES: [(&str, &str); 3] = [
    ("v1-q1", "Q1 ordinary box"),
    ("v1-control", "control: 0.25 short of -z face"),
    ("v1-whole", "whole-source box (no benefit)"),
];

/// A resolved case: SQL clause, the oracle's rows and whether Selective mode
/// should pass bounds to copc-rs.
struct Case {
    clause: &'static str,
    expected: Vec<Row>,
    bounded: bool,
}

fn resolve(source: &str, name: &str) -> Result<Case, Box<dyn Error>> {
    match source {
        "copc-v1" => {
            let (_, query_name) = V1_CASES
                .iter()
                .find(|(case, _)| *case == name)
                .ok_or("unknown copc-v1 case")?;
            let query = v1::QUERIES
                .iter()
                .find(|query| query.name == *query_name)
                .ok_or("v1 case missing from QUERIES")?;
            let expected = query
                .rows
                .iter()
                .map(|label| {
                    v1::POINTS
                        .iter()
                        .find(|(point, _, _)| point == label)
                        .map(|(_, xyz, class)| (*xyz, *class))
                        .ok_or("label missing from POINTS")
                })
                .collect::<Result<_, _>>()?;
            // All three contract v1 cases are pushed-down boxes.
            Ok(Case {
                clause: query.clause,
                expected,
                bounded: true,
            })
        }
        "copc-v2" => {
            let case = v2::CASES
                .iter()
                .find(|case| case.name == name)
                .ok_or("unknown copc-v2 case")?;
            Ok(Case {
                clause: case.clause,
                expected: v2::expected(case, &v2::rows()?),
                bounded: case.name != "v2-class",
            })
        }
        _ => Err("source must be copc-v1 or copc-v2".into()),
    }
}

/// One observation's values; `None` is written as an empty (unavailable) field.
#[derive(Default)]
struct Observation {
    status: String,
    rows: Option<u64>,
    mean_z: Option<f64>,
    open_ns: Option<u64>,
    register_ns: Option<u64>,
    logical_ns: Option<u64>,
    physical_ns: Option<u64>,
    execute_ns: Option<u64>,
    query_ns: Option<u64>,
    stats: Option<CopcScanStats>,
    footprint_open: Option<u64>,
    footprint_physical: Option<u64>,
    footprint_execute: Option<u64>,
    disk_read_open: Option<u64>,
    disk_read_physical: Option<u64>,
    disk_read_execute: Option<u64>,
    peak_rss: Option<u64>,
}

fn nanos(started: Instant) -> Option<u64> {
    u64::try_from(started.elapsed().as_nanos()).ok()
}

fn context(table: &Arc<LocalPointTable>) -> datafusion::error::Result<SessionContext> {
    let context = SessionContext::new_with_config(SessionConfig::new().with_target_partitions(1));
    context.register_table("points", Arc::clone(table) as Arc<dyn TableProvider>)?;
    Ok(context)
}

fn has_filter(plan: &Arc<dyn ExecutionPlan>) -> bool {
    plan.exists(|node| Ok(node.downcast_ref::<FilterExec>().is_some()))
        .unwrap_or(false)
}

/// The first correctness check an observation fails, or `ok`.
fn check(
    expected: (u64, Option<f64>),
    observed: (u64, Option<f64>),
    residual_required: bool,
    residual: bool,
    expected_bounded: bool,
    bounded: Option<bool>,
) -> &'static str {
    if observed.0 != expected.0 {
        "mismatch:count"
    } else if observed.1.map(f64::to_bits) != expected.1.map(f64::to_bits) {
        // Exact: every partial sum is exact (007a contract §3).
        "mismatch:mean"
    } else if residual_required && !residual {
        "mismatch:residual"
    } else if bounded != Some(expected_bounded) {
        "mismatch:bounded"
    } else {
        "ok"
    }
}

/// Short, path-free error label: the `DataFusionError` variant name.
fn error_kind(error: &DataFusionError) -> String {
    let debug = format!("{error:?}");
    let kind: String = debug
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    format!("error:{kind}")
}

fn aggregate(batches: &[RecordBatch]) -> Option<(u64, Option<f64>)> {
    let batch = batches.first()?;
    let count = batch.column(0).as_any().downcast_ref::<Int64Array>()?;
    let mean = batch.column(1).as_any().downcast_ref::<Float64Array>()?;
    let count = u64::try_from(count.value(0)).ok()?;
    Some((count, (!mean.is_null(0)).then(|| mean.value(0))))
}

async fn observe(path: &Path, mode: CopcScanMode, case: &Case) -> Observation {
    let open = memory::sample();
    let mut observation = Observation {
        footprint_open: open.footprint,
        disk_read_open: open.disk_read,
        ..Default::default()
    };
    let expected = v2::count_and_mean_z(&case.expected);
    let result: datafusion::error::Result<()> = async {
        let started = Instant::now();
        let table = Arc::new(LocalPointTable::open_copc(path, mode)?);
        observation.open_ns = nanos(started);

        let started = Instant::now();
        let context = context(&table)?;
        observation.register_ns = nanos(started);

        let query = Instant::now();
        let sql = format!("SELECT COUNT(*), AVG(z) FROM points WHERE {}", case.clause);
        let frame = context.sql(&sql).await?;
        observation.logical_ns = nanos(query);

        let started = Instant::now();
        let task_ctx = Arc::new(frame.task_ctx());
        let plan = frame.create_physical_plan().await?;
        observation.physical_ns = nanos(started);
        let physical = memory::sample();
        (
            observation.footprint_physical,
            observation.disk_read_physical,
        ) = (physical.footprint, physical.disk_read);

        let started = Instant::now();
        let batches = collect(Arc::clone(&plan), task_ctx).await?;
        observation.execute_ns = nanos(started);
        observation.query_ns = nanos(query);
        let executed = memory::sample();
        (observation.footprint_execute, observation.disk_read_execute) =
            (executed.footprint, executed.disk_read);
        observation.peak_rss = memory::peak_rss_bytes();

        // Validation happens after the timed interval.
        observation.stats = table.last_copc_scan();
        let observed = aggregate(&batches).ok_or_else(|| {
            DataFusionError::Execution("aggregate result has an unexpected shape".into())
        })?;
        (observation.rows, observation.mean_z) = (Some(observed.0), observed.1);
        let selective = matches!(mode, CopcScanMode::Selective);
        observation.status = check(
            expected,
            observed,
            selective && case.bounded,
            has_filter(&plan),
            selective && case.bounded,
            observation.stats.map(|stats| stats.bounded),
        )
        .into();
        Ok(())
    }
    .await;
    if let Err(error) = result {
        observation.status = error_kind(&error);
    }
    observation
}

/// Untimed: every row of `SELECT x, y, z, classification` must equal the oracle.
async fn multiset_status(path: &Path, mode: CopcScanMode, case: &Case) -> String {
    let result: datafusion::error::Result<bool> = async {
        let table = Arc::new(LocalPointTable::open_copc(path, mode)?);
        let context = context(&table)?;
        let sql = format!(
            "SELECT x, y, z, classification FROM points WHERE {}",
            case.clause
        );
        let frame = context.sql(&sql).await?;
        let task_ctx = Arc::new(frame.task_ctx());
        let batches = collect(frame.create_physical_plan().await?, task_ctx).await?;
        let mut rows = Vec::new();
        for batch in &batches {
            let axis = |index: usize| {
                batch
                    .column(index)
                    .as_any()
                    .downcast_ref::<Float64Array>()
                    .ok_or_else(|| DataFusionError::Execution("axis is not Float64".into()))
            };
            let (x, y, z) = (axis(0)?, axis(1)?, axis(2)?);
            let classes = batch
                .column(3)
                .as_any()
                .downcast_ref::<UInt8Array>()
                .ok_or_else(|| DataFusionError::Execution("class is not UInt8".into()))?;
            for index in 0..batch.num_rows() {
                rows.push((
                    [x.value(index), y.value(index), z.value(index)],
                    classes.value(index),
                ));
            }
        }
        Ok(v2::same_multiset(&rows, &case.expected))
    }
    .await;
    match result {
        Ok(true) => "ok".into(),
        Ok(false) => "mismatch:multiset".into(),
        Err(error) => error_kind(&error),
    }
}

fn field<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

struct Labels<'a> {
    run_id: &'a str,
    source: &'a str,
    case: &'a str,
    mode: &'a str,
    process: &'a str,
}

fn csv_row(labels: &Labels<'_>, repetition: usize, warmup: bool, o: &Observation) -> String {
    let stat = |pick: fn(&CopcScanStats) -> u64| field(o.stats.as_ref().map(pick));
    [
        SCHEMA_VERSION.to_string(),
        labels.run_id.into(),
        labels.source.into(),
        labels.case.into(),
        labels.mode.into(),
        labels.process.into(),
        repetition.to_string(),
        warmup.to_string(),
        o.status.clone(),
        field(o.rows),
        field(o.mean_z),
        field(o.open_ns),
        field(o.register_ns),
        field(o.logical_ns),
        field(o.physical_ns),
        field(o.execute_ns),
        field(o.query_ns),
        field(o.stats.and_then(|stats| stats.revalidate_ns)),
        stat(|stats| stats.decode_ns),
        stat(|stats| stats.arrow_bytes),
        stat(|stats| stats.planned_points),
        stat(|stats| stats.candidate_rows),
        stat(|stats| stats.requested_bytes),
        stat(|stats| stats.read_calls),
        field(o.footprint_open),
        field(o.footprint_physical),
        field(o.footprint_execute),
        field(o.peak_rss),
        field(o.disk_read_open),
        field(o.disk_read_physical),
        field(o.disk_read_execute),
    ]
    .join(",")
}

#[cfg(target_os = "macos")]
mod memory {
    use std::mem::MaybeUninit;

    /// Process high-water resident size; `ru_maxrss` is in bytes on macOS and
    /// only rises during a process.
    pub fn peak_rss_bytes() -> Option<u64> {
        let mut usage = MaybeUninit::<libc::rusage>::zeroed();
        // SAFETY: getrusage writes one `rusage` into this correctly sized buffer.
        let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
        if status != 0 {
            return None;
        }
        // SAFETY: status 0 means getrusage initialized the whole struct.
        let usage = unsafe { usage.assume_init() };
        u64::try_from(usage.ru_maxrss).ok()
    }

    /// One `proc_pid_rusage` reading: current physical footprint (Activity
    /// Monitor's "Memory") and bytes this process has read from storage since it
    /// started (`ri_diskio_bytesread`, cumulative; page-cache hits don't count).
    pub fn sample() -> super::Sample {
        let Some(info) = rusage_v4() else {
            return super::Sample::default();
        };
        super::Sample {
            footprint: Some(info.ri_phys_footprint),
            disk_read: Some(info.ri_diskio_bytesread),
        }
    }

    fn rusage_v4() -> Option<libc::rusage_info_v4> {
        let mut info = MaybeUninit::<libc::rusage_info_v4>::zeroed();
        // SAFETY: flavor RUSAGE_INFO_V4 writes exactly one `rusage_info_v4` into
        // the buffer; the C API takes it as a `rusage_info_t *` pointer.
        let status = unsafe {
            libc::proc_pid_rusage(
                libc::getpid(),
                libc::RUSAGE_INFO_V4,
                info.as_mut_ptr().cast::<libc::rusage_info_t>(),
            )
        };
        if status != 0 {
            return None;
        }
        // SAFETY: status 0 means the call initialized the whole struct.
        Some(unsafe { info.assume_init() })
    }
}

#[cfg(not(target_os = "macos"))]
mod memory {
    pub fn peak_rss_bytes() -> Option<u64> {
        None
    }
    pub fn sample() -> super::Sample {
        super::Sample::default()
    }
}

/// Process readings taken together at one checkpoint; `None` is unavailable.
#[derive(Default)]
struct Sample {
    footprint: Option<u64>,
    disk_read: Option<u64>,
}

async fn run() -> Result<(), Box<dyn Error>> {
    if !cfg!(target_os = "macos") {
        return Err("memory units are defined for macOS only (ADR 0004)".into());
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [run_id, source, path, case_name, mode_name, process, output] = arguments.as_slice() else {
        return Err(
            "usage: engine_measurements <run-id> <copc-v1|copc-v2> <fixture> \
                    <case> <selective|full> <process> <observations.csv>"
                .into(),
        );
    };
    let mode = match mode_name.as_str() {
        "selective" => CopcScanMode::Selective,
        "full" => CopcScanMode::FullScan,
        _ => return Err("mode must be selective or full".into()),
    };
    let case = resolve(source, case_name)?;
    let path = Path::new(path);
    let labels = Labels {
        run_id,
        source,
        case: case_name,
        mode: mode_name,
        process,
    };

    let mut file = OpenOptions::new().create(true).append(true).open(output)?;
    if file.metadata()?.len() == 0 {
        writeln!(file, "{HEADER}")?;
    }
    let mut failures = 0;
    for repetition in 0..WARMUPS + REPETITIONS {
        let observation = observe(path, mode, &case).await;
        failures += usize::from(observation.status != "ok");
        writeln!(
            file,
            "{}",
            csv_row(&labels, repetition, repetition < WARMUPS, &observation)
        )?;
    }
    file.sync_all()?;
    let multiset = multiset_status(path, mode, &case).await;
    println!("clause={}", case.clause);
    println!("expected_rows={}", case.expected.len());
    println!("failed_observations={failures}");
    println!("multiset={multiset}");
    if failures > 0 || multiset != "ok" {
        return Err("correctness check failed; see observations.csv".into());
    }
    Ok(())
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("engine_measurements failed: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: (u64, Option<f64>) = (4, Some(101.75));

    #[test]
    fn correct_answers_pass_and_every_wrong_one_is_named() {
        assert_eq!(
            check(EXPECTED, EXPECTED, true, true, true, Some(true)),
            "ok"
        );
        // Controlled harness failures: a fast wrong answer must never read as ok.
        assert_eq!(
            check(EXPECTED, (3, Some(101.75)), true, true, true, Some(true)),
            "mismatch:count"
        );
        assert_eq!(
            check(EXPECTED, (4, Some(101.5)), true, true, true, Some(true)),
            "mismatch:mean"
        );
        assert_eq!(
            check(EXPECTED, (4, None), true, true, true, Some(true)),
            "mismatch:mean"
        );
        assert_eq!(
            check(EXPECTED, EXPECTED, true, false, true, Some(true)),
            "mismatch:residual"
        );
        assert_eq!(
            check(EXPECTED, EXPECTED, false, false, true, Some(false)),
            "mismatch:bounded"
        );
        assert_eq!(
            check(EXPECTED, EXPECTED, false, false, false, None),
            "mismatch:bounded",
            "a missing scan record is not a pass"
        );
        assert_eq!(
            check((0, None), (0, None), false, false, false, Some(false)),
            "ok"
        );
    }

    #[test]
    fn errors_are_labeled_by_kind_without_their_message() {
        let error = DataFusionError::Execution("/private/path changed".into());
        assert_eq!(error_kind(&error), "error:Execution");
    }

    #[test]
    fn unavailable_values_are_empty_fields_not_zero() {
        let labels = Labels {
            run_id: "r",
            source: "copc-v2",
            case: "v2-small",
            mode: "full",
            process: "0",
        };
        let observation = Observation {
            status: "error:Execution".into(),
            ..Default::default()
        };
        let row = csv_row(&labels, 0, true, &observation);
        assert_eq!(row.split(',').count(), HEADER.split(',').count());
        assert!(row.starts_with("2,r,copc-v2,v2-small,full,0,0,true,error:Execution,,"));
        assert!(!row.contains(",0,0,0"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn process_readings_are_available_and_disk_reads_only_grow() {
        let first = memory::sample();
        let second = memory::sample();
        assert!(first.footprint.is_some_and(|bytes| bytes > 0));
        assert!(memory::peak_rss_bytes().is_some_and(|bytes| bytes > 0));
        // Cumulative per process: a later reading is never smaller.
        assert!(second.disk_read >= first.disk_read && first.disk_read.is_some());
    }

    #[test]
    fn contract_cases_resolve_to_oracle_rows() {
        let q1 = resolve("copc-v1", "v1-q1").unwrap();
        assert_eq!(v2::count_and_mean_z(&q1.expected), EXPECTED);
        assert!(
            resolve("copc-v1", "v1-control")
                .unwrap()
                .expected
                .is_empty()
        );
        assert_eq!(resolve("copc-v1", "v1-whole").unwrap().expected.len(), 10);
        let class = resolve("copc-v2", "v2-class").unwrap();
        assert!(!class.bounded && class.expected.len() == 4991);
        assert_eq!(resolve("copc-v2", "v2-small").unwrap().expected.len(), 88);
        assert!(resolve("copc-v3", "v2-small").is_err());
        assert!(resolve("copc-v2", "v1-q1").is_err());
    }
}
