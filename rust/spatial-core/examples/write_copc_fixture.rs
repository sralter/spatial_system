//! Create synthetic COPC fixture v1 in a new, explicit run directory (Lesson 006a).
//!
//! Writes `fixture.copc.laz` with copc-rs's deterministic greedy filling, reads it
//! back, partitions decoded rows by the writer's hierarchy entries, checks each
//! node's rows lie inside its closed octree cube, and records that actual layout in
//! `layout.txt`. Byte offsets may differ between runs; rows and node membership
//! are the recipe's reproducible content. Existing runs are never overwritten.

#[path = "common/copc_fixture_v1.rs"]
mod recipe;

use std::error::Error;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;

use copc_rs::{BoundsSelection, CopcReader, CopcWriter, LodSelection};

fn points() -> Result<Vec<las09::Point>, Box<dyn Error>> {
    recipe::POINTS
        .iter()
        .map(|(_, [x, y, z], class)| {
            Ok(las09::Point {
                x: *x,
                y: *y,
                z: *z,
                return_number: 1,
                number_of_returns: 1,
                classification: las09::point::Classification::new(*class)?,
                gps_time: Some(0.0),
                ..Default::default()
            })
        })
        .collect()
}

fn header() -> Result<las09::Header, Box<dyn Error>> {
    let mut builder = las09::Builder::from((1, 4));
    builder.point_format = las09::point::Format::new(6)?;
    let transform = |offset| las09::Transform {
        scale: recipe::SCALE,
        offset,
    };
    builder.transforms = las09::Vector {
        x: transform(recipe::OFFSETS[0]),
        y: transform(recipe::OFFSETS[1]),
        z: transform(recipe::OFFSETS[2]),
    };
    let mut wkt = recipe::WKT.as_bytes().to_vec();
    wkt.push(0); // LAS WKT strings are null-terminated.
    builder.vlrs.push(las09::Vlr {
        user_id: "LASF_Projection".into(),
        record_id: 2112,
        description: "OGC WKT1 synthetic frame".into(),
        data: wkt,
    });
    let mut header = builder.into_header()?;
    // copc-rs derives the octree cube from these header bounds.
    for point in points()? {
        header.add_point(&point);
    }
    Ok(header)
}

struct Node {
    key: [i32; 4],
    offset: u64,
    bytes: i32,
    points: i32,
}

fn write_fixture(directory: &Path) -> Result<String, Box<dyn Error>> {
    if let Some(parent) = directory
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    // A new run owns every name; existing runs are never reused or overwritten.
    fs::create_dir(directory)?;
    let partial = directory.join("fixture.copc.laz.partial");
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)?;
    let mut sink = BufWriter::new(file);
    let (centre, halfsize, mut nodes) = {
        let mut writer = CopcWriter::new(
            &mut sink,
            header()?,
            recipe::MIN_NODE_POINTS,
            recipe::MAX_NODE_POINTS,
        )?;
        // num_points < 1 selects greedy filling: no random node choice.
        writer.write(points()?, 0)?;
        let info = writer.copc_info();
        let nodes: Vec<Node> = writer
            .hierarchy_entries()
            .entries
            .iter()
            .map(|entry| Node {
                key: [entry.key.level, entry.key.x, entry.key.y, entry.key.z],
                offset: entry.offset,
                bytes: entry.byte_size,
                points: entry.point_count,
            })
            .collect();
        (
            [info.center.x, info.center.y, info.center.z],
            info.halfsize,
            nodes,
        )
    };
    sink.into_inner()?.sync_all()?;

    // Read back before publishing the final name. copc-rs decodes selected nodes in
    // ascending chunk offset, so consecutive point_count runs identify each node.
    nodes.sort_by_key(|node| node.offset);
    let mut reader = CopcReader::from_path(&partial)?;
    let rows: Vec<recipe::Row> = reader
        .points(LodSelection::All, BoundsSelection::All)?
        .map(|p| ([p.x, p.y, p.z], u8::from(p.classification)))
        .collect();
    if recipe::labels_for(&rows).is_none() || rows.len() != recipe::POINTS.len() {
        return Err("read-back rows differ from the recipe".into());
    }
    let mut layout = String::new();
    writeln!(
        layout,
        "recipe=synthetic_copc_v1 writer=copc-rs-0.5.0 fill=greedy points={} \
         scale={} offsets={:?} min_node={} max_node={}",
        rows.len(),
        recipe::SCALE,
        recipe::OFFSETS,
        recipe::MIN_NODE_POINTS,
        recipe::MAX_NODE_POINTS
    )?;
    writeln!(layout, "cube_centre={centre:?} halfsize={halfsize}")?;
    let mut remaining = rows.as_slice();
    for node in &nodes {
        let count = usize::try_from(node.points)?;
        if count > remaining.len() {
            return Err("hierarchy point counts exceed decoded rows".into());
        }
        let (node_rows, rest) = remaining.split_at(count);
        remaining = rest;
        let [level, kx, ky, kz] = node.key;
        let side = 2.0 * halfsize / f64::from(1_u32 << level);
        let mut cube = [[0.0; 2]; 3];
        for (axis, key) in [kx, ky, kz].into_iter().enumerate() {
            let min = centre[axis] - halfsize + f64::from(key) * side;
            cube[axis] = [min, min + side];
        }
        // Closed-cube containment: a writer placing points outside its node's cube
        // would make node-level pruning unsafe.
        if node_rows.iter().any(|(xyz, _)| {
            (0..3).any(|axis| xyz[axis] < cube[axis][0] || xyz[axis] > cube[axis][1])
        }) {
            return Err(format!("node {:?} has a row outside its cube", node.key).into());
        }
        let labels = recipe::labels_for(node_rows).ok_or("node rows not in recipe")?;
        writeln!(
            layout,
            "node level={level} key=({kx},{ky},{kz}) offset={} bytes={} points={} \
             cube=x{:?} y{:?} z{:?} rows={}",
            node.offset,
            node.bytes,
            node.points,
            cube[0],
            cube[1],
            cube[2],
            labels.join(",")
        )?;
    }
    if !remaining.is_empty() {
        return Err("decoded rows exceed hierarchy point counts".into());
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join("layout.txt"))?;
    file.write_all(layout.as_bytes())?;
    file.sync_all()?;
    fs::rename(partial, directory.join("fixture.copc.laz"))?;
    Ok(layout)
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let usage = "usage: write_copc_fixture <new-run-directory>";
    let directory = arguments.next().ok_or(usage)?;
    if arguments.next().is_some() {
        return Err(usage.into());
    }
    let directory = Path::new(&directory);
    let layout = write_fixture(directory)?;
    print!("{layout}");
    println!(
        "created={} frame=synthetic_local_metres crs=LOCAL_CS(not georeferenced)",
        directory.join("fixture.copc.laz").display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("write_copc_fixture failed: {error}");
        std::process::exit(1);
    }
}
