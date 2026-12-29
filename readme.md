# `base-buffer`

Buffers for protocols that read and write byte streams, beneath [`base-scheduler`](https://github.com/base-rs/base-scheduler) capabilities and usable without `std`: a reusable stream buffer that readers fill and parsers read in place, buffers shared without copying, and an ordered list of segments a writer fills for vectored writes, its own data anywhere among the shared ones.

## Usage

```sh
cargo add base-buffer
```

The interface is experimental. A reader fills a `StreamBuffer`'s spare room, a parser reads the data in place, and data that must outlive the next read leaves as `SharedBuffer`, shared when large and copied when small:

```rust
use base_buffer::{BufferList, SharedBuffer, StreamBuffer};

let mut buffer = StreamBuffer::new();
let mut source: &[u8] = b"GET / HTTP/1.1\r\n\r\nbody";
buffer
    .try_read_from(usize::MAX, |spare| std::io::Read::read(&mut source, spare))
    .unwrap();
let end = buffer.data().windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
buffer.advance(end);
let body = buffer.take_front(usize::MAX);

let mut output = BufferList::new();
output.extend(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n");
output.push(body);
assert_eq!(output.segments().len(), 2);
```

- `StreamBuffer` is one contiguous region with a cursor. `spare_up_to` and `filled`, or `read_from` with any reader, fill the room after the data; `data`, `data_mut`, `advance` and `truncate` read and consume it in place; `take_front` hands its front out as `SharedBuffer`, sharing a large piece and copying a small one. `adopt` takes an owned vector as its storage without a copy when it has no data. `clear` returns grown storage to the read size, and storage grown for large data is kept while large data keeps coming. `lend(limit)` and `restore` lend the room to completion-based reads as an `OwnedBuffer`; `lend_to` and `restore_from` do the same with one buffer reused for every read, pointed at each new loan in place, for a reader that must reach only the lent room. `fence` marks a piece of the data as never written again while it is shared, so that `share` shares it from a shared borrow. With `with_provider`, its storage comes from a `Provider`, such as a `SlotPool` or base-scheduler's `HeapBufferPool`.
- `OwnedBuffer` is a window of bytes written by one holder, with room before and after it for framing in place, from a pool's slot, a stream buffer's loan or a vector; `share` or `SharedBuffer::from` makes it shared without a copy. A `SlotPool` hands out its slots as `OwnedBuffer`s, returned to the pool with their last holder.
- `SharedBuffer` is a window of bytes shared without copying, from a stream buffer, a pool's slots, vectors, `Arc`s or static slices, or copied into a block of their own with `copy_from_slice`; it is an `IoBuf`.
- `BufferList` is the ordered list a writer fills and a vectored write sends: shared buffers, given without a copy with `give` and `push`, and the writer's own data, written with `extend` or `spare_up_to` and `filled` into a `StreamBuffer` of its own, anywhere among them, kept where it is written, so that a frame's header before a shared payload, or a chunk's framing and trailers around and after one, costs no allocation, count or copy. `give` copies a small piece after the own data instead. `front` and `advance`, `segments` or `fill_io_slices`, and `take_front` consume it, `truncate` drops data from its back, and `make_contiguous` makes it one slice; it is an `IoBufSequence` for owned vectored writes.

The crate is `no_std` with `alloc`; its default `std` feature adds the `IoSlice` methods, the conversion of `BufferPoolOptionsError` into `io::Error`, and a `Mutex` for the pool's list of waiters in place of a spinlock.

The owned-I/O traits, `IoBuf` and its relatives, and the pool's storage, `SlotPool`, are this crate's, and base-scheduler re-exports them, so a minor release of this crate that changes them is a minor release of base-scheduler too; the [design](design/buffers.md#compatibility) says which. `StreamBuffer::with_provider` and `BufferList::with_provider` take storage from any `Provider`, such as base-scheduler's `HeapBufferPool`.

The [design](design/buffers.md) records the requirements, decisions and safety rules.

## Releases

<!-- bake-readme:releases:start -->

See [releases.md](releases.md) for the full release history.

### v0.5.3

- Share kept pieces of a stream buffer's storage within a bound, and allocate its heap storage zeroed. ([#28](https://github.com/base-rs/base-buffer/pull/28))

### v0.5.2

- Add `SlotPool::available_count`, the number of slots no buffer holds, so that a pool's owner can tell when every slot it handed out is back. ([#26](https://github.com/base-rs/base-buffer/pull/26))
- Update base-project to 0.2.0 and bake-cargo to 0.16.0. ([#25](https://github.com/base-rs/base-buffer/pull/25))
- Allocate a slot pool's slab uninitialized and zero each slot the first time it is handed out. ([#24](https://github.com/base-rs/base-buffer/pull/24))
- Update base-project to 0.1.20, bake-test to 0.4.3 and bake to 0.30.1. ([#23](https://github.com/base-rs/base-buffer/pull/23))

### v0.5.1

- Publish each release when its pull request merges, using Bake Cargo 0.15.0. ([#20](https://github.com/base-rs/base-buffer/pull/20))
- Add `BufferList::append_from`, which moves up to a limit of another list's front to the end of this one, moving shared handles and copying small own data into the destination's own storage. ([#19](https://github.com/base-rs/base-buffer/pull/19))

<!-- bake-readme:releases:end -->

## See Also

- [base-buffer](https://github.com/base-rs/base-buffer) — Stream buffers, shared bytes, pooled slots and the owned-I/O traits beneath Base scheduler capabilities <!-- bake-readme:package -->
