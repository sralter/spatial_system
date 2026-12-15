//! Read-only Lesson 006a probe of synthetic COPC fixture v1.
//!
//! Compares an independent las/laz full scan, copc-rs full and bounded scans and
//! exact residual predicates with hand-derived expected rows. Reports two
//! skipped-work signals at their actual layers: copc-rs's planned decode count
//! (`PointIter::size_hint`, from hierarchy point counts) and bytes/read calls the
//! copc-rs/laz decoder requested from its in-memory Read source. Neither is
//! file-system or disk I/O. Also probes error behavior. Not a benchmark.

#[path = "common/copc_fixture_v1.rs"]
mod recipe;

use std::error::Error;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use copc_rs::{Bounds, BoundsSelection, CopcReader, LodSelection, Vector};
use recipe::Row;

/// Counts decoder read requests; can inject a read failure once armed.
struct Counting {
    inner: Cursor<Vec<u8>>,
    bytes: Arc<AtomicU64>,
    calls: Arc<AtomicU64>,
    fail: Arc<AtomicBool>,
}

impl Read for Counting {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.fail.load(Relaxed) {
            return Err(io::Error::other("injected read failure"));
        }
        let count = self.inner.read(buffer)?;
        self.bytes.fetch_add(count as u64, Relaxed);
        self.calls.fetch_add(1, Relaxed);
        Ok(count)
    }
}

impl Seek for Counting {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.inner.seek(position)
    }
}

struct Opened {
    reader: CopcReader<Counting>,
    bytes: Arc<AtomicU64>,
    calls: Arc<AtomicU64>,
    fail: Arc<AtomicBool>,
}

fn open(data: &[u8]) -> Result<Opened, copc_rs::Error> {
    let bytes = Arc::new(AtomicU64::new(0));
    let calls = Arc::new(AtomicU64::new(0));
    let fail = Arc::new(AtomicBool::new(false));
    let reader = CopcReader::new(Counting {
        inner: Cursor::new(data.to_vec()),
        bytes: Arc::clone(&bytes),
        calls: Arc::clone(&calls),
        fail: Arc::clone(&fail),
    })?;
    // Count only point-query work, not header/VLR/hierarchy loading.
    bytes.store(0, Relaxed);
    calls.store(0, Relaxed);
    Ok(Opened {
        reader,
        bytes,
        calls,
        fail,
    })
}

struct Scan {
    planned: usize,
    rows: Vec<Row>,
    bytes: u64,
    calls: u64,
}

fn scan(data: &[u8], levels: LodSelection, bounds: Option<Bounds>) -> Result<Scan, copc_rs::Error> {
    let mut opened = open(data)?;
    let selection = bounds.map_or(BoundsSelection::All, BoundsSelection::Within);
    let iter = opened.reader.points(levels, selection)?;
    let planned = iter.size_hint().0;
    let rows = iter
        .map(|p| ([p.x, p.y, p.z], u8::from(p.classification)))
        .collect();
    Ok(Scan {
        planned,
        rows,
        bytes: opened.bytes.load(Relaxed),
        calls: opened.calls.load(Relaxed),
    })
}

/// Independent baseline: the project's las 0.11.2 + laz 0.13 reads the file as
/// ordinary LAZ, without copc-rs's hierarchy traversal or decoder.
fn las_full_scan(path: &Path) -> Result<Vec<Row>, Box<dyn Error>> {
    let mut reader = las::Reader::from_path(path)?;
    let header = reader.header();
    let has = |user: &str, record: u16| {
        header
            .all_vlrs()
            .any(|vlr| vlr.user_id == user && vlr.record_id == record)
    };
    println!(
        "las_baseline version={:?} point_format={} declared_points={} \
         scales=[{}, {}, {}] offsets=[{}, {}, {}] wkt_vlr={} copc_info_vlr={} copc_hierarchy_evlr={}",
        header.version(),
        header.point_format(),
        header.number_of_points(),
        header.transforms().x.scale,
        header.transforms().y.scale,
        header.transforms().z.scale,
        header.transforms().x.offset,
        header.transforms().y.offset,
        header.transforms().z.offset,
        has("LASF_Projection", 2112),
        has("copc", 1),
        has("copc", 1000),
    );
    let points = reader.read_all()?;
    Ok(points
        .x()
        .zip(points.y())
        .zip(points.z())
        .zip(points.classification())
        .map(|(((x, y), z), class)| ([x, y, z], class))
        .collect())
}

