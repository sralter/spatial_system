//! Create seeded synthetic COPC fixture v2 in a new, explicit run directory (Lesson 007b).
//!
//! Thin wrapper over [`spatial_core::tools::copc_fixture_v2::write_fixture`], which
//! writes 10,000 `chacha8-grid-v1` rows (seed 7, class 12 written as 1) with
//! copc-rs greedy filling. Before publishing it checks that copc-rs and an
//! independent las 0.11 decode both return exactly those rows, and that
//! `LocalPointTable::open_copc` accepts the file. Existing runs are never
//! overwritten.

use std::error::Error;
use std::path::Path;

use spatial_core::tools::copc_fixture_v2::{self as recipe, write_fixture};

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let usage = "usage: write_copc_fixture_v2 <new-run-directory>";
    let directory = arguments.next().ok_or(usage)?;
    if arguments.next().is_some() {
        return Err(usage.into());
    }
    let (fixture, layout) = write_fixture(Path::new(&directory))?;
    print!("{layout}");
    // Oracle answers from the recipe rows and plain predicates (no SQL or file read).
    let rows = recipe::rows()?;
    for case in &recipe::CASES {
        let (count, mean_z) = recipe::count_and_mean_z(&recipe::expected(case, &rows));
        println!(
            "oracle case={} rows={count} mean_z={mean_z:?} where={}",
            case.name, case.clause
        );
    }
    println!(
        "created={} frame=synthetic_local_metres crs=LOCAL_CS(not georeferenced)",
        fixture.display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("write_copc_fixture_v2 failed: {error}");
        std::process::exit(1);
    }
}
