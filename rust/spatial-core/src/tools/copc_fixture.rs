//! Hand-authored synthetic COPC fixture recipe, version 1, and its writer.
//!
//! Accepted in Lesson 006a; moved here from `examples/common/` in 006b so library
//! tests and examples share one recipe. Coordinates are native-frame metres in an
//! explicitly synthetic local frame and are exact multiples of the 0.25 scale, so
//! raw integers and decoded f64 values are exact. Input order matters: copc-rs
//! greedy filling puts the first [`MAX_NODE_POINTS`] points in the root (an
//! internal node). Rows and node membership are reproducible; byte offsets are not
//! (copc-rs drains open chunks from a `HashMap`).

use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use copc_rs::{BoundsSelection, CopcReader, CopcWriter, LodSelection};
use datafusion::error::{DataFusionError, Result};

/// Recipe identity recorded in `layout.txt`.
pub const RECIPE: &str = "synthetic_copc_v1";

/// Point label, native [x, y, z] and classification byte, in writer input order.
pub const POINTS: [(&str, [f64; 3], u8); 10] = [
    ("r1_min_corner", [1000.0, 2000.0, 100.0], 2),
    ("r2_max_corner", [1016.0, 2016.0, 116.0], 2),
    ("r3_centre", [1008.0, 2008.0, 108.0], 2),
    ("r4_high_class6", [1012.0, 2012.0, 112.0], 6),
    ("a1_low", [1002.0, 2002.0, 102.0], 2),
    ("a2_low_duplicate", [1002.0, 2002.0, 102.0], 2),
    ("a3_low_class6", [1004.0, 2003.0, 103.0], 6),
    ("b1_high", [1014.0, 2014.0, 114.0], 2),
    ("b2_high", [1010.0, 2010.0, 110.0], 2),
    ("f1_face_x1008", [1008.0, 2002.0, 102.0], 2),
];

pub const SCALE: f64 = 0.25;
pub const OFFSETS: [f64; 3] = [1000.0, 2000.0, 100.0];
/// copc-rs requires min < max; greedy filling is forced by `num_points < 1`.
pub const MIN_NODE_POINTS: i32 = 1;
pub const MAX_NODE_POINTS: i32 = 4;

/// Decoded row as native [x, y, z] plus classification byte.
pub type Row = ([f64; 3], u8);

/// Match decoded rows to recipe labels by exact value, each recipe point used once.
/// Returns sorted labels, or None when any row is not an unused recipe point
/// (multiset mismatch: a foreign, altered or duplicated occurrence).
pub fn labels_for(rows: &[Row]) -> Option<Vec<&'static str>> {
    let mut unused: Vec<_> = POINTS.iter().collect();
    let mut labels = Vec::with_capacity(rows.len());
    for (xyz, class) in rows {
        let index = unused
            .iter()
            .position(|(_, point, point_class)| point == xyz && point_class == class)?;
        labels.push(unused.remove(index).0);
    }
    labels.sort_unstable();
    Some(labels)
}

/// Explicitly synthetic, non-georeferenced engineering frame (OGC WKT1 LOCAL_CS).
/// copc-rs requires a WKT CRS VLR; this label asserts no real-world location.
pub const WKT: &str = concat!(
    "LOCAL_CS[\"Spatial System synthetic local frame v1 (not georeferenced)\",",
    "LOCAL_DATUM[\"Synthetic fixture datum\",0],",
    "UNIT[\"metre\",1],",
    "AXIS[\"X\",EAST],AXIS[\"Y\",NORTH],AXIS[\"Z\",UP]]"
);

fn external(error: impl std::error::Error + Send + Sync + 'static) -> DataFusionError {
    DataFusionError::External(Box::new(error))
}

fn fixture_error(message: impl Into<String>) -> DataFusionError {
    DataFusionError::Execution(format!("COPC fixture v1: {}", message.into()))
}

fn points() -> Result<Vec<las09::Point>> {
    POINTS
        .iter()
        .map(|(_, [x, y, z], class)| {
            Ok(las09::Point {
                x: *x,
                y: *y,
                z: *z,
                return_number: 1,
                number_of_returns: 1,
                classification: las09::point::Classification::new(*class).map_err(external)?,
                gps_time: Some(0.0),
                ..Default::default()
            })
        })
        .collect()
}

