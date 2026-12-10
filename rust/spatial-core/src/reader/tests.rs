use super::*;
use std::io::Cursor;

// Independently decoded from the raw-integer table in Lesson 004a.
const ROWS: [([f64; 3], u8); 5] = [
    ([1000.0, -2000.0, 100.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1001.0, -1999.0, 101.0], 2),
    ([1002.0, -1998.0, 102.0], 3),
    ([1002.25, -1999.0, 101.0], 2),
];

fn fixture(rows: &[([f64; 3], u8)]) -> Vec<u8> {
    fixture_with_vlrs(rows, Vec::new())
}

fn fixture_with_vlrs(rows: &[([f64; 3], u8)], vlrs: Vec<las::Vlr>) -> Vec<u8> {
    let mut builder = las::Builder::from((1, 4));
    builder.point_format = las::point::Format::new(6).unwrap();
    builder.vlrs = vlrs;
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
    for &(xyz, class) in rows {
        writer
            .write_point(las::Point {
                x: xyz[0],
                y: xyz[1],
                z: xyz[2],
                classification: las::point::Classification::new(class).unwrap(),
                gps_time: Some(0.0),
                ..Default::default()
            })
            .unwrap();
    }
    writer.into_inner().unwrap().into_inner()
}

fn from_bytes(bytes: Vec<u8>) -> Result<LocalPointReader> {
    LocalPointReader::from_read(Cursor::new(bytes), None)
}

fn rewrite_header(bytes: Vec<u8>, change: impl FnOnce(&mut las::raw::Header)) -> Vec<u8> {
    let mut cursor = Cursor::new(bytes);
    let mut raw = las::raw::Header::read_from(&mut cursor).unwrap();
    change(&mut raw);
    cursor.rewind().unwrap();
    raw.write_to(&mut cursor).unwrap();
    cursor.into_inner()
}

fn rows(batch: &RecordBatch) -> Vec<([f64; 3], u8)> {
    let coordinates: Vec<_> = (0..3)
        .map(|axis| {
            batch
                .column(axis)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap()
        })
        .collect();
    let classes = batch
        .column(3)
        .as_any()
        .downcast_ref::<UInt8Array>()
        .unwrap();
    for column in batch.columns() {
        assert_eq!(column.null_count(), 0);
    }
    (0..batch.num_rows())
        .map(|row| {
            (
                [
                    coordinates[0].value(row),
                    coordinates[1].value(row),
                    coordinates[2].value(row),
                ],
                classes.value(row),
            )
        })
        .collect()
}

#[test]
fn exact_rows_schema_metadata_and_batch_boundaries() {
    let expected_schema = Schema::new(vec![
        Field::new("x", DataType::Float64, false),
        Field::new("y", DataType::Float64, false),
        Field::new("z", DataType::Float64, false),
        Field::new("classification", DataType::UInt8, false),
    ]);
    for size in [1, 2, 10, MAX_BATCH_SIZE] {
        let mut reader = from_bytes(fixture(&ROWS)).unwrap();
        assert_eq!(reader.schema().as_ref(), &expected_schema);
        let metadata = reader.metadata();
        assert_eq!(metadata.las_version, (1, 4));
        assert_eq!(metadata.point_format, 6);
        assert_eq!(metadata.declared_point_count, 5);
        assert_eq!(metadata.scales, [0.25; 3]);
        assert_eq!(metadata.offsets, [1000.0, -2000.0, 100.0]);
        assert!(metadata.source_path.is_none());
        assert!(metadata.crs_vlrs.is_empty());
        let mut lengths = Vec::new();
        let mut actual = Vec::new();
        while let Some(batch) = reader.next_batch(size).unwrap() {
            assert_eq!(batch.schema(), reader.schema());
            assert!((1..=size).contains(&batch.num_rows()));
            lengths.push(batch.num_rows());
            actual.extend(rows(&batch));
        }
        assert_eq!(actual, ROWS);
        if size == 2 {
            assert_eq!(lengths, [2, 2, 1]);
        }
        assert!(reader.next_batch(size).unwrap().is_none());
    }
}

#[test]
fn earlier_batch_and_cloned_metadata_survive_reader_progress_and_drop() {
    let (first, metadata) = {
        let mut reader = from_bytes(fixture(&ROWS)).unwrap();
        let first = reader.next_batch(2).unwrap().unwrap();
        let metadata = reader.metadata().clone();
        assert_eq!(rows(&reader.next_batch(10).unwrap().unwrap()), ROWS[2..]);
        assert!(reader.next_batch(1).unwrap().is_none());
        (first, metadata)
    };
    assert_eq!(rows(&first), ROWS[..2]);
    assert_eq!(metadata.scales, [0.25; 3]);
}

