use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use byte_source::{from_reader, open_path, open_serial, SourceError};
use nmea_lift::{lift_sentence, Arg, Lifted};
use nmea_lines::NmeaLines;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../play/fixtures/split-dpt.nmea")
}

#[test]
fn missing_path_fails_and_yields_no_chunks() {
    let path = PathBuf::from("/no/such/byte-source/battle-missing.bin");
    match open_path(&path, 5) {
        Err(SourceError::MissingPath { path: got }) => assert_eq!(got, path),
        other => panic!("expected MissingPath, got {other:?}"),
    }
}

#[test]
fn split_fixture_small_chunks_frame_then_lift() {
    let path = fixture_path();
    let mut source = open_path(&path, 5).expect("open split fixture");
    let mut framer = NmeaLines::new();
    let mut framed = Vec::new();
    let mut chunk_count = 0usize;
    let mut saw_short_or_split = false;

    while let Some(chunk) = source.next_chunk().expect("read chunk") {
        chunk_count += 1;
        if chunk.len() < 5 || chunk_count > 1 {
            saw_short_or_split = true;
        }
        let pushed = framer.push(&chunk);
        assert!(pushed.error.is_none(), "frame error: {:?}", pushed.error);
        framed.extend(pushed.lines);
    }

    assert!(chunk_count >= 2, "expected small chunks, got {chunk_count}");
    assert!(saw_short_or_split);
    assert_eq!(framed, vec!["$SDDPT,1.50,0.0*63"]);

    match lift_sentence("nmea1", &framed[0]) {
        Lifted::Facts(facts) => {
            let depth = facts.iter().find(|fact| fact.pred == "depth_mm").unwrap();
            assert_eq!(depth.args[1], Arg::Int(1500));
        }
        other => panic!("expected facts, got {other:?}"),
    }
}

#[test]
fn already_open_stream_matches_file_bytes() {
    let bytes = fs::read(fixture_path()).unwrap();
    let mut source = from_reader(Cursor::new(bytes.clone()), 7).unwrap();
    let mut collected = Vec::new();
    while let Some(chunk) = source.next_chunk().unwrap() {
        collected.extend(chunk);
    }
    assert_eq!(collected, bytes);
}

#[test]
fn serial_missing_path_is_an_error() {
    let path = PathBuf::from("/no/such/byte-source/tty-missing");
    let err = open_serial(&path, 115200, 16).unwrap_err();
    assert_eq!(err, SourceError::MissingPath { path });
}

#[test]
fn serial_chunk_size_zero_is_rejected() {
    let err = open_serial("/dev/null", 115200, 0).unwrap_err();
    assert_eq!(err, SourceError::InvalidChunkSize { size: 0 });
}

#[test]
fn serial_unsupported_baud_is_named() {
    let err = open_serial("/dev/null", 12345, 16).unwrap_err();
    assert_eq!(err, SourceError::UnsupportedBaud { baud: 12345 });
}

#[test]
fn serial_regular_file_is_not_a_tty() {
    let err = open_serial(fixture_path(), 115200, 16).unwrap_err();
    match err {
        SourceError::NotATty { .. } => {}
        other => panic!("expected NotATty, got {other:?}"),
    }
}

#[test]
fn a_chunk_is_not_treated_as_a_sentence_by_this_crate() {
    let mut source = from_reader(Cursor::new(b"$SDDPT,1"), 8).unwrap();
    let chunk = source.next_chunk().unwrap().unwrap();
    assert_eq!(chunk, b"$SDDPT,1");
    assert!(!chunk.contains(&b'\n'));
}
