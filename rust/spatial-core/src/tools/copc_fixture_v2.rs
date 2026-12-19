//! Seeded synthetic COPC fixture recipe, version 2 (Lesson 007b), and its oracle.
//!
//! 10,000 rows from [`PointCloudGenerator`] (`chacha8-grid-v1`, seed [`SEED`]) in
//! generator order. Coordinates are quarter-metre values in [-1024, 1023.75] in the
//! same explicitly synthetic local frame as v1, so they are exact at the 0.25 scale.
//! The one change from the generator: class 12 is written as 1, because las 0.9
//! (which copc-rs writes with) rejects 12 as the retired overlap class
//! ([`UNWRITABLE_CLASS`]). The oracle reads the same mapped rows.
//!
//! Expected answers come from these rows and plain Rust predicates ([`CASES`]): no
//! SQL, copc-rs or file read is involved. File fidelity is checked separately by an
//! independent las 0.11 decode before the fixture is published.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::error::{DataFusionError, Result};

use crate::source::{CopcScanMode, LocalPointTable};
use crate::tools::copc_fixture::{Recipe, Row, write_recipe};
use crate::tools::point_cloud::{GENERATOR_VERSION, PointCloudGenerator};

/// Recipe identity recorded in `layout.txt`.
pub const RECIPE: &str = "synthetic_copc_v2";
pub const SEED: u64 = 7;
pub const POINT_COUNT: usize = 10_000;
pub const OFFSETS: [f64; 3] = [0.0; 3];
/// copc-rs requires min < max; greedy filling is forced by `num_points < 1`.
pub const MIN_NODE_POINTS: i32 = 1;
/// Small enough that uniform points need three octree levels (root, 8, ~64 nodes).
pub const MAX_NODE_POINTS: i32 = 250;
/// Generator class that las 0.9 cannot write, and the class written instead.
pub const UNWRITABLE_CLASS: u8 = 12;
pub const REPLACEMENT_CLASS: u8 = 1;

const SOURCE: &str = "chacha8-grid-v1 seed=7 count=10000 class12->1";

fn fixture_error(message: impl Into<String>) -> DataFusionError {
    DataFusionError::Execution(format!("COPC fixture {RECIPE}: {}", message.into()))
}

/// The recipe's rows in writer input order: generator rows with class 12 mapped to 1.
pub fn rows() -> Result<Vec<Row>> {
    debug_assert_eq!(GENERATOR_VERSION, "chacha8-grid-v1");
    let mut generator = PointCloudGenerator::new(SEED, POINT_COUNT);
    let mut rows = Vec::with_capacity(POINT_COUNT);
    while let Some(batch) = generator.next_batch(1024)? {
        let axis = |index: usize| {
            batch
                .column(index)
                .as_any()
                .downcast_ref::<Float64Array>()
                .ok_or_else(|| fixture_error("generator axis is not Float64"))
        };
        let (x, y, z) = (axis(0)?, axis(1)?, axis(2)?);
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .ok_or_else(|| fixture_error("generator class is not UInt8"))?;
        for index in 0..batch.num_rows() {
            let class = match classes.value(index) {
                UNWRITABLE_CLASS => REPLACEMENT_CLASS,
                class => class,
            };
            rows.push(([x.value(index), y.value(index), z.value(index)], class));
        }
    }
    Ok(rows)
}

/// One fixture v2 query: an SQL `WHERE` clause and the same predicate in plain Rust.
#[derive(Debug, Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub clause: &'static str,
    pub matches: fn(&Row) -> bool,
}

fn inside(row: &Row, low: f64, high: f64) -> bool {
    row.0.iter().all(|value| (low..=high).contains(value))
}