type Side = [Option<f64>; 2];

struct Query {
    name: &'static str,
    sql: &'static str,
    /// Proposed extracted bounds per axis; all None means no extraction (full scan).
    bounds: [Side; 3],
    exact: fn(&Row) -> bool,
    expected: &'static [&'static str],
}

const NONE: Side = [None, None];

fn queries() -> Vec<Query> {
    vec![
        Query {
            name: "Q1_low_box",
            sql: "x >= 1000 AND x <= 1005 AND y <= 2005",
            bounds: [[Some(1000.0), Some(1005.0)], [None, Some(2005.0)], NONE],
            exact: |(p, _)| p[0] >= 1000.0 && p[0] <= 1005.0 && p[1] <= 2005.0,
            expected: &[
                "a1_low",
                "a2_low_duplicate",
                "a3_low_class6",
                "r1_min_corner",
            ],
        },
        Query {
            name: "Q2_touching_face",
            sql: "x >= 1006 AND x <= 1008 AND y <= 2004 AND z <= 104",
            bounds: [
                [Some(1006.0), Some(1008.0)],
                [None, Some(2004.0)],
                [None, Some(104.0)],
            ],
            exact: |(p, _)| p[0] >= 1006.0 && p[0] <= 1008.0 && p[1] <= 2004.0 && p[2] <= 104.0,
            expected: &["f1_face_x1008"],
        },
        Query {
            name: "Q3_class_only",
            sql: "classification = 6",
            bounds: [NONE; 3],
            exact: |(_, class)| *class == 6,
            expected: &["a3_low_class6", "r4_high_class6"],
        },
        Query {
            name: "Q4_or_disjoint",
            sql: "x <= 1001 OR x >= 1015",
            bounds: [NONE; 3],
            exact: |(p, _)| p[0] <= 1001.0 || p[0] >= 1015.0,
            expected: &["r1_min_corner", "r2_max_corner"],
        },
        Query {
            name: "Q5_empty_gap",
            sql: "x >= 1005 AND x <= 1007 AND y >= 2010",
            bounds: [[Some(1005.0), Some(1007.0)], [Some(2010.0), None], NONE],
            exact: |(p, _)| p[0] >= 1005.0 && p[0] <= 1007.0 && p[1] >= 2010.0,
            expected: &[],
        },
    ]
}

/// Unbounded sides use the root cube, which the writer's containment check and
/// copc-rs's own traversal already trust; out-of-range literals are probed below.
fn to_bounds(sides: &[Side; 3], root: &Bounds) -> Option<Bounds> {
    if sides.iter().all(|side| side == &NONE) {
        return None;
    }
    let pick = |axis: usize, end: usize, default: f64| sides[axis][end].unwrap_or(default);
    Some(Bounds {
        min: Vector {
            x: pick(0, 0, root.min.x),
            y: pick(1, 0, root.min.y),
            z: pick(2, 0, root.min.z),
        },
        max: Vector {
            x: pick(0, 1, root.max.x),
            y: pick(1, 1, root.max.y),
            z: pick(2, 1, root.max.z),
        },
    })
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
        .unwrap_or_else(|| "non-string panic payload".into())
}

