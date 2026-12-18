//! Create synthetic COPC fixture v1 in a new, explicit run directory (Lesson 006a).
//!
//! Thin wrapper over [`spatial_core::tools::copc_fixture::write_fixture`], which
//! writes with copc-rs's deterministic greedy filling, reads the file back, checks
//! each node's rows lie inside its closed octree cube, and records that actual
//! layout in `layout.txt`. Byte offsets may differ between runs; rows and node
//! membership are the recipe's reproducible content. Existing runs are never
//! overwritten.

use std::error::Error;
use std::path::Path;

use spatial_core::tools::copc_fixture::write_fixture;

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let usage = "usage: write_copc_fixture <new-run-directory>";
    let directory = arguments.next().ok_or(usage)?;
    if arguments.next().is_some() {
        return Err(usage.into());
    }
    let (fixture, layout) = write_fixture(Path::new(&directory))?;
    print!("{layout}");
    println!(
        "created={} frame=synthetic_local_metres crs=LOCAL_CS(not georeferenced)",
        fixture.display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("write_copc_fixture failed: {error}");
        std::process::exit(1);
    }
}
