//! Read a file path or an already-open byte stream and yield successive byte chunks.
//!
//! This crate is the byte hop. It does not frame NMEA, check a checksum, parse
//! fields, or emit facts. A chunk is not a sentence, not a checksum, and not a
//! fact.
//!
//! ```
//! use byte_source::{from_reader, ByteSource};
//! use std::io::Cursor;
//!
//! let mut source = from_reader(Cursor::new(b"$SDDPT,1.50,0.0*63\n"), 5).unwrap();
//! let first = source.next_chunk().unwrap().unwrap();
//! assert_eq!(first, b"$SDDP");
//! ```

#![deny(unsafe_code)]

mod error;
mod source;

#[cfg(unix)]
mod serial;
#[cfg(unix)]
#[allow(unsafe_code)]
mod serial_unix;

pub use error::SourceError;
pub use source::{from_reader, open_path, ByteSource};

#[cfg(unix)]
pub use serial::{open_serial, open_serial_with_timeout, SerialSource};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Cursor;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("byte-source-test-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn chunk_size_zero_is_rejected() {
        let err = from_reader(Cursor::new(b"abc"), 0).unwrap_err();
        assert_eq!(err, SourceError::InvalidChunkSize { size: 0 });
        assert_eq!(err.to_string(), "chunk size must be at least 1 (got 0)");
    }

    #[test]
    fn stream_yields_fixed_chunks_then_a_short_tail() {
        let mut source = from_reader(Cursor::new(b"abcdefg"), 3).unwrap();
        assert_eq!(source.next_chunk().unwrap(), Some(b"abc".to_vec()));
        assert_eq!(source.next_chunk().unwrap(), Some(b"def".to_vec()));
        assert_eq!(source.next_chunk().unwrap(), Some(b"g".to_vec()));
        assert_eq!(source.next_chunk().unwrap(), None);
        assert_eq!(source.next_chunk().unwrap(), None);
    }

    #[test]
    fn empty_stream_yields_no_chunks() {
        let mut source = from_reader(Cursor::new(Vec::<u8>::new()), 4).unwrap();
        assert_eq!(source.next_chunk().unwrap(), None);
    }

    #[test]
    fn missing_path_is_an_error_and_yields_no_chunks() {
        let path = PathBuf::from("/no/such/byte-source/missing.bin");
        let err = open_path(&path, 8).unwrap_err();
        assert_eq!(
            err,
            SourceError::MissingPath {
                path: path.clone()
            }
        );
        assert_eq!(
            err.to_string(),
            "missing path /no/such/byte-source/missing.bin"
        );
    }

    #[test]
    fn open_path_reads_until_eof() {
        let dir = scratch_dir();
        let path = dir.join("payload.bin");
        fs::write(&path, b"abcdef").unwrap();
        let mut source = open_path(&path, 4).unwrap();
        assert_eq!(source.next_chunk().unwrap(), Some(b"abcd".to_vec()));
        assert_eq!(source.next_chunk().unwrap(), Some(b"ef".to_vec()));
        assert_eq!(source.next_chunk().unwrap(), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_path_rejects_chunk_size_zero_before_reading() {
        let dir = scratch_dir();
        let path = dir.join("payload.bin");
        fs::write(&path, b"abc").unwrap();
        let err = open_path(&path, 0).unwrap_err();
        assert_eq!(err, SourceError::InvalidChunkSize { size: 0 });
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn permission_denied_on_unreadable_file_is_named() {
        use std::os::unix::fs::PermissionsExt;

        let dir = scratch_dir();
        let path = dir.join("secret.bin");
        fs::write(&path, b"abc").unwrap();
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_mode(0o000);
        fs::set_permissions(&path, perms).unwrap();

        let err = open_path(&path, 4).unwrap_err();
        assert_eq!(
            err,
            SourceError::PermissionDenied {
                path: path.clone()
            }
        );

        let mut restore = fs::metadata(&path).unwrap().permissions();
        restore.set_mode(0o644);
        fs::set_permissions(&path, restore).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