fn run() -> Result<bool, Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let usage = "usage: inspect_copc_fixture <fixture.copc.laz>";
    let path = arguments.next().ok_or(usage)?;
    if arguments.next().is_some() {
        return Err(usage.into());
    }
    let path = Path::new(&path);
    let data = std::fs::read(path)?;
    println!("fixture_bytes={}", data.len());
    let mut ok = true;
    let mut check = |label: &str, passed: bool| {
        println!("check {label}: {}", if passed { "PASS" } else { "FAIL" });
        ok &= passed;
    };

    let las_rows = las_full_scan(path)?;
    check(
        "las_full_scan_equals_recipe",
        las_rows.len() == recipe::POINTS.len() && recipe::labels_for(&las_rows).is_some(),
    );
    let copc_full = scan(&data, LodSelection::All, None)?;
    let mut sorted_las = las_rows.clone();
    let mut sorted_copc = copc_full.rows.clone();
    for rows in [&mut sorted_las, &mut sorted_copc] {
        rows.sort_by(|a, b| a.partial_cmp(b).expect("finite rows"));
    }
    check(
        "copc_full_scan_bitwise_equals_las_full_scan",
        sorted_las == sorted_copc,
    );
    println!(
        "full_scan planned_decode={} rows={} decoder_bytes={} decoder_read_calls={}",
        copc_full.planned,
        copc_full.rows.len(),
        copc_full.bytes,
        copc_full.calls
    );
    for level in 0..3 {
        let only = scan(&data, LodSelection::Level(level), None)?;
        println!("level_only={level} rows={}", only.rows.len());
    }

    let root = {
        let opened = open(&data)?;
        let info = opened.reader.copc_info();
        let h = info.halfsize;
        Bounds {
            min: Vector {
                x: info.center.x - h,
                y: info.center.y - h,
                z: info.center.z - h,
            },
            max: Vector {
                x: info.center.x + h,
                y: info.center.y + h,
                z: info.center.z + h,
            },
        }
    };
    println!("root_cube min={:?} max={:?}", root.min, root.max);

    for query in queries() {
        let bounds = to_bounds(&query.bounds, &root);
        let selected = scan(&data, LodSelection::All, bounds)?;
        let candidates = recipe::labels_for(&selected.rows).ok_or("candidate not in recipe")?;
        let exact: Vec<Row> = selected.rows.iter().copied().filter(query.exact).collect();
        let reference: Vec<Row> = las_rows.iter().copied().filter(query.exact).collect();
        let exact_labels = recipe::labels_for(&exact).ok_or("exact row not in recipe")?;
        println!(
            "{} sql=\"{}\" extracted={} planned_decode={}/{} decoder_bytes={}/{} \
             read_calls={}/{} candidates={:?} exact={:?}",
            query.name,
            query.sql,
            bounds.is_some(),
            selected.planned,
            copc_full.planned,
            selected.bytes,
            copc_full.bytes,
            selected.calls,
            copc_full.calls,
            candidates,
            exact_labels
        );
        check(
            &format!("{}_exact_equals_hand_expected", query.name),
            exact_labels == query.expected,
        );
        check(
            &format!("{}_exact_equals_las_full_scan_residual", query.name),
            Some(exact_labels.clone()) == recipe::labels_for(&reference),
        );
    }

    // Probe: a finite literal outside the i32 raw range after scale/offset.
    let mut huge = root;
    huge.max.x = 1.0e12;
    match open(&data)?
        .reader
        .points(LodSelection::All, BoundsSelection::Within(huge))
    {
        Ok(_) => println!("probe_out_of_range_literal: accepted"),
        Err(error) => println!("probe_out_of_range_literal: error \"{error}\""),
    }
    // Probe: inverted bounds (an unsatisfiable conjunction such as x>=5 AND x<=3).
    let mut inverted = root;
    inverted.min.x = 1007.0;
    inverted.max.x = 1003.0;
    let empty = scan(&data, LodSelection::All, Some(inverted))?;
    println!(
        "probe_inverted_bounds: planned_decode={} rows={}",
        empty.planned,
        empty.rows.len()
    );
    // Probe: decoder read failure inside PointIter::next, which unwraps.
    let mut opened = open(&data)?;
    let iter = opened
        .reader
        .points(LodSelection::All, BoundsSelection::All)?;
    opened.fail.store(true, Relaxed);
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| iter.count()));
    match outcome {
        Ok(count) => println!("probe_read_failure: no panic, rows={count}"),
        Err(payload) => println!(
            "probe_read_failure: panic caught by catch_unwind -> \"{}\"",
            panic_text(payload.as_ref())
        ),
    }
    Ok(ok)
}

fn main() {
    match run() {
        Ok(true) => println!("result=all checks passed"),
        Ok(false) => {
            println!("result=checks failed");
            std::process::exit(2);
        }
        Err(error) => {
            eprintln!("inspect_copc_fixture failed: {error}");
            std::process::exit(1);
        }
    }
}
