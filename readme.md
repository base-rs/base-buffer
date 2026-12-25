# `base-buffer`

Buffers for protocols that read and write byte streams, beneath [`base-scheduler`](https://github.com/base-rs/base-scheduler) capabilities and usable without `std`: a reusable stream buffer that readers fill and parsers read in place, buffers shared without copying, and an ordered list of segments a writer fills for vectored writes, its own data anywhere among the shared ones.

## Usage

```sh
cargo add base-buffer
```

The API is experimental. A reader fills a `StreamBuffer`'s spare room, a parser reads the data in place, and data that must outlive the next read leaves as `SharedBuffer`, shared when large and copied when small:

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
assert_eq!(output.count(), 2);
```

- `StreamBuffer` is one contiguous region with a cursor. `spare_up_to` and `filled`, or `read_from` with any reader, fill the room after the data; `data`, `data_mut` and `advance` read and consume it in place; `take_front` hands its front out as `SharedBuffer`, sharing a piece of at least 512 bytes and half of the storage and copying any other. `adopt` takes an owned vector as its storage without a copy when it has no data. `clear` returns grown storage to the read size. Storage grown for large data is kept while large data keeps coming, and returned to the read size once it has not been needed for a while. `lend` and `restore` lend the room to completion-based reads, and a buffer built from a loan, `StreamBuffer::from(loan)`, reaches only the lent room, for a reader that must not reach the lender's data; `take_loan` takes the loan back to restore what was read in place. `lend_to` and `restore_from` do the same with one buffer reused for every read, pointed at each new loan in place, for an owner that lends for each read. `fence` marks a piece of the data, large enough to share, as never written again while it is shared, and says whether it did, so that `share` shares it from a shared borrow, as a reader handing out what it read by reference keeps it; `fence_floor` says below what length no piece is fenced. With `with_provider`, its storage comes from a `Provider`'s `SlotPool`, such as base-scheduler's `HeapBufferPool`, whose leases it splits to share pooled data.
- `SharedBuffer` is a window of bytes shared without copying, from a stream buffer, a pool's shared leases, vectors, `Arc`s or static slices, or copied into a block of their own with `copy_from_slice`; it is an `IoBuf`.
- `BufferList` is the ordered list a writer fills and a vectored write sends: shared buffers, given without a copy with `give` and `push`, and the writer's own data, written with `extend` or `spare_up_to` and `filled` into a `StreamBuffer` of its own, anywhere among them, kept where it is written, so that a frame's header before a shared payload, or a chunk's framing and trailers around and after one, costs no allocation, count or copy. `give` copies a piece of at most 1 KiB, or of the read size when that is smaller, after the own data instead. `data` and `advance`, `segments` or `fill_io_slices`, and `take_front` consume it; it is an `IoBufSequence` for owned vectored writes.

The crate is `no_std` with `alloc`; its default `std` feature adds the `IoSlice` methods, the conversion of `BufferPoolOptionsError` into `io::Error`, and a `Mutex` for the pool's list of waiters in place of a spinlock.

The owned-I/O traits, `IoBuf` and its relatives, and the pool's storage, `SlotPool` with its `BufferLease` and `SharedLease`, are this crate's, and base-scheduler re-exports them, so a minor release of this crate that changes them is a minor release of base-scheduler too; the [design](design/buffers.md#compatibility) says which. `StreamBuffer::with_provider` and `BufferList::with_provider` take storage from any `Provider`, such as base-scheduler's `HeapBufferPool`.

The [design](design/buffers.md) records the requirements, decisions and safety rules.

## Releases

<!-- bake-readme:releases:start -->

See [releases.md](releases.md) for the full release history.

### v0.4.0

**Breaking changes**

- `StreamBuffer::with_pool` and `BufferList::with_pool`, which took base-scheduler's `HeapBufferPool`, are replaced by `with_provider(impl Provider)`; replace `.with_pool(pool)` with `.with_provider(pool)`, which base-scheduler 0.8's `HeapBufferPool` implements, or pass a `SlotPool`. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- base-buffer no longer depends on base-scheduler: the owned-I/O traits its types implement, and `BufferSlice`, are base-buffer's own, and `SharedBuffer` converts from a `SharedLease`, or a `BufferSlice` of one, in place of base-scheduler 0.7's `FrozenBuffer`; base-scheduler 0.8 re-exports these types, so use base-buffer 0.4 with base-scheduler 0.8, since 0.7's traits are different traits. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- the crate is `no_std` without its default `std` feature, and `IoBufSequence::io_slices`, `IoBufSequenceMut::io_slices_mut` and `BufferList::fill_io_slices`, which return `std::io::IoSlice`s, exist only with it; a build that turns default features off and uses them adds `features = ["std"]`. ([#12](https://github.com/base-rs/base-buffer/pull/12))

**Changes**

- Make base-buffer a no_std bottom crate holding the owned-I/O traits and the slot pool, moved from base-scheduler, with stream buffers and lists taking slots from any Provider. ([#12](https://github.com/base-rs/base-buffer/pull/12))

### v0.3.0

**Breaking changes**

- `SharedBytes` is renamed `SharedBuffer`, with the same methods; rename uses of `base_buffer::SharedBytes` to `base_buffer::SharedBuffer`. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- `SharedBytesList` and `SharedBytesListIter` are replaced by `BufferList` and `BufferListIter`, which keep the list's `new`, `push`, `len`, `is_empty`, `count`, `front`, `iter`, `fill_io_slices`, `advance`, `take_front`, `clear`, `Extend<SharedBuffer>` and `FromIterator<SharedBuffer>`, and add the writer's own storage, with `with_read_size`, `with_pool`, `extend`, `spare_up_to`, `filled`, `own_mut`, `give`, `give_part`, `data`, `data_mut` and `segments`; `BufferList` is not `Clone`. Rename the types; call `Extend::extend(&mut list, segments)` where `list.extend(segments)` added shared buffers, since the inherent `extend` copies bytes; and clone the segments rather than the list where a list was cloned. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- `StreamBuffer::fence(piece, prefix)` becomes `fence(piece)`, which writes no prefix and returns whether it fenced the piece rather than an `Option<usize>`; drop the prefix argument, and write any header as own data before the piece instead. ([#9](https://github.com/base-rs/base-buffer/pull/9))

**Changes**

- Curate the next release's breaking changes, and lock bake-releases 0.3.13, which reads a curated list. ([#10](https://github.com/base-rs/base-buffer/pull/10))
- Replace SharedBytesList with BufferList, an ordered list that keeps a writer's own data as ranges anywhere among shared buffers, and rename SharedBytes to SharedBuffer. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- Record the accepted buffer model, with segments framed in their headroom, a list keeping the writer's own data as ranges, room declared from below and base-buffer as the bottom crate, and the measurements that settled it. ([#8](https://github.com/base-rs/base-buffer/pull/8))
- Record the future direction of pooled storage that is shared and returned to its pool. ([#6](https://github.com/base-rs/base-buffer/pull/6))

### v0.2.0

**Breaking changes**

- requires base-scheduler 0.7, whose buffer types base-buffer uses and exposes, such as `HeapBufferPool` in `StreamBuffer::with_pool`, so a crate using both moves to base-scheduler 0.7 with it. ([#4](https://github.com/base-rs/base-buffer/pull/4))

**Changes**

- Shrink grown storage lazily, adopt owned vectors, lend to one buffer reused for every read, and share fenced data from a shared borrow, on base-scheduler 0.7. ([#4](https://github.com/base-rs/base-buffer/pull/4))

<!-- bake-readme:releases:end -->

## See Also

- [base-buffer](https://github.com/base-rs/base-buffer) — Stream buffers, shared bytes, pooled slots and the owned-I/O traits beneath Base scheduler capabilities <!-- bake-readme:package -->
