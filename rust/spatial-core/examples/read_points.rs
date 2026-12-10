//! Read a supplied local source without creating or modifying it.

use std::error::Error;
use std::io::Write;
use std::path::Path;

use spatial_core::reader::LocalPointReader;

fn read_source(path: &Path, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let mut reader = LocalPointReader::open(path)?;
    let metadata = reader.metadata();
    writeln!(
        output,
        "format=LAS{}.{} point_format={} declared_rows={} scales={:?} offsets={:?} crs_records={} frame=native_xyz units=unknown",
        metadata.las_version.0,
        metadata.las_version.1,
        metadata.point_format,
        metadata.declared_point_count,
        metadata.scales,
        metadata.offsets,
        metadata.crs_vlrs.len(),
    )?;
    let mut total = 0;
    while let Some(batch) = reader.next_batch(2)? {
        total += batch.num_rows();
        writeln!(output, "batch_rows={}", batch.num_rows())?;
    }
    writeln!(output, "complete rows={total}")?;
    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let path = arguments.next().ok_or("usage: read_points <source.las>")?;
    if arguments.next().is_some() {
        return Err("usage: read_points <source.las>".into());
    }
    read_source(Path::new(&path), &mut std::io::stdout().lock())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("read_points failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
#[path = "read_points/tests.rs"]
mod tests;
