# byte-source

[Source](https://github.com/SuperInstance/byte-source) · [API docs](https://docs.rs/byte-source) · [crates.io](https://crates.io/crates/byte-source)

`byte-source` reads a filesystem path or an already-open byte stream and yields successive byte chunks. Chunk size is chosen by the caller and must be at least 1. A missing path is an error and yields no chunks.

This crate is the byte hop. It does not frame NMEA, check a checksum, parse fields, or emit facts. `nmea-lines` frames. `nmea-lift` lifts.

A pass here leaves three claims unproved: a chunk is not a sentence, not a checksum, and not a fact.

Optional serial open takes a device path, read-only, with an explicit baud. A permission error is `SourceError::PermissionDenied`, not a panic. Serial open applies only the termios settings required to read. It does not write payload bytes.

## Install

```sh
cargo add byte-source
```

Library name: `byte_source`.

On Unix, serial open uses `libc` for termios. File and stream reads have no extra runtime dependency beyond the standard library.

## Level 1 — read a path in chunks

```rust
use byte_source::open_path;

let mut source = open_path("split-dpt.nmea", 5).unwrap();
while let Some(chunk) = source.next_chunk().unwrap() {
    println!("{} bytes", chunk.len());
}
```

The last chunk may be shorter than the requested size. EOF yields no further chunks.

## Level 2 — missing path, chunk size, and an open stream

```rust
use byte_source::{from_reader, open_path, SourceError};
use std::io::Cursor;

assert_eq!(
    open_path("/no/such/byte-source/missing.bin", 8).unwrap_err(),
    SourceError::MissingPath {
        path: "/no/such/byte-source/missing.bin".into()
    }
);

assert_eq!(
    from_reader(Cursor::new(b"abc"), 0).unwrap_err(),
    SourceError::InvalidChunkSize { size: 0 }
);
```

`from_reader` wraps a stream the caller already opened. This crate does not close a borrowed reader beyond dropping the wrapper.

## Level 3 — hand chunks to nmea-lines

```rust
use byte_source::open_path;
use nmea_lines::NmeaLines;

let mut source = open_path("split-dpt.nmea", 5).unwrap();
let mut lines = NmeaLines::new();
while let Some(chunk) = source.next_chunk().unwrap() {
    let framed = lines.push(&chunk);
    for line in framed.lines {
        println!("{line}");
    }
}
```

A framed line is still not a checksum proof. Pass each yielded `$` line to `nmea-lift` when you want facts.

On Unix, a serial device can be opened read-only:

```rust
use std::time::Duration;

let mut serial = byte_source::open_serial_with_timeout(
    "/dev/ttyACM0",
    115200,
    64,
    Duration::from_secs(2),
).unwrap();
match serial.next_chunk() {
    Ok(Some(chunk)) => println!("{} serial bytes", chunk.len()),
    Ok(None) => println!("no serial bytes"),
    Err(err) => println!("{err}"),
}
```

## Level 4 — what a chunk does not prove

A chunk shows that some bytes were read. It does not show that those bytes contain a complete `$` sentence, that a checksum matches, or that `nmea-lift` would emit `depth_mm`. Framing belongs to `nmea-lines`. Checksum and facts belong to `nmea-lift`.

Serial bytes are not identified as NMEA, Bridge, or any other protocol unless the bytes themselves show that.

## Unsafe

The public crate denies unsafe code. Unix serial open needs `termios`, which requires `unsafe` calls into `libc`. Those calls live only in `src/serial_unix.rs`. They set baud, raw mode, and read timeout so the process can read. They do not write payload bytes.

## For agents

1. Call `open_path` or `from_reader` with a chunk size of at least 1.
2. Treat a missing path as `MissingPath`. Do not invent chunks.
3. Pass chunks to `nmea-lines` if you need sentences. Do not frame here.
4. Pass framed lines to `nmea-lift` if you need facts. Do not lift here.
5. On serial `PermissionDenied`, record the named error. Do not panic.
6. Read [docs/guide.md](docs/guide.md) for the read rules and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`nmea-lines`](https://crates.io/crates/nmea-lines): frames these chunks into sentences
- [`nmea-lift`](https://crates.io/crates/nmea-lift): checks a sentence and turns it into facts

## License

MIT OR Apache-2.0.
