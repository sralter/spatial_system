use super::*;
use std::io::Cursor;

use datafusion::logical_expr::{cast, col, lit};

use crate::reader::{MAX_BATCH_SIZE, point_schema};
use crate::tools::copc_fixture::{self as recipe, Row, TempFixture};

const CUBE: RootCube = RootCube {
    min: [1000.0, 2000.0, 100.0],
    max: [1016.0, 2016.0, 116.0],
};

fn bound(axis: usize, lower: bool, value: f64) -> Option<AxisBound> {
    Some(AxisBound { axis, lower, value })
}

#[test]
fn axis_bound_recognizes_only_finite_axis_ge_le_float64() {
    assert_eq!(
        axis_bound(&col("x").gt_eq(lit(1000.0))),
        bound(0, true, 1000.0)
    );
    assert_eq!(
        axis_bound(&col("y").lt_eq(lit(2005.0))),
        bound(1, false, 2005.0)
    );
    assert_eq!(axis_bound(&col("z").gt_eq(lit(-0.5))), bound(2, true, -0.5));
    let unsupported = [
        col("x").gt(lit(1000.0)),
        col("x").lt(lit(1000.0)),
        col("x").eq(lit(1000.0)),
        col("x").not_eq(lit(1000.0)),
        col("x").gt_eq(lit(f64::NAN)),
        col("x").lt_eq(lit(f64::INFINITY)),
        col("x").gt_eq(lit(f64::NEG_INFINITY)),
        col("x").gt_eq(lit(1000_i64)), // DataFusion coerces SQL; a raw Int is refused.
        col("x").gt_eq(lit(ScalarValue::Float64(None))),
        lit(1005.0).gt_eq(col("x")), // reversed operands arrive normalized from SQL
        col("classification").gt_eq(lit(2.0)),
        col("w").gt_eq(lit(1.0)),
        col("x").gt_eq(lit(1000.0)).or(col("x").lt_eq(lit(1001.0))),
        col("x").gt_eq(lit(1000.0)).and(col("y").lt_eq(lit(2005.0))),
        cast(col("x"), datafusion::arrow::datatypes::DataType::Int32).gt_eq(lit(1008.0)),
        (col("x") + lit(1.0)).gt_eq(lit(1009.0)),
        !col("x").lt(lit(1006.0)),
    ];
    for expr in unsupported {
        assert_eq!(axis_bound(&expr), None, "{expr}");
    }
}

fn sides(bounds: Bounds) -> ([f64; 3], [f64; 3]) {
    (
        [bounds.min.x, bounds.min.y, bounds.min.z],
        [bounds.max.x, bounds.max.y, bounds.max.z],
    )
}

#[test]
fn query_bounds_intersect_ignore_unrecognized_and_clamp_to_root_cube() {
    assert!(query_bounds(&CUBE, &[]).is_none());
    assert!(query_bounds(&CUBE, &[col("classification").eq(lit(2_u8))]).is_none());
    let filters = [
        col("x").gt_eq(lit(1001.0)),
        col("x").gt_eq(lit(1003.0)), // tighter lower bound wins
        col("x").lt_eq(lit(1010.0)),
        col("x").lt_eq(lit(1012.0)),
        col("y").lt_eq(lit(1.0e12)), // clamped to the cube, not passed raw
        col("z").gt_eq(lit(-1.0e12)),
        col("x").gt(lit(1009.0)), // unrecognized: ignored, never narrows
    ];
    let (min, max) = sides(query_bounds(&CUBE, &filters).unwrap());
    assert_eq!(min, [1003.0, 2000.0, 100.0]);
    assert_eq!(max, [1010.0, 2016.0, 116.0]);
    // Out-of-cube and contradictory bounds stay finite and inside the cube.
    let (min, max) = sides(
        query_bounds(
            &CUBE,
            &[col("x").gt_eq(lit(1.0e12)), col("x").lt_eq(lit(1001.0))],
        )
        .unwrap(),
    );
    assert_eq!((min[0], max[0]), (1016.0, 1001.0));
}

#[test]
fn inspect_reads_metadata_and_root_cube_of_fixture_v1() {
    let fixture = TempFixture::new();
    let source = inspect(&fixture.path).unwrap();
    assert_eq!(source.cube, CUBE);
    let metadata = source.coordinates;
    assert_eq!(
        metadata.source_path.as_deref(),
        Some(fixture.path.as_path())
    );
    assert_eq!(metadata.las_version, (1, 4));
    assert_eq!(metadata.point_format, 6);
    assert_eq!(metadata.declared_point_count, 10);
    assert_eq!(metadata.scales, [recipe::SCALE; 3]);
    assert_eq!(metadata.offsets, recipe::OFFSETS);
    assert_eq!(metadata.crs_vlrs.len(), 1);
    assert_eq!(metadata.crs_vlrs[0].record_id, 2112);
    assert!(
        metadata.crs_vlrs[0]
            .data
            .starts_with(recipe::WKT.as_bytes())
    );
}