fn header() -> Result<las09::Header> {
    let mut builder = las09::Builder::from((1, 4));
    builder.point_format = las09::point::Format::new(6).map_err(external)?;
    let transform = |offset| las09::Transform {
        scale: SCALE,
        offset,
    };
    builder.transforms = las09::Vector {
        x: transform(OFFSETS[0]),
        y: transform(OFFSETS[1]),
        z: transform(OFFSETS[2]),
    };
    let mut wkt = WKT.as_bytes().to_vec();
    wkt.push(0); // LAS WKT strings are null-terminated.
    builder.vlrs.push(las09::Vlr {
        user_id: "LASF_Projection".into(),
        record_id: 2112,
        description: "OGC WKT1 synthetic frame".into(),
        data: wkt,
    });
    let mut header = builder.into_header().map_err(external)?;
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

/// Write fixture v1 into `directory`, which must not exist yet; return the path of
/// `fixture.copc.laz` and the observed layout text (also written to `layout.txt`).
///
/// Uses copc-rs greedy filling, reads the result back, partitions decoded rows by
/// the writer's hierarchy entries and rejects any row outside its node's closed
/// cube, because node-level pruning relies on that containment. The final name is
/// published by rename only after verification. Existing paths are never reused or
/// overwritten. Parent directories are created when missing.
pub fn write_fixture(directory: &Path) -> Result<(PathBuf, String)> {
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
        let mut writer = CopcWriter::new(&mut sink, header()?, MIN_NODE_POINTS, MAX_NODE_POINTS)
            .map_err(external)?;
        // num_points < 1 selects greedy filling: no random node choice.
        writer.write(points()?, 0).map_err(external)?;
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
    sink.into_inner()
        .map_err(|error| external(error.into_error()))?
        .sync_all()?;

    // Read back before publishing the final name. copc-rs decodes selected nodes in
    // ascending chunk offset, so consecutive point_count runs identify each node.
    nodes.sort_by_key(|node| node.offset);
    let mut reader = CopcReader::from_path(&partial).map_err(external)?;
    let rows: Vec<Row> = reader
        .points(LodSelection::All, BoundsSelection::All)
        .map_err(external)?
        .map(|p| ([p.x, p.y, p.z], u8::from(p.classification)))
        .collect();
    if labels_for(&rows).is_none() || rows.len() != POINTS.len() {
        return Err(fixture_error("read-back rows differ from the recipe"));
    }
    let mut layout = String::new();
    let mut line = |text: String| {
        // Writing into a String cannot fail.
        let _ = writeln!(layout, "{text}");
    };
    line(format!(
        "recipe={RECIPE} writer=copc-rs-0.5.0 fill=greedy points={} scale={SCALE} \
         offsets={OFFSETS:?} min_node={MIN_NODE_POINTS} max_node={MAX_NODE_POINTS}",
        rows.len()
    ));
    line(format!("cube_centre={centre:?} halfsize={halfsize}"));
    let mut remaining = rows.as_slice();
    for node in &nodes {
        let count = usize::try_from(node.points)
            .map_err(|_| fixture_error("negative hierarchy point count"))?;
        if count > remaining.len() {
            return Err(fixture_error("hierarchy point counts exceed decoded rows"));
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
            return Err(fixture_error(format!(
                "node {:?} has a row outside its cube",
                node.key
            )));
        }
        let labels =
            labels_for(node_rows).ok_or_else(|| fixture_error("node rows not in recipe"))?;
        line(format!(
            "node level={level} key=({kx},{ky},{kz}) offset={} bytes={} points={} \
             cube=x{:?} y{:?} z{:?} rows={}",
            node.offset,
            node.bytes,
            node.points,
            cube[0],
            cube[1],
            cube[2],
            labels.join(",")
        ));
    }
    if !remaining.is_empty() {
        return Err(fixture_error("decoded rows exceed hierarchy point counts"));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join("layout.txt"))?;
    file.write_all(layout.as_bytes())?;
    file.sync_all()?;
    let fixture = directory.join("fixture.copc.laz");
    fs::rename(partial, &fixture)?;
    Ok((fixture, layout))
}

/// Test-owned fixture v1 in a fresh, collision-safe temporary directory, removed on
/// drop. Names combine process id and a counter; an existing name is skipped, never
/// reused, so parallel tests cannot collide.
#[cfg(test)]
pub(crate) struct TempFixture {
    pub directory: PathBuf,
    pub path: PathBuf,
}

#[cfg(test)]
impl TempFixture {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let directory = std::env::temp_dir().join(format!(
                "spatial-copc-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match write_fixture(&directory) {
                Ok((path, _)) => return Self { directory, path },
                // Only the new-directory creation can report AlreadyExists.
                Err(DataFusionError::IoError(error))
                    if error.kind() == std::io::ErrorKind::AlreadyExists =>
                {
                    continue;
                }
                Err(error) => panic!("cannot write test COPC fixture: {error}"),
            }
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        fs::read(&self.path).expect("read test fixture")
    }
}

#[cfg(test)]
impl Drop for TempFixture {
    fn drop(&mut self) {
        for name in ["fixture.copc.laz", "layout.txt", "fixture.copc.laz.partial"] {
            let _ = fs::remove_file(self.directory.join(name));
        }
        let _ = fs::remove_dir(&self.directory);
    }
}
