//! Hand-authored synthetic COPC fixture recipe, version 1 (Lesson 006a).
//!
//! Shared by the writer and inspection examples; not an example target itself.
//! Coordinates are native-frame metres in an explicitly synthetic local frame and
//! are exact multiples of the 0.25 scale, so raw integers and decoded f64 values
//! are exact. Input order matters: copc-rs greedy filling puts the first
//! `MAX_NODE_POINTS` points in the root (an internal node).

// Each including example uses a different subset of this shared recipe.
#![allow(dead_code)]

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
/// Returns None when any row is not an unused recipe point (multiset mismatch).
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
