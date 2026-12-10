//! Create the version-1 five-record fixture in a new, explicit run directory.

use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;

fn write_fixture(directory: &Path) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = directory
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    // A new run owns both names; existing runs are never reused or overwritten.
    fs::create_dir(directory)?;
    let partial = directory.join("fixture.las.partial");
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)?;
    let mut builder = las::Builder::from((1, 4));
    builder.point_format = las::point::Format::new(6)?;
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
    let mut writer = las::Writer::new(BufWriter::new(file), builder.into_header()?)?;
    // Decoded values from 004a's independently calculated raw-integer table.
    for (xyz, class) in [
        ([1000.0, -2000.0, 100.0], 2),
        ([1001.0, -1999.0, 101.0], 2),
        ([1001.0, -1999.0, 101.0], 2),
        ([1002.0, -1998.0, 102.0], 3),
        ([1002.25, -1999.0, 101.0], 2),
    ] {
        writer.write_point(las::Point {
            x: xyz[0],
            y: xyz[1],
            z: xyz[2],
            classification: las::point::Classification::new(class)?,
            gps_time: Some(0.0),
            ..Default::default()
        })?;
    }
    writer.into_inner()?.flush()?;
    fs::rename(partial, directory.join("fixture.las"))?;
    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let directory = arguments
        .next()
        .ok_or("usage: write_reader_fixture <new-run-directory>")?;
    if arguments.next().is_some() {
        return Err("usage: write_reader_fixture <new-run-directory>".into());
    }
    let directory = Path::new(&directory);
    write_fixture(directory)?;
    println!(
        "created={} recipe=synthetic_reader_v1 rows=5 frame=synthetic_cartesian_metres crs=absent",
        directory.join("fixture.las").display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("write_reader_fixture failed: {error}");
        std::process::exit(1);
    }
}