/// The 007a contract's fixture v2 cases. Bounds use only the `>=`/`<=` forms the
/// provider pushes down; `v2-class` is Unsupported, so both modes scan everything.
pub const CASES: [Case; 5] = [
    Case {
        name: "v2-small",
        clause: "x >= 100 AND x <= 500 AND y >= 100 AND y <= 500 AND z >= 100 AND z <= 500",
        matches: |row| inside(row, 100.0, 500.0),
    },
    Case {
        name: "v2-octant",
        clause: "x >= 10 AND x <= 1000 AND y >= 10 AND y <= 1000 AND z >= 10 AND z <= 1000",
        matches: |row| inside(row, 10.0, 1000.0),
    },
    Case {
        name: "v2-slab",
        clause: "x <= -768",
        matches: |row| row.0[0] <= -768.0,
    },
    Case {
        name: "v2-whole",
        clause: "x >= -1024 AND x <= 1024 AND y >= -1024 AND y <= 1024 \
                 AND z >= -1024 AND z <= 1024",
        matches: |row| inside(row, -1024.0, 1024.0),
    },
    Case {
        name: "v2-class",
        clause: "classification < 128",
        matches: |row| row.1 < 128,
    },
];

/// Rows of `rows` that satisfy `case`, in input order.
pub fn expected(case: &Case, rows: &[Row]) -> Vec<Row> {
    rows.iter()
        .copied()
        .filter(|row| (case.matches)(row))
        .collect()
}

/// Row count and mean z (None when empty).
///
/// Every z is a multiple of 0.25 with |z| <= 1024, so each partial sum of up to
/// 10,000 values is an integer number of quarters below 2^26 and therefore exact
/// in f64 in any order: the result is bit-identical to any correct `AVG(z)`.
pub fn count_and_mean_z(rows: &[Row]) -> (u64, Option<f64>) {
    let sum: f64 = rows.iter().map(|row| row.0[2]).sum();
    let count = rows.len() as u64;
    (count, (count > 0).then(|| sum / count as f64))
}

fn row_order(a: &Row, b: &Row) -> Ordering {
    (0..3)
        .map(|axis| a.0[axis].total_cmp(&b.0[axis]))
        .find(|order| order.is_ne())
        .unwrap_or_else(|| a.1.cmp(&b.1))
}

/// Whether two row lists are equal as multisets (order ignored, repeats counted).
/// O(n log n), unlike v1's label matching.
pub fn same_multiset(a: &[Row], b: &[Row]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    a.sort_unstable_by(row_order);
    b.sort_unstable_by(row_order);
    a.iter()
        .zip(&b)
        .all(|(left, right)| row_order(left, right).is_eq())
}

/// Decode a whole LAS/LAZ/COPC file with las 0.11, independent of copc-rs.
pub fn independent_decode(path: &Path) -> Result<Vec<Row>> {
    let external = |error: las::Error| DataFusionError::External(Box::new(error));
    let points = las::Reader::from_path(path)
        .and_then(|mut reader| reader.read_all())
        .map_err(external)?;
    Ok(points
        .x()
        .zip(points.y())
        .zip(points.z())
        .zip(points.classification())
        .map(|(((x, y), z), class)| ([x, y, z], class))
        .collect())
}

/// Write fixture v2 into `directory`, which must not exist yet; return the path of
/// `fixture.copc.laz` and the observed layout (also written to `layout.txt`).
///
/// Before publishing the final name it checks that copc-rs and las 0.11 both decode
/// exactly the recipe rows, and that [`LocalPointTable::open_copc`] accepts the
/// file (single hierarchy page, format and size ceilings). Existing paths are never
/// reused or overwritten.
pub fn write_fixture(directory: &Path) -> Result<(PathBuf, String)> {
    let rows = rows()?;
    let recipe = Recipe {
        name: RECIPE,
        source: SOURCE,
        offsets: OFFSETS,
        min_node_points: MIN_NODE_POINTS,
        max_node_points: MAX_NODE_POINTS,
        rows: &rows,
    };
    write_recipe(
        directory,
        &recipe,
        &|partial, decoded| {
            if !same_multiset(decoded, &rows) {
                return Err(fixture_error("copc-rs read-back differs from the recipe"));
            }
            if !same_multiset(&independent_decode(partial)?, &rows) {
                return Err(fixture_error("las 0.11 decode differs from the recipe"));
            }
            LocalPointTable::open_copc(partial, CopcScanMode::Selective)?;
            Ok(())
        },
        &|node_rows| {
            let low = node_rows.iter().filter(|row| row.1 < 128).count();
            Ok(format!("class<128:{low}"))
        },
    )
}

#[cfg(test)]
mod tests;