struct Scanned {
    stats: CopcScanStats,
    rows: Vec<Row>,
    batch_sizes: Vec<usize>,
    arrow_bytes: u64,
}

fn scan_rows<R: Read + Seek>(
    source: R,
    bounds: Option<Bounds>,
    batch_size: usize,
) -> Result<Scanned> {
    let mut rows = Vec::new();
    let mut batch_sizes = Vec::new();
    let mut arrow_bytes = 0;
    let stats = scan(source, bounds, batch_size, &point_schema(), &mut |batch| {
        batch_sizes.push(batch.num_rows());
        arrow_bytes += batch.get_array_memory_size() as u64;
        let column = |index: usize| {
            batch
                .column(index)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap()
                .values()
                .to_vec()
        };
        let (x, y, z) = (column(0), column(1), column(2));
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .unwrap();
        for index in 0..batch.num_rows() {
            rows.push(([x[index], y[index], z[index]], classes.value(index)));
        }
        Ok(())
    })?;
    Ok(Scanned {
        stats,
        rows,
        batch_sizes,
        arrow_bytes,
    })
}

fn file(fixture: &TempFixture) -> BufReader<File> {
    BufReader::new(File::open(&fixture.path).unwrap())
}

fn all_labels() -> Vec<&'static str> {
    let mut labels: Vec<_> = recipe::POINTS.iter().map(|(label, _, _)| *label).collect();
    labels.sort_unstable();
    labels
}

#[test]
fn full_scan_returns_every_level_and_matches_independent_las_decoder() {
    let fixture = TempFixture::new();
    let full = scan_rows(file(&fixture), None, MAX_BATCH_SIZE).unwrap();
    assert_eq!(recipe::labels_for(&full.rows), Some(all_labels()));
    assert_eq!(full.stats.declared_points, 10);
    assert_eq!(full.stats.planned_points, 10);
    assert_eq!(full.stats.candidate_rows, 10);
    assert!(!full.stats.bounded);
    assert!(full.stats.requested_bytes > 0 && full.stats.read_calls > 0);
    // ADR 0004 hooks: decode time and the Arrow memory actually handed to the sink.
    assert!(full.stats.decode_ns > 0);
    assert_eq!(full.stats.arrow_bytes, full.arrow_bytes);
    assert!(full.arrow_bytes > 0);
    assert_eq!(
        full.stats.revalidate_ns, None,
        "only the provider revalidates"
    );

    // Independent baseline: las 0.11 + laz 0.13 read the file as ordinary LAZ.
    let mut reader = las::Reader::from_path(&fixture.path).unwrap();
    let points = reader.read_all().unwrap();
    let independent: Vec<Row> = points
        .x()
        .zip(points.y())
        .zip(points.z())
        .zip(points.classification())
        .map(|(((x, y), z), class)| ([x, y, z], class))
        .collect();
    assert_eq!(recipe::labels_for(&independent), Some(all_labels()));
}

#[test]
fn batches_respect_batch_size_and_keep_duplicates() {
    let fixture = TempFixture::new();
    let scanned = scan_rows(file(&fixture), None, 3).unwrap();
    assert_eq!(scanned.batch_sizes, [3, 3, 3, 1]);
    let duplicate = ([1002.0, 2002.0, 102.0], 2);
    assert_eq!(
        scanned.rows.iter().filter(|row| **row == duplicate).count(),
        2
    );
    assert!(matches!(
        scan_rows(file(&fixture), None, 0),
        Err(DataFusionError::Plan(_))
    ));
}

