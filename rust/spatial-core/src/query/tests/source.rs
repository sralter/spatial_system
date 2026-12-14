use super::*;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

// Hand-derived decoded values from 004a; these are independent SQL result inputs.
const SOURCE_ROWS: [([f64; 3], u8); 5] = [
    ([1000.0, -2000.0, 100.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1002.0, -1998.0, 102.0], 3),
    ([1002.25, -1999.0, 101.0], 2),
];
const NATIVE_BOX: Bounds3D = Bounds3D {
    min: [1000.0, -2000.0, 100.0],
    max: [1002.0, -1998.0, 102.0],
};

struct Source {
    directory: PathBuf,
    path: PathBuf,
}

impl Source {
    fn new(bytes: &[u8]) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = loop {
            let directory = std::env::temp_dir().join(format!(
                "spatial-file-query-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            match std::fs::create_dir(&directory) {
                Ok(()) => break directory,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create test-owned directory: {error}"),
            }
        };
        let path = directory.join("fixture.las");
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap()
            .write_all(bytes)
            .unwrap();
        Self { directory, path }
    }

    fn table(&self) -> Arc<LocalPointTable> {
        Arc::new(LocalPointTable::open(&self.path).unwrap())
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_dir(&self.directory);
    }
}

fn fixture(rows: &[([f64; 3], u8)]) -> Vec<u8> {
    let mut builder = las::Builder::from((1, 4));
    builder.point_format = las::point::Format::new(6).unwrap();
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
    let mut writer =
        las::Writer::new(Cursor::new(Vec::new()), builder.into_header().unwrap()).unwrap();
    for &(xyz, classification) in rows {
        writer
            .write_point(las::Point {
                x: xyz[0],
                y: xyz[1],
                z: xyz[2],
                classification: las::point::Classification::new(classification).unwrap(),
                gps_time: Some(0.0),
                ..Default::default()
            })
            .unwrap();
    }
    writer.into_inner().unwrap().into_inner()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_answers_match_independent_arithmetic_and_in_memory_batches() {
    let bytes = fixture(&SOURCE_ROWS);
    let source = Source::new(&bytes);
    let table = source.table();
    let xyz: Vec<_> = SOURCE_ROWS.iter().map(|row| row.0).collect();
    // Unfiltered five-row oracle; the new public entry remains class-filtered.
    assert_result(
        &query_points(schema(), vec![batch(&xyz)]).await.unwrap(),
        5,
        Some(101.0),
    );
    let wider = Bounds3D {
        max: [1003.0, -1998.0, 102.0],
        ..NATIVE_BOX
    };
    let disjoint = Bounds3D {
        min: [0.0; 3],
        max: [1.0; 3],
    };
    let duplicate = Bounds3D {
        min: SOURCE_ROWS[1].0,
        max: SOURCE_ROWS[1].0,
    };
    let edge = Bounds3D {
        min: SOURCE_ROWS[4].0,
        max: SOURCE_ROWS[4].0,
    };
    for (bounds, class, count, mean, tolerance) in [
        (NATIVE_BOX, 2, 3, Some(302.0 / 3.0), 1e-12),
        (wider, 2, 4, Some(100.75), 0.0),
        (NATIVE_BOX, 3, 1, Some(102.0), 0.0),
        (disjoint, 2, 0, None, 0.0),
        (NATIVE_BOX, 255, 0, None, 0.0),
        (duplicate, 2, 2, Some(101.0), 0.0),
        (edge, 2, 1, Some(101.0), 0.0),
    ] {
        let file_result = query_filtered_source(Arc::clone(&table), bounds, class)
            .await
            .unwrap();
        assert_result_with_tolerance(&file_result, count, mean, tolerance);
        for batches in [
            vec![filtered_batch(&SOURCE_ROWS)],
            vec![
                filtered_batch(&SOURCE_ROWS[..2]),
                filtered_batch(&SOURCE_ROWS[2..]),
            ],
        ] {
            let memory_result = query_filtered_points(filtered_schema(), batches, bounds, class)
                .await
                .unwrap();
            assert_result_with_tolerance(&memory_result, count, mean, tolerance);
        }
    }
    assert_eq!(table.metadata().scales, [0.25; 3]);
    assert_eq!(table.metadata().offsets, [1000.0, -2000.0, 100.0]);
    assert_eq!(table.metadata().declared_point_count, 5);
    assert!(table.metadata().crs_vlrs.is_empty());
    assert_eq!(std::fs::read(&source.path).unwrap(), bytes);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_queries_preserve_empty_inputs_batches_and_class_bytes() {
    let empty = Source::new(&fixture(&[]));
    assert_result(
        &query_filtered_source(empty.table(), NATIVE_BOX, 2)
            .await
            .unwrap(),
        0,
        None,
    );
    // More than 1024 rows forces the provider to collect multiple reader batches.
    let rows = vec![SOURCE_ROWS[0]; 1025];
    let source = Source::new(&fixture(&rows));
    assert_result(
        &query_filtered_source(source.table(), NATIVE_BOX, 2)
            .await
            .unwrap(),
        1025,
        Some(100.0),
    );
    assert_result(
        &query_filtered_points(
            filtered_schema(),
            vec![filtered_batch(&rows[..512]), filtered_batch(&rows[512..])],
            NATIVE_BOX,
            2,
        )
        .await
        .unwrap(),
        1025,
        Some(100.0),
    );
    for class in [0, 255] {
        let source = Source::new(&fixture(&[(SOURCE_ROWS[0].0, class)]));
        assert_result(
            &query_filtered_source(source.table(), NATIVE_BOX, class)
                .await
                .unwrap(),
            1,
            Some(100.0),
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_source_bounds_are_rejected_before_scan_io() {
    let source = Source::new(&fixture(&SOURCE_ROWS));
    let table = source.table();
    std::fs::remove_file(&source.path).unwrap();
    for axis in 0..3 {
        let mut reversed = NATIVE_BOX;
        reversed.min[axis] = reversed.max[axis] + 1.0;
        assert!(matches!(
            query_filtered_source(Arc::clone(&table), reversed, 2).await,
            Err(DataFusionError::Plan(_))
        ));
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for minimum in [true, false] {
                let mut bounds = NATIVE_BOX;
                if minimum {
                    bounds.min[axis] = value;
                } else {
                    bounds.max[axis] = value;
                }
                assert!(matches!(
                    query_filtered_source(Arc::clone(&table), bounds, 2).await,
                    Err(DataFusionError::Plan(_))
                ));
            }
        }
    }
    // A valid request instead reaches the now-missing source and fails there.
    assert!(query_filtered_source(table, NATIVE_BOX, 2).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_decode_change_and_budget_errors_never_become_empty_answers() {
    let mut truncated = fixture(&SOURCE_ROWS);
    truncated.pop();
    let source = Source::new(&truncated);
    assert!(
        query_filtered_source(source.table(), NATIVE_BOX, 2)
            .await
            .is_err()
    );
    let source = Source::new(&fixture(&SOURCE_ROWS));
    let table = source.table();
    std::fs::OpenOptions::new()
        .append(true)
        .open(&source.path)
        .unwrap()
        .write_all(&[0])
        .unwrap();
    let error = query_filtered_source(table, NATIVE_BOX, 2)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("changed since registration"));
    let source = Source::new(&fixture(&vec![SOURCE_ROWS[0]; 10_001]));
    // Even a class with no matches cannot bypass the full-scan resource ceiling.
    let error = query_filtered_source(source.table(), NATIVE_BOX, 255)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("materialized row ceiling"));
}