#[test]
fn invalid_requests_do_not_advance_and_remain_invalid_at_eof() {
    let mut reader = from_bytes(fixture(&ROWS)).unwrap();
    for size in [0, MAX_BATCH_SIZE + 1, usize::MAX] {
        assert!(matches!(
            reader.next_batch(size),
            Err(DataFusionError::Plan(_))
        ));
    }
    assert_eq!(rows(&reader.next_batch(1).unwrap().unwrap()), ROWS[..1]);
    assert!(matches!(
        reader.next_batch(0),
        Err(DataFusionError::Plan(_))
    ));
    assert_eq!(rows(&reader.next_batch(10).unwrap().unwrap()), ROWS[1..]);
    for size in [0, MAX_BATCH_SIZE + 1] {
        assert!(matches!(
            reader.next_batch(size),
            Err(DataFusionError::Plan(_))
        ));
    }
    assert!(reader.next_batch(1).unwrap().is_none());
}

#[test]
fn valid_empty_retains_schema_but_empty_bytes_are_an_error() {
    let mut reader = from_bytes(fixture(&[])).unwrap();
    assert_eq!(
        reader.schema(),
        from_bytes(fixture(&ROWS)).unwrap().schema()
    );
    assert_eq!(reader.metadata().declared_point_count, 0);
    assert!(reader.next_batch(2).unwrap().is_none());
    assert!(matches!(
        reader.next_batch(0),
        Err(DataFusionError::Plan(_))
    ));
    assert!(reader.next_batch(2).unwrap().is_none());
    assert!(matches!(
        from_bytes(Vec::new()),
        Err(DataFusionError::External(_))
    ));
    assert!(matches!(
        from_bytes(vec![0; 375]),
        Err(DataFusionError::External(_))
    ));
}

#[test]
fn classification_preserves_all_bytes_including_overlap_code() {
    let mut cursor = Cursor::new(fixture(&[(ROWS[0].0, 2); 256]));
    let raw_header = las::raw::Header::read_from(&mut cursor).unwrap();
    cursor.set_position(u64::from(raw_header.offset_to_point_data));
    let format = las::point::Format::new(6).unwrap();
    for class in 0..=255u8 {
        let start = cursor.position();
        let mut point = las::raw::Point::read_from(&mut cursor, &format).unwrap();
        // Use library raw APIs so the Classification enum cannot normalize 12.
        point.flags = las::raw::point::Flags::ThreeByte(0, 0, class);
        cursor.set_position(start);
        point.write_to(&mut cursor, &format).unwrap();
    }
    let mut reader = from_bytes(cursor.into_inner()).unwrap();
    let actual = rows(&reader.next_batch(1024).unwrap().unwrap());
    assert_eq!(
        actual.iter().map(|row| row.1).collect::<Vec<_>>(),
        (0..=255u8).collect::<Vec<_>>()
    );
    assert!(actual.iter().all(|row| row.0 == ROWS[0].0));
}

#[test]
fn truncated_block_is_not_a_successful_prefix_and_failure_is_terminal() {
    for first_size in [0, 2] {
        let mut bytes = fixture(&ROWS);
        bytes.pop();
        let mut reader = from_bytes(bytes).unwrap();
        if first_size != 0 {
            assert_eq!(
                rows(&reader.next_batch(first_size).unwrap().unwrap()),
                ROWS[..first_size]
            );
        }
        let error = reader.next_batch(10).unwrap_err();
        match error {
            DataFusionError::External(cause) => {
                assert!(
                    matches!(cause.downcast_ref::<las::Error>(), Some(las::Error::Io(error)) if error.kind() == std::io::ErrorKind::UnexpectedEof)
                );
            }
            other => panic!("expected decoder I/O failure, got {other}"),
        }
        for size in [0, MAX_BATCH_SIZE + 1] {
            assert!(matches!(
                reader.next_batch(size),
                Err(DataFusionError::Plan(_))
            ));
        }
        assert!(matches!(
            reader.next_batch(1),
            Err(DataFusionError::Execution(_))
        ));
        assert!(matches!(
            reader.next_batch(10),
            Err(DataFusionError::Execution(_))
        ));
    }
}

#[test]
fn invalid_transforms_are_rejected_before_decoding() {
    for value in [0.0, -0.25, f64::NAN, f64::INFINITY] {
        let bytes = rewrite_header(fixture(&ROWS), |raw| raw.x_scale_factor = value);
        assert!(matches!(
            from_bytes(bytes),
            Err(DataFusionError::Execution(_))
        ));
    }
    for value in [f64::NAN, f64::NEG_INFINITY] {
        let bytes = rewrite_header(fixture(&ROWS), |raw| raw.z_offset = value);
        assert!(matches!(
            from_bytes(bytes),
            Err(DataFusionError::Execution(_))
        ));
    }
}

#[test]
fn finite_transform_can_overflow_a_row_and_poison_the_reader() {
    let bytes = rewrite_header(fixture(&ROWS), |raw| raw.x_scale_factor = f64::MAX);
    let mut reader = from_bytes(bytes).unwrap();
    assert!(
        matches!(reader.next_batch(2), Err(DataFusionError::Execution(message)) if message.contains("finite"))
    );
    assert!(
        matches!(reader.next_batch(1), Err(DataFusionError::Execution(message)) if message.contains("previously failed"))
    );
}

