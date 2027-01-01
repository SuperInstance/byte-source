use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::error::SourceError;

/// Successive byte chunks from a reader.
///
/// A yielded chunk is raw bytes. It is not a sentence, not a checksum, and
/// not a fact.
#[derive(Debug)]
pub struct ByteSource<R> {
    reader: R,
    chunk_size: usize,
    path: Option<PathBuf>,
    finished: bool,
}

impl ByteSource<File> {
    /// Open a filesystem path and prepare fixed-size reads until EOF.
    ///
    /// A missing path is [`SourceError::MissingPath`]. Chunk size must be at
    /// least 1. This open does not apply serial termios settings.
    pub fn open_path(path: impl AsRef<Path>, chunk_size: usize) -> Result<Self, SourceError> {
        open_path(path, chunk_size)
    }
}

impl<R: Read> ByteSource<R> {
    /// Wrap an already-open byte stream.
    pub fn from_reader(reader: R, chunk_size: usize) -> Result<Self, SourceError> {
        from_reader(reader, chunk_size)
    }

    /// Caller-chosen chunk size.
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Path used to open this source, if any.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Read the next chunk.
    ///
    /// Returns `Ok(Some(bytes))` with `1..=chunk_size` bytes, or `Ok(None)` at
    /// EOF. A short chunk is allowed. An empty chunk is never yielded.
    pub fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, SourceError> {
        if self.finished {
            return Ok(None);
        }

        let mut buf = vec![0u8; self.chunk_size];
        loop {
            match self.reader.read(&mut buf) {
                Ok(0) => {
                    self.finished = true;
                    return Ok(None);
                }
                Ok(n) => {
                    buf.truncate(n);
                    return Ok(Some(buf));
                }
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => {
                    return Err(SourceError::from_io(self.path.clone(), err));
                }
            }
        }
    }
}

impl<R: Read> Iterator for ByteSource<R> {
    type Item = Result<Vec<u8>, SourceError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_chunk() {
            Ok(Some(chunk)) => Some(Ok(chunk)),
            Ok(None) => None,
            Err(err) => Some(Err(err)),
        }
    }
}

/// Open a filesystem path and read fixed-size chunks until EOF.
pub fn open_path(
    path: impl AsRef<Path>,
    chunk_size: usize,
) -> Result<ByteSource<File>, SourceError> {
    if chunk_size == 0 {
        return Err(SourceError::InvalidChunkSize { size: 0 });
    }
    let path = path.as_ref().to_path_buf();
    let file = File::open(&path).map_err(|err| SourceError::from_io(Some(path.clone()), err))?;
    Ok(ByteSource {
        reader: file,
        chunk_size,
        path: Some(path),
        finished: false,
    })
}

/// Wrap an already-open byte stream and yield fixed-size chunks.
pub fn from_reader<R: Read>(reader: R, chunk_size: usize) -> Result<ByteSource<R>, SourceError> {
    if chunk_size == 0 {
        return Err(SourceError::InvalidChunkSize { size: 0 });
    }
    Ok(ByteSource {
        reader,
        chunk_size,
        path: None,
        finished: false,
    })
}
