use super::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Source(PathBuf);

impl Source {
    fn new(count: usize) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let (path, file) = loop {
            let path = std::env::temp_dir().join(format!(
                "spatial-file-query-output-{}-{}.las",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => break (path, file),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create task-owned fixture: {error}"),
            }
        };
        let mut builder = las::Builder::from((1, 4));
        builder.point_format = las::point::Format::new(6).unwrap();
        let mut writer = las::Writer::new(file, builder.into_header().unwrap()).unwrap();
        for _ in 0..count {
            // Original synthetic origin, outside the demo's native box; no CRS claim.
            writer
                .write_point(las::Point {
                    classification: las::point::Classification::new(2).unwrap(),
                    gps_time: Some(0.0),
                    ..Default::default()
                })
                .unwrap();
        }
        drop(writer.into_inner().unwrap());
        Self(path)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_source_and_empty_selection_report_zero_null_and_one_result_row() {
    for count in [0, 1] {
        let source = Source::new(count);
        let original = std::fs::read(&source.0).unwrap();
        let mut output = Vec::new();
        query_source(&source.0, &mut output).await.unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "scan=full frame=native_xyz units=unknown crs_records=0 classification=2\npoint_count=0 mean_z=NULL\ncomplete result_rows=1\n"
        );
        assert_eq!(std::fs::read(&source.0).unwrap(), original);
    }
}