#[test]
fn preflight_rejects_unsupported_format_size_and_overflow() {
    let bytes = rewrite_header(fixture(&ROWS), |raw| raw.point_data_record_format = 0);
    assert!(matches!(
        from_bytes(bytes),
        Err(DataFusionError::NotImplemented(_))
    ));
    assert!(matches!(
        from_bytes(vec![0; MAX_SOURCE_BYTES as usize + 1]),
        Err(DataFusionError::NotImplemented(_))
    ));
    let bytes = rewrite_header(fixture(&ROWS), |raw| {
        raw.number_of_point_records = 0;
        raw.large_file.as_mut().unwrap().number_of_point_records = u64::MAX;
    });
    assert!(
        matches!(from_bytes(bytes), Err(DataFusionError::NotImplemented(message)) if message.contains("overflows"))
    );
}

#[test]
fn crs_records_are_owned_opaque_and_do_not_change_coordinates() {
    let records = vec![
        las::Vlr {
            user_id: "LASF_Projection".into(),
            record_id: 2112,
            description: "Synthetic opaque WKT".into(),
            data: b"LOCAL_CS[\"synthetic\"]\0".to_vec(),
        },
        las::Vlr {
            user_id: "LASF_Projection".into(),
            record_id: 34735,
            description: "Synthetic opaque GeoTIFF".into(),
            data: vec![0, 255, 1, 0],
        },
    ];
    let mut input_records = records.clone();
    input_records.push(las::Vlr {
        user_id: "synthetic".into(),
        record_id: 1,
        description: String::new(),
        data: vec![42],
    });
    let metadata = {
        let mut reader = from_bytes(fixture_with_vlrs(&ROWS, input_records)).unwrap();
        assert_eq!(reader.metadata().crs_vlrs, records);
        assert_eq!(reader.metadata().scales, [0.25; 3]);
        assert_eq!(reader.metadata().offsets, [1000.0, -2000.0, 100.0]);
        assert_eq!(rows(&reader.next_batch(10).unwrap().unwrap()), ROWS);
        reader.metadata().clone()
    };
    assert_eq!(metadata.crs_vlrs, records);
}

#[test]
fn unsupported_versions_features_and_offsets_fail_at_open() {
    let changes: [fn(&mut las::raw::Header); 8] = [
        |raw| raw.version = las::Version::new(1, 3),
        |raw| raw.point_data_record_format = 0x86,
        |raw| raw.point_data_record_length = 31,
        |raw| raw.header_size = 374,
        |raw| raw.offset_to_point_data = 374,
        |raw| raw.offset_to_point_data = u32::MAX,
        |raw| {
            raw.evlr = Some(las::raw::header::Evlr {
                start_of_first_evlr: 525,
                number_of_evlrs: 1,
            })
        },
        |raw| raw.point_data_record_format = 7,
    ];
    for (case, change) in changes.into_iter().enumerate() {
        assert!(
            matches!(
                from_bytes(rewrite_header(fixture(&ROWS), change)),
                Err(DataFusionError::NotImplemented(_))
            ),
            "case {case}"
        );
    }
    let bytes = fixture_with_vlrs(
        &ROWS,
        vec![las::Vlr {
            user_id: "copc".into(),
            record_id: 1,
            description: String::new(),
            data: vec![0],
        }],
    );
    assert!(matches!(
        from_bytes(bytes),
        Err(DataFusionError::NotImplemented(_))
    ));
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("spatial-reader-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn local_open_preserves_identity_and_never_changes_source() {
    let directory = TestDirectory::new();
    let path = directory.0.join("fixture.las");
    let bytes = fixture(&ROWS);
    std::fs::write(&path, &bytes).unwrap();
    let mut reader = LocalPointReader::open(&path).unwrap();
    assert_eq!(
        reader.metadata().source_path.as_deref(),
        Some(path.as_path())
    );
    let mut actual = Vec::new();
    while let Some(batch) = reader.next_batch(2).unwrap() {
        actual.extend(rows(&batch));
    }
    assert_eq!(actual, ROWS);
    drop(reader);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn local_missing_directory_oversized_and_malformed_sources_stay_errors() {
    let directory = TestDirectory::new();
    assert!(
        matches!(LocalPointReader::open(directory.0.join("missing.las")),
        Err(DataFusionError::External(cause))
            if matches!(cause.downcast_ref::<std::io::Error>(), Some(error) if error.kind() == std::io::ErrorKind::NotFound))
    );
    assert!(matches!(
        LocalPointReader::open(&directory.0),
        Err(DataFusionError::NotImplemented(_))
    ));
    let path = directory.0.join("case.las");
    std::fs::write(&path, vec![0; MAX_SOURCE_BYTES as usize + 1]).unwrap();
    assert!(matches!(
        LocalPointReader::open(&path),
        Err(DataFusionError::NotImplemented(_))
    ));
    let path = directory.0.join("malformed.las");
    std::fs::write(&path, b"malformed synthetic source").unwrap();
    assert!(matches!(
        LocalPointReader::open(&path),
        Err(DataFusionError::External(_))
    ));
}
