# byte-source guide

## Why the byte hop is a separate crate

`nmea-lines` frames successive chunks into `$` sentences. `nmea-lift` lifts one sentence into facts or a reject. Neither crate opens a file or a serial port. A caller still needs a hop that turns a path or an already-open stream into chunks.

`byte-source` is that hop. It yields bytes. It does not look for `$`, `\n`, `*hh`, or a field.

## File and stream reads

`open_path` opens a filesystem path for reading. `from_reader` wraps a stream the caller already opened, such as a `Cursor` or a `File`.

Chunk size is caller-chosen and must be at least 1. Size 0 is `SourceError::InvalidChunkSize`.

Each successful `next_chunk` returns `1..=chunk_size` bytes. The last chunk may be shorter. After EOF, `next_chunk` returns `Ok(None)` and yields no empty chunk.

A missing path is `SourceError::MissingPath`. Open fails. No chunks are yielded.

A permission error is `SourceError::PermissionDenied`. The process does not panic.

## What a chunk is not

```text
chunk:  $SDDP
```

That chunk is five bytes. It is not the sentence `$SDDPT,1.50,0.0*63`. It is not a checksum. It is not `depth_mm = 1500`.

Feed chunks to `nmea-lines`. Feed framed lines to `nmea-lift`. Keep those jobs separate so a split read cannot be mistaken for a sentence, a checksum pass, or a fact.

## Serial open

On Unix, `open_serial` opens a device path read-only with an explicit baud. The caller chooses the baud. This crate does not guess 4800 or 115200.

Open applies only the termios settings required to read: raw mode, the requested baud, `CREAD | CLOCAL`, 8 data bits, and either a blocking read or a caller timeout. It does not write payload bytes. It does not flash firmware. It does not change device permissions.

`open_serial_with_timeout` accepts a timeout from 0.1s through 25.5s. If that wait expires with no bytes, the error is `SourceError::TimedOut`. That timeout is not a proof that the device will stay silent.

If the path is not a terminal, the error is `SourceError::NotATty`. If the baud is not in the supported set, the error is `SourceError::UnsupportedBaud`.

A serial read may return fewer bytes than `chunk_size`. That short chunk is still raw bytes.

Dropping `SerialSource` closes the device.

## Unsafe isolation

Safe Rust cannot call `tcgetattr`, `tcsetattr`, or `cfmakeraw`. Those `libc` calls are confined to `src/serial_unix.rs`. The rest of the crate denies unsafe code.

## Composition

1. Open a path or wrap a stream with this crate.
2. `push` each chunk into `nmea-lines`.
3. Pass each yielded `$` line to `nmea-lift`.
4. Keep rejected lines out of the fact store.

A pass at the byte hop does not prove the later hops.
