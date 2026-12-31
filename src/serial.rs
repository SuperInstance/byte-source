use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::SourceError;
use crate::serial_unix;

/// Read-only serial source. Dropping it closes the device.
///
/// Open applies only the termios settings required to read. This type does
/// not write payload bytes and does not configure a device beyond those
/// settings.
#[derive(Debug)]
pub struct SerialSource {
    file: File,
    path: PathBuf,
    chunk_size: usize,
    timeout: Option<Duration>,
    finished: bool,
}

impl SerialSource {
    /// Open a device path read-only with an explicit baud.
    ///
    /// Reads block until at least one byte arrives, the device errors, or the
    /// caller drops the source.
    pub fn open(
        path: impl AsRef<Path>,
        baud: u32,
        chunk_size: usize,
    ) -> Result<Self, SourceError> {
        open_serial(path, baud, chunk_size)
    }

    /// Open a device path read-only with an explicit baud and a read timeout.
    ///
    /// Timeout must be from 0.1s through 25.5s. A wait that expires with no
    /// bytes returns [`SourceError::TimedOut`].
    pub fn open_with_timeout(
        path: impl AsRef<Path>,
        baud: u32,
        chunk_size: usize,
        timeout: Duration,
    ) -> Result<Self, SourceError> {
        open_serial_with_timeout(path, baud, chunk_size, timeout)
    }

    /// Caller-chosen chunk size.
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Device path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Read timeout, if one was set at open.
    pub fn timeout(&self) -> Option<Duration> {
        self.timeout
    }

    /// Read the next chunk of up to `chunk_size` bytes.
    ///
    /// A serial read may return fewer bytes than `chunk_size`. That short
    /// chunk is still raw bytes. It is not a sentence.
    pub fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, SourceError> {
        if self.finished {
            return Ok(None);
        }

        let mut buf = vec![0u8; self.chunk_size];
        loop {
            match self.file.read(&mut buf) {
                Ok(0) => {
                    if self.timeout.is_some() {
                        return Err(SourceError::TimedOut {
                            path: self.path.clone(),
                        });
                    }
                    self.finished = true;
                    return Ok(None);
                }
                Ok(n) => {
                    buf.truncate(n);
                    return Ok(Some(buf));
                }
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock && self.timeout.is_some() => {
                    return Err(SourceError::TimedOut {
                        path: self.path.clone(),
                    });
                }
                Err(err) => {
                    return Err(SourceError::from_io(Some(self.path.clone()), err));
                }
            }
        }
    }
}

impl Iterator for SerialSource {
    type Item = Result<Vec<u8>, SourceError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_chunk() {
            Ok(Some(chunk)) => Some(Ok(chunk)),
            Ok(None) => None,
            Err(err) => Some(Err(err)),
        }
    }
}

/// Open a serial device path read-only with an explicit baud.
pub fn open_serial(
    path: impl AsRef<Path>,
    baud: u32,
    chunk_size: usize,
) -> Result<SerialSource, SourceError> {
    open_serial_inner(path.as_ref(), baud, chunk_size, None)
}

/// Open a serial device path read-only with an explicit baud and timeout.
pub fn open_serial_with_timeout(
    path: impl AsRef<Path>,
    baud: u32,
    chunk_size: usize,
    timeout: Duration,
) -> Result<SerialSource, SourceError> {
    serial_unix::validate_timeout(timeout)?;
    open_serial_inner(path.as_ref(), baud, chunk_size, Some(timeout))
}

fn open_serial_inner(
    path: &Path,
    baud: u32,
    chunk_size: usize,
    timeout: Option<Duration>,
) -> Result<SerialSource, SourceError> {
    if chunk_size == 0 {
        return Err(SourceError::InvalidChunkSize { size: 0 });
    }
    serial_unix::validate_baud(baud)?;

    let path_buf = path.to_path_buf();
    let file = OpenOptions::new()
        .read(true)
        .write(false)
        .open(path)
        .map_err(|err| SourceError::from_io(Some(path_buf.clone()), err))?;

    serial_unix::configure_read_only(&file, &path_buf, baud, timeout)?;

    Ok(SerialSource {
        file,
        path: path_buf,
        chunk_size,
        timeout,
        finished: false,
    })
}
