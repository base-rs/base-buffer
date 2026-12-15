# `base-buffer`

Buffers for protocols that read and write byte streams through [`base-scheduler`](https://github.com/base-rs/base-scheduler) capabilities: a reusable stream buffer that readers fill and parsers read in place, bytes shared without copying, and an ordered list of them for vectored writes.

## Usage

```sh
cargo add base-buffer
```

The API is experimental. A reader fills a `StreamBuffer`'s spare room, a parser reads the data in place, and data that must outlive the next read leaves as `SharedBytes`, shared when large and copied when small:

```rust
use base_buffer::{SharedBytes, SharedBytesList, StreamBuffer};

let mut buffer = StreamBuffer::new();
let mut source: &[u8] = b"GET / HTTP/1.1\r\n\r\nbody";
buffer
    .try_read_from(usize::MAX, |spare| std::io::Read::read(&mut source, spare))
    .unwrap();
let end = buffer.data().windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
buffer.advance(end);
let body = buffer.take_front(usize::MAX);

let mut output = SharedBytesList::new();
output.push(SharedBytes::from_static(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n"));
output.push(body);
assert_eq!(output.count(), 2);
```

- `StreamBuffer` is one contiguous region with a cursor. `spare_up_to` and `filled`, or `read_from` with any reader, fill the room after the data; `data`, `data_mut` and `advance` read and consume it in place; `take_front` hands its front out as `SharedBytes`, sharing a piece of at least 512 bytes and half of the storage and copying any other. `lend` and `restore` lend the room to completion-based reads. With `with_pool`, its storage comes from a `HeapBufferPool`, whose leases it splits to share pooled data.
- `SharedBytes` are bytes shared without copying, from a stream buffer, a pool's frozen views, vectors, `Arc`s or static slices; they are an `IoBuf`.
- `SharedBytesList` is an ordered list of `SharedBytes`, an `IoBufSequence` for owned vectored writes, which also fills `IoSlice`s for borrowed ones.

base-scheduler's types are part of this crate's interface, so a minor release of base-scheduler that changes them is a minor release of this crate too; the [design](design/buffers.md#compatibility) says which.

The [design](design/buffers.md) records the requirements, decisions and safety rules.

## Releases

<!-- bake-readme:releases:start -->

See [releases.md](releases.md) for the full release history.

### v0.1.0

- Add `StreamBuffer`, a reusable contiguous buffer for a sequential byte source, with owned loans of its room for completion-based reads; `SharedBytes`, bytes shared without copying; and `SharedBytesList`, an ordered list of them for vectored writes. Pooled storage splits base-scheduler's pool leases, so this requires `base-scheduler` 0.6.8.

<!-- bake-readme:releases:end -->

## See Also

- [base-buffer](https://github.com/base-rs/base-buffer) — Reusable stream buffers and shared bytes for protocols built on Base scheduler capabilities <!-- bake-readme:package -->