/// Fixture v1 queries from 006a §7: filters, labels that must be candidates, planned decodes.
fn selective_cases() -> Vec<(&'static str, Vec<Expr>, Vec<&'static str>, u64)> {
    vec![
        (
            "Q1",
            vec![
                col("x").gt_eq(lit(1000.0)),
                col("x").lt_eq(lit(1005.0)),
                col("y").lt_eq(lit(2005.0)),
            ],
            vec![
                "a1_low",
                "a2_low_duplicate",
                "a3_low_class6",
                "r1_min_corner",
            ],
            7,
        ),
        (
            "Q2 touching face x = 1008",
            vec![
                col("x").gt_eq(lit(1006.0)),
                col("x").lt_eq(lit(1008.0)),
                col("y").lt_eq(lit(2004.0)),
                col("z").lt_eq(lit(104.0)),
            ],
            vec!["f1_face_x1008"],
            8,
        ),
        (
            "Q5 root only",
            vec![
                col("x").gt_eq(lit(1005.0)),
                col("x").lt_eq(lit(1007.0)),
                col("y").gt_eq(lit(2010.0)),
            ],
            vec![],
            4,
        ),
    ]
}

#[test]
fn selective_scans_keep_every_match_and_decode_less_than_full_scan() {
    let fixture = TempFixture::new();
    let full = scan_rows(file(&fixture), None, MAX_BATCH_SIZE).unwrap();
    for (name, filters, expected, planned) in selective_cases() {
        let bounds = query_bounds(&CUBE, &filters);
        assert!(bounds.is_some(), "{name}");
        let scanned = scan_rows(file(&fixture), bounds, MAX_BATCH_SIZE).unwrap();
        let candidates = recipe::labels_for(&scanned.rows).unwrap();
        for label in &expected {
            assert!(candidates.contains(label), "{name} lost {label}");
        }
        assert!(scanned.stats.bounded, "{name}");
        assert_eq!(scanned.stats.planned_points, planned, "{name}");
        assert!(
            scanned.stats.requested_bytes < full.stats.requested_bytes,
            "{name}: {} vs {}",
            scanned.stats.requested_bytes,
            full.stats.requested_bytes
        );
    }
}

#[test]
fn out_of_range_and_contradictory_bounds_succeed_without_dropping_matches() {
    let fixture = TempFixture::new();
    // x >= 1e12 matches nothing; clamped, copc-rs keeps only nodes touching x = 1016.
    let far = query_bounds(&CUBE, &[col("x").gt_eq(lit(1.0e12))]);
    let scanned = scan_rows(file(&fixture), far, MAX_BATCH_SIZE).unwrap();
    assert!(scanned.stats.planned_points < 10);
    // Contradictory x bounds: no exact match exists; the scan is still a success.
    let empty = query_bounds(
        &CUBE,
        &[col("x").gt_eq(lit(1010.0)), col("x").lt_eq(lit(1002.0))],
    );
    let scanned = scan_rows(file(&fixture), empty, MAX_BATCH_SIZE).unwrap();
    assert!(scanned.rows.is_empty());
}

/// Byte offset of the COPC hierarchy EVLR's data, found by walking EVLR headers.
fn hierarchy_data_offset(bytes: &[u8]) -> usize {
    let header = las::raw::Header::read_from(Cursor::new(bytes)).unwrap();
    let evlr = header.evlr.unwrap();
    let mut offset = usize::try_from(evlr.start_of_first_evlr).unwrap();
    for _ in 0..evlr.number_of_evlrs {
        let user_id = &bytes[offset + 2..offset + 18];
        let record_id = u16::from_le_bytes(bytes[offset + 18..offset + 20].try_into().unwrap());
        let length = u64::from_le_bytes(bytes[offset + 20..offset + 28].try_into().unwrap());
        if user_id.starts_with(b"copc\0") && record_id == 1000 {
            return offset + 60;
        }
        offset += 60 + usize::try_from(length).unwrap();
    }
    panic!("hierarchy EVLR not found");
}

fn inspect_bytes(bytes: Vec<u8>) -> Result<CopcSource> {
    inspect_read(move || Ok(Cursor::new(bytes.clone())), None)
}

#[test]
fn multi_page_and_inconsistent_hierarchies_are_rejected_before_copc_rs() {
    let fixture = TempFixture::new();
    let bytes = fixture.bytes();
    let data = hierarchy_data_offset(&bytes);
    assert!(inspect_bytes(bytes.clone()).is_ok());

    // A page pointer (-1) in the root page: copc-rs would follow it with a suspect seek.
    let mut paged = bytes.clone();
    paged[data + 28..data + 32].copy_from_slice(&(-1_i32).to_le_bytes());
    assert!(matches!(
        inspect_bytes(paged),
        Err(DataFusionError::NotImplemented(message)) if message.contains("multi-page")
    ));

    // Hierarchy counts that disagree with the header would silently drop points.
    let mut short = bytes.clone();
    let count = i32::from_le_bytes(short[data + 28..data + 32].try_into().unwrap());
    short[data + 28..data + 32].copy_from_slice(&(count - 1).to_le_bytes());
    assert!(matches!(
        inspect_bytes(short),
        Err(DataFusionError::Execution(message)) if message.contains("declares")
    ));

    let mut invalid = bytes;
    invalid[data + 28..data + 32].copy_from_slice(&(-2_i32).to_le_bytes());
    assert!(matches!(
        inspect_bytes(invalid),
        Err(DataFusionError::Execution(message)) if message.contains("invalid point count")
    ));
}

