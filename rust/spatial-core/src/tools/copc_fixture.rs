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

/// One hand-derived fixture v1 query: SQL WHERE clause, exact result labels, and
/// the points copc-rs should plan to decode in Selective mode (FullScan plans 10).
///
/// Plans follow from the node table (006a §7): the root (4 points) is always
/// selected; level-1 nodes (0,0,0), (1,0,0) and (1,1,1) add 3, 1 and 2 when the
/// query box intersects or touches their closed cube. Distinct node sizes make
/// every sum identify the kept nodes. A plan of 10 with no recognized bound means
/// no pruning.
#[derive(Debug, Clone, Copy)]
pub struct ExpectedQuery {
    pub name: &'static str,
    pub clause: &'static str,
    pub rows: &'static [&'static str],
    pub selective_plan: u64,
}

const fn query(
    name: &'static str,
    clause: &'static str,
    rows: &'static [&'static str],
    selective_plan: u64,
) -> ExpectedQuery {
    ExpectedQuery {
        name,
        clause,
        rows,
        selective_plan,
    }
}

/// Authoritative fixture v1 query expectations (006a §7, extended in 006c).
/// Face cases touch exactly one face of node (1,1,1) (x/y/z 1008–1016 / 2008–2016 /
/// 108–116) and no other level-1 node, so a closed test plans 6 and an open one 4.
pub const QUERIES: [ExpectedQuery; 19] = [
    query(
        "Q1 ordinary box",
        "x >= 1000 AND x <= 1005 AND y <= 2005",
        &[
            "a1_low",
            "a2_low_duplicate",
            "a3_low_class6",
            "r1_min_corner",
        ],
        7,
    ),
    query(
        "Q2 match on shared face x=1008",
        "x BETWEEN 1006 AND 1008 AND y <= 2004 AND z <= 104",
        &["f1_face_x1008"],
        8,
    ),
    query(
        "Q3 class only",
        "classification = 6",
        &["a3_low_class6", "r4_high_class6"],
        10,
    ),
    query(
        "Q4 OR",
        "x <= 1001 OR x >= 1015",
        &["r1_min_corner", "r2_max_corner"],
        10,
    ),
    query(
        "Q5 root only",
        "x >= 1005 AND x <= 1007 AND y >= 2010",
        &[],
        4,
    ),
    query(
        "reversed operand and class residual",
        "1005 >= x AND x >= 1000 AND y <= 2005 AND classification = 2",
        &["a1_low", "a2_low_duplicate", "r1_min_corner"],
        7,
    ),
    query(
        "strict comparisons unsupported",
        "x > 1000 AND x < 1005",
        &["a1_low", "a2_low_duplicate", "a3_low_class6"],
        10,
    ),
    query(
        "out-of-range literal clamped to x=1016",
        "x >= 1.0e12",
        &[],
        7,
    ),
    query(
        "touch (1,1,1) -x face",
        "x >= 1004 AND x <= 1008 AND y >= 2010 AND y <= 2012 AND z >= 110 AND z <= 112",
        &[],
        6,
    ),
    query(
        "touch (1,1,1) +x face",
        "x >= 1016 AND y >= 2010 AND y <= 2012 AND z >= 110 AND z <= 112",
        &[],
        6,
    ),
    query(
        "touch (1,1,1) -y face",
        "x >= 1010 AND x <= 1012 AND y >= 2004 AND y <= 2008 AND z >= 110 AND z <= 112",
        &[],
        6,
    ),
    query(
        "touch (1,1,1) +y face",
        "x >= 1010 AND x <= 1012 AND y >= 2016 AND z >= 110 AND z <= 112",
        &[],
        6,
    ),
    query(
        "touch (1,1,1) -z face",
        "x >= 1010 AND x <= 1012 AND y >= 2010 AND y <= 2012 AND z >= 104 AND z <= 108",
        &[],
        6,
    ),
    query(
        "touch (1,1,1) +z face",
        "x >= 1010 AND x <= 1012 AND y >= 2010 AND y <= 2012 AND z >= 116",
        &[],
        6,
    ),
    query(
        "control: 0.25 short of -z face",
        "x >= 1010 AND x <= 1012 AND y >= 2010 AND y <= 2012 AND z >= 104 AND z <= 107.75",
        &[],
        4,
    ),
    query(
        "point box at b2",
        "x >= 1010 AND x <= 1010 AND y >= 2010 AND y <= 2010 AND z >= 110 AND z <= 110",
        &["b2_high"],
        6,
    ),
    query(
        "point box at centre (touches all nodes)",
        "x >= 1008 AND x <= 1008 AND y >= 2008 AND y <= 2008 AND z >= 108 AND z <= 108",
        &["r3_centre"],
        10,
    ),
    query(
        "off-grid bounds (raw rounding widens)",
        "x >= 1002.1 AND x <= 1007.9 AND y <= 2005",
        &["a3_low_class6"],
        7,
    ),
    query(
        "whole-source box (no benefit)",
        "x >= 1000 AND x <= 1016 AND y >= 2000 AND y <= 2016 AND z >= 100 AND z <= 116",
        &[
            "a1_low",
            "a2_low_duplicate",
            "a3_low_class6",
            "b1_high",
            "b2_high",
            "f1_face_x1008",
            "r1_min_corner",
            "r2_max_corner",
            "r3_centre",
            "r4_high_class6",
        ],
        10,
    ),
];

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

