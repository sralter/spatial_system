use super::*;
use std::io::Cursor;
use std::path::PathBuf;

struct Source(PathBuf);

impl Source {
    fn new(bytes: &[u8]) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "spatial-reader-example-{}-{nonce}.las",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(bytes).unwrap();
        Self(path)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn fixture(count: usize) -> Vec<u8> {
    let mut builder = las::Builder::from((1, 4));
    builder.point_format = las::point::Format::new(6).unwrap();
    let mut writer =
        las::Writer::new(Cursor::new(Vec::new()), builder.into_header().unwrap()).unwrap();
    for _ in 0..count {
        writer
            .write_point(las::Point {
                gps_time: Some(0.0),
                ..Default::default()
            })
            .unwrap();
    }
    writer.into_inner().unwrap().into_inner()
}

#[test]
fn successful_nonempty_and_zero_sources_report_completion() {
    for count in [0, 5] {
        let bytes = fixture(count);
        let source = Source::new(&bytes);
        let mut output = Vec::new();
        read_source(&source.0, &mut output).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("frame=native_xyz units=unknown"));
        assert!(output.ends_with(&format!("complete rows={count}\n")));
        let batches: Vec<_> = output
            .lines()
            .filter(|line| line.starts_with("batch_rows="))
            .collect();
        assert_eq!(
            batches,
            if count == 0 {
                vec![]
            } else {
                vec!["batch_rows=2", "batch_rows=2", "batch_rows=1"]
            }
        );
        assert_eq!(std::fs::read(&source.0).unwrap(), bytes);
    }
}

#[test]
fn incomplete_source_reports_error_without_a_completion_summary() {
    let mut bytes = fixture(5);
    bytes.pop();
    let source = Source::new(&bytes);
    let mut output = Vec::new();
    let error = read_source(&source.0, &mut output).unwrap_err();
    assert!(
        error
            .downcast_ref::<datafusion::error::DataFusionError>()
            .is_some()
    );
    let output = String::from_utf8(output).unwrap();
    assert_eq!(
        output
            .lines()
            .filter(|line| line.starts_with("batch_rows="))
            .count(),
        2
    );
    assert!(!output.lines().any(|line| line.starts_with("complete ")));
    assert_eq!(std::fs::read(&source.0).unwrap(), bytes);
}