#[test]
fn truncated_oversized_and_non_copc_sources_are_errors() {
    let fixture = TempFixture::new();
    let bytes = fixture.bytes();
    let truncated = bytes[..bytes.len() / 2].to_vec();
    assert!(inspect_bytes(truncated.clone()).is_err());
    assert!(scan_rows(Cursor::new(truncated), None, MAX_BATCH_SIZE).is_err());

    let mut oversized = bytes.clone();
    oversized.resize(usize::try_from(MAX_SOURCE_BYTES).unwrap() + 1, 0);
    assert!(matches!(
        inspect_bytes(oversized),
        Err(DataFusionError::NotImplemented(message)) if message.contains("1 MiB")
    ));

    // An uncompressed format-6 header (bit 7 clear) is plain LAS, not COPC.
    let mut plain = bytes;
    plain[104] = 6;
    assert!(matches!(
        inspect_bytes(plain),
        Err(DataFusionError::NotImplemented(message)) if message.contains("compressed point format 6")
    ));
    assert!(inspect(fixture.directory.as_path()).is_err());
}

/// Fails every read that starts inside the point-chunk region, after copc-rs has
/// loaded the header and hierarchy.
struct FailInChunks {
    inner: Cursor<Vec<u8>>,
    chunks: std::ops::Range<u64>,
}

impl Read for FailInChunks {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.chunks.contains(&self.inner.position()) {
            return Err(io::Error::other("injected chunk read failure"));
        }
        self.inner.read(buffer)
    }
}

impl Seek for FailInChunks {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.inner.seek(position)
    }
}

#[test]
fn read_failure_inside_copc_rs_iteration_is_an_error_not_a_partial_success() {
    let fixture = TempFixture::new();
    let bytes = fixture.bytes();
    let header = las::raw::Header::read_from(Cursor::new(&bytes)).unwrap();
    let chunks = u64::from(header.offset_to_point_data)..header.evlr.unwrap().start_of_first_evlr;
    let failing = FailInChunks {
        inner: Cursor::new(bytes),
        chunks,
    };
    let mut emitted = 0;
    let result = scan(failing, None, 1, &point_schema(), &mut |_| {
        emitted += 1;
        Ok(())
    });
    assert!(matches!(
        result,
        Err(DataFusionError::Execution(message)) if message.contains("panicked")
    ));
    assert_eq!(emitted, 0);
}

#[test]
fn sink_errors_stop_the_scan() {
    let fixture = TempFixture::new();
    let mut seen = 0;
    let result = scan(file(&fixture), None, 2, &point_schema(), &mut |_| {
        seen += 1;
        if seen == 2 {
            return Err(DataFusionError::ResourcesExhausted("ceiling".into()));
        }
        Ok(())
    });
    assert!(matches!(
        result,
        Err(DataFusionError::ResourcesExhausted(_))
    ));
    assert_eq!(seen, 2);
}

#[test]
fn copc_reader_over_the_production_source_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<CopcReader<Counting<BufReader<File>>>>();
    assert_send::<CopcScanStats>();
}

#[test]
fn off_grid_bounds_widen_to_raw_grid_and_leave_false_positives_for_the_residual() {
    // x in [1002.1, 1007.9]: raw bounds round to 1002 and 1008 (scale 0.25). Points
    // lie on the raw grid, so rounding can only add candidates, never lose one.
    let fixture = TempFixture::new();
    let filters = [
        col("x").gt_eq(lit(1002.1)),
        col("x").lt_eq(lit(1007.9)),
        col("y").lt_eq(lit(2005.0)),
    ];
    let scanned = scan_rows(
        file(&fixture),
        query_bounds(&CUBE, &filters),
        MAX_BATCH_SIZE,
    )
    .unwrap();
    // a1/a2 (x = 1002) are candidates the exact predicate rejects; f1's node is skipped.
    assert_eq!(
        recipe::labels_for(&scanned.rows).unwrap(),
        ["a1_low", "a2_low_duplicate", "a3_low_class6"]
    );
    assert_eq!(scanned.stats.planned_points, 7);
}