fn fixture_error(recipe: &str, message: impl Into<String>) -> DataFusionError {
    DataFusionError::Execution(format!("COPC fixture {recipe}: {}", message.into()))
}

/// Writer inputs shared by the fixture recipes in this module family: identity,
/// coordinate transform, copc-rs node sizes and rows in writer input order.
pub(crate) struct Recipe<'a> {
    pub name: &'a str,
    /// How the rows were made, recorded in `layout.txt`.
    pub source: &'a str,
    pub offsets: [f64; 3],
    pub min_node_points: i32,
    pub max_node_points: i32,
    pub rows: &'a [Row],
}

fn las_points(recipe: &Recipe<'_>) -> Result<Vec<las09::Point>> {
    recipe
        .rows
        .iter()
        .map(|([x, y, z], class)| {
            Ok(las09::Point {
                x: *x,
                y: *y,
                z: *z,
                return_number: 1,
                number_of_returns: 1,
                // las 0.9 rejects 12 (OverlapClassification); recipes must avoid it.
                classification: las09::point::Classification::new(*class).map_err(external)?,
                gps_time: Some(0.0),
                ..Default::default()
            })
        })
        .collect()
}

fn header(recipe: &Recipe<'_>, points: &[las09::Point]) -> Result<las09::Header> {
    let mut builder = las09::Builder::from((1, 4));
    builder.point_format = las09::point::Format::new(6).map_err(external)?;
    let transform = |offset| las09::Transform {
        scale: SCALE,
        offset,
    };
    builder.transforms = las09::Vector {
        x: transform(recipe.offsets[0]),
        y: transform(recipe.offsets[1]),
        z: transform(recipe.offsets[2]),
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
    for point in points {
        header.add_point(point);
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
    let rows: Vec<Row> = POINTS
        .iter()
        .map(|(_, xyz, class)| (*xyz, *class))
        .collect();
    let recipe = Recipe {
        name: RECIPE,
        source: "hand-authored",
        offsets: OFFSETS,
        min_node_points: MIN_NODE_POINTS,
        max_node_points: MAX_NODE_POINTS,
        rows: &rows,
    };
    write_recipe(
        directory,
        &recipe,
        &|_, decoded| {
            if labels_for(decoded).is_none() || decoded.len() != POINTS.len() {
                return Err(fixture_error(
                    RECIPE,
                    "read-back rows differ from the recipe",
                ));
            }
            Ok(())
        },
        &|node_rows| {
            labels_for(node_rows)
                .map(|labels| labels.join(","))
                .ok_or_else(|| fixture_error(RECIPE, "node rows not in recipe"))
        },
    )
}

/// Shared write, read-back and publish steps for a [`Recipe`].
///
/// `verify` sees the unpublished `.partial` path and every row copc-rs decodes, in
/// chunk-offset order; `describe` labels one node's rows in `layout.txt`. Either
/// failing leaves only the `.partial` file and no `layout.txt` or final name.
pub(crate) fn write_recipe(
    directory: &Path,
    recipe: &Recipe<'_>,
    verify: &dyn Fn(&Path, &[Row]) -> Result<()>,
    describe: &dyn Fn(&[Row]) -> Result<String>,
) -> Result<(PathBuf, String)> {
    let name = recipe.name;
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
    let points = las_points(recipe)?;
    let (centre, halfsize, mut nodes) = {
        let mut writer = CopcWriter::new(
            &mut sink,
            header(recipe, &points)?,
            recipe.min_node_points,
            recipe.max_node_points,
        )
        .map_err(external)?;
        // num_points < 1 selects greedy filling: no random node choice.
        writer.write(points, 0).map_err(external)?;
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
    verify(&partial, &rows)?;
    let mut layout = String::new();
    let mut line = |text: String| {
        // Writing into a String cannot fail.
        let _ = writeln!(layout, "{text}");
    };
    line(format!(
        "recipe={name} source={} writer=copc-rs-0.5.0 fill=greedy points={} \
         scale={SCALE} offsets={:?} min_node={} max_node={}",
        recipe.source,
        rows.len(),
        recipe.offsets,
        recipe.min_node_points,
        recipe.max_node_points
    ));
    line(format!("cube_centre={centre:?} halfsize={halfsize}"));
    let mut remaining = rows.as_slice();
    for node in &nodes {
        let count = usize::try_from(node.points)
            .map_err(|_| fixture_error(name, "negative hierarchy point count"))?;
        if count > remaining.len() {
            return Err(fixture_error(
                name,
                "hierarchy point counts exceed decoded rows",
            ));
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
            return Err(fixture_error(
                name,
                format!("node {:?} has a row outside its cube", node.key),
            ));
        }
        line(format!(
            "node level={level} key=({kx},{ky},{kz}) offset={} bytes={} points={} \
             cube=x{:?} y{:?} z{:?} rows={}",
            node.offset,
            node.bytes,
            node.points,
            cube[0],
            cube[1],
            cube[2],
            describe(node_rows)?
        ));
    }
    if !remaining.is_empty() {
        return Err(fixture_error(
            name,
            "decoded rows exceed hierarchy point counts",
        ));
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
