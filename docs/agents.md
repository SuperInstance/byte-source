# byte-source agent contract

## Call

- `open_path(path, chunk_size) -> Result<ByteSource<File>, SourceError>`
- `from_reader(reader, chunk_size) -> Result<ByteSource<R>, SourceError>`
- `ByteSource::next_chunk() -> Result<Option<Vec<u8>>, SourceError>`
- Unix: `open_serial(path, baud, chunk_size) -> Result<SerialSource, SourceError>`
- Unix: `open_serial_with_timeout(path, baud, chunk_size, timeout) -> Result<SerialSource, SourceError>`
- Unix: `SerialSource::next_chunk() -> Result<Option<Vec<u8>>, SourceError>`

Chunk size must be at least 1.

## Success

`Ok(Some(chunk))` is a non-empty byte vector of length at most `chunk_size`. The bytes are the bytes that were read. They are not decoded, framed, or lifted.

`Ok(None)` from a file or stream means EOF. No empty chunk is yielded.

## Failure

`SourceError::MissingPath { path }` means the path does not exist. Display text is `missing path {path}`. No chunks are yielded.

`SourceError::InvalidChunkSize { size }` means the caller passed 0. Display text is `chunk size must be at least 1 (got 0)`.

`SourceError::PermissionDenied { path }` means the open was refused. Display text is `permission denied {path}`. This is a named error, not a panic.

`SourceError::UnsupportedBaud { baud }` means serial open rejected that baud.

`SourceError::NotATty { path }` means serial open found a non-terminal path.

`SourceError::TimedOut { path }` means a serial wait expired with no bytes.

`SourceError::InvalidTimeout` means the serial timeout was outside 0.1s through 25.5s.

`SourceError::Io { .. }` is any other open or read failure.

## Invariants

- A missing path yields no chunks.
- Chunk size 0 is refused before any read.
- This crate does not frame NMEA, check a checksum, parse fields, or emit facts.
- A chunk is not a sentence, not a checksum, and not a fact.
- Serial open is read-only. Payload bytes are not written.
- Serial open applies only the termios settings required to read.
- Dropping `SerialSource` closes the device.
- Unsafe termios calls stay in `src/serial_unix.rs`.

## Out of scope

NMEA framing, checksum verification, field parsing, fact emission, query answering, firmware flash, device permission changes, and Bridge RPC. Those jobs belong to the caller or to `nmea-lines` and `nmea-lift`.

## Does not prove

A chunk does not prove that those bytes contain a complete `$` sentence, that a checksum matches, or that `nmea-lift` would emit `depth_mm`.
