use std::fmt;
use std::io;
use std::path::PathBuf;

/// Why a byte source could not open or could not yield the next chunk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceError {
    /// The path does not exist. No chunks are yielded.
    MissingPath { path: PathBuf },
    /// Chunk size must be at least 1.
    InvalidChunkSize { size: usize },
    /// The caller is not allowed to open the path. This is not a panic.
    PermissionDenied { path: PathBuf },
    /// The requested serial baud is not in the supported set.
    UnsupportedBaud { baud: u32 },
    /// Serial open succeeded, but the path is not a terminal.
    NotATty { path: PathBuf },
    /// Serial support is not available on this target.
    SerialUnsupported,
    /// A serial wait expired with no bytes. This is not a file EOF proof.
    TimedOut { path: PathBuf },
    /// The serial read timeout is outside the range this crate can apply.
    InvalidTimeout,
    /// Another I/O failure while opening or reading.
    Io {
        path: Option<PathBuf>,
        kind: io::ErrorKind,
        message: String,
    },
}

impl SourceError {
    pub(crate) fn from_io(path: Option<PathBuf>, err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::NotFound => match path {
                Some(path) => SourceError::MissingPath { path },
                None => SourceError::Io {
                    path: None,
                    kind: err.kind(),
                    message: err.to_string(),
                },
            },
            io::ErrorKind::PermissionDenied => match path {
                Some(path) => SourceError::PermissionDenied { path },
                None => SourceError::Io {
                    path: None,
                    kind: err.kind(),
                    message: err.to_string(),
                },
            },
            kind => SourceError::Io {
                path,
                kind,
                message: err.to_string(),
            },
        }
    }
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceError::MissingPath { path } => {
                write!(f, "missing path {}", path.display())
            }
            SourceError::InvalidChunkSize { size } => {
                write!(f, "chunk size must be at least 1 (got {size})")
            }
            SourceError::PermissionDenied { path } => {
                write!(f, "permission denied {}", path.display())
            }
            SourceError::UnsupportedBaud { baud } => {
                write!(f, "unsupported baud {baud}")
            }
            SourceError::NotATty { path } => {
                write!(f, "not a tty {}", path.display())
            }
            SourceError::SerialUnsupported => {
                write!(f, "serial open is not supported on this target")
            }
            SourceError::TimedOut { path } => {
                write!(f, "serial read timed out {}", path.display())
            }
            SourceError::InvalidTimeout => {
                write!(
                    f,
                    "serial read timeout must be from 0.1s through 25.5s"
                )
            }
            SourceError::Io {
                path: Some(path),
                message,
                ..
            } => write!(f, "i/o error on {}: {message}", path.display()),
            SourceError::Io {
                path: None,
                message,
                ..
            } => write!(f, "i/o error: {message}"),
        }
    }
}

impl std::error::Error for SourceError {}
