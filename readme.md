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

### v0.1.0

- Add `StreamBuffer`, a reusable contiguous buffer for a sequential byte source, with owned loans of its room for completion-based reads; `SharedBytes`, bytes shared without copying; and `SharedBytesList`, an ordered list of them for vectored writes. Pooled storage splits base-scheduler's pool leases, so this requires `base-scheduler` 0.6.8.
- Return the 0.1.0 notes to Unreleased, so that the release can be prepared again with notes generated from the history, which the release check requires. ([#2](https://github.com/base-rs/base-buffer/pull/2))
- Describe a lone handle's drop and the crate's coupling to base-scheduler, and add keywords and categories. ([ab186c1](https://github.com/base-rs/base-buffer/commit/ab186c17cf951fdd36d4ee758916b23bd15b2420))
- Explain why a block's impossible capacity aborts, and why the abort is written inside unreachable. ([d08a70f](https://github.com/base-rs/base-buffer/commit/d08a70f008258a9c3f13d2d2ab005bc75d9d1964))
- Let a list's segments iterate from either end, as a fused iterator. ([20ea5d7](https://github.com/base-rs/base-buffer/commit/20ea5d7bafa117a4c7870d361abdcb0c7d21d893))
- Describe emptying a pool lease from which nothing was split without reclaiming it. ([6b3c934](https://github.com/base-rs/base-buffer/commit/6b3c934f6c32394b7c493e43d14b8c93ca0da809))
- Start an emptied pool lease again at its slot's front without reclaiming it when nothing was split from it. ([882bc7d](https://github.com/base-rs/base-buffer/commit/882bc7dc106f32cfc28d0acc8eb3a81f40e37dda))
- Describe a list's inline first segment in the buffers design. ([87267f2](https://github.com/base-rs/base-buffer/commit/87267f27f3ce4e23a3eac9bb6043c82181fb73d7))
- Keep a list's first segment inline, so that a list of one segment, as a body's single chunk is, never touches its queue. ([923e15b](https://github.com/base-rs/base-buffer/commit/923e15ba2580166c8efb01f9c609b994288e4688))
- Describe a buffer's first storage as holding what its first use asks for. ([7e89c94](https://github.com/base-rs/base-buffer/commit/7e89c94eae47b9e3b0b4bb25a76767a62f32ea8f))
- Cut the per-piece cost of small pieces by inlining the hot paths, freeing a block its handle holds alone without a read-modify-write, sizing a buffer's first storage to its first use and dropping a whole list by popping. ([b4bfb01](https://github.com/base-rs/base-buffer/commit/b4bfb010e97802f54a3c06cdf7e67c8ef6ac03dc))
- Commit a lockfile resolving base-scheduler 0.6.8 from crates.io, now that it is published, and update the release order. ([1e31961](https://github.com/base-rs/base-buffer/commit/1e31961211515bd4a9d979b706204c54c8321f20))
- Abort rather than unwind if a block's capacity could not be recorded, withdraw the room offered on every change to the buffer, keep a lent slot in place when data_mut finds no data, and correct the design note's account of data below a lease's range, with its open question and the release order. ([9136de7](https://github.com/base-rs/base-buffer/commit/9136de797792223a3c8ecef509439a215896c588))
- Name read_from's closure argument spare, as spare_up_to returns it, in the documentation, readme, tests and design, and record reading through an async closure as decided. ([72c881e](https://github.com/base-rs/base-buffer/commit/72c881e81887367e45887106b3b6aeb59ad39713))
- Record a pool slot's size when the slot is taken, check filled against the room last offered, grow storage geometrically, write a pool slot only within its lease's range, compact within that range, release a lent slot on clear, and document read cancellation, reservations and frozen-view retention. ([cfc89ed](https://github.com/base-rs/base-buffer/commit/cfc89ed91ff25c75bb0434075ea1127d40b7b906))
- Stop tracking a lockfile generated under the local base-scheduler path patch, and ignore .cargo, until base-scheduler 0.6.8 is published and a lockfile resolving against crates.io can be committed. ([5421138](https://github.com/base-rs/base-buffer/commit/54211385189eaca43d083d799c4db4f869b3707e))
- Describe the crate in its readme, run the readme's example as a doctest, and record the buffers' design, decisions and history. ([548c06b](https://github.com/base-rs/base-buffer/commit/548c06bdd4c41b51ecfdff7c7a3b095afae12789))
- Add StreamBuffer, a contiguous buffer with a cursor and owned loans of its room, SharedBytes, bytes shared without copying, and SharedBytesList, an ordered list of them for vectored writes, sharing large pieces of heap blocks and split pool leases and copying small ones. ([6d0b606](https://github.com/base-rs/base-buffer/commit/6d0b606e0479400bd9b0a5d9ed9d7054d225c901))
- Add base-buffer's project files, task tooling and CI, with Miri under both aliasing models as parallel jobs, mirroring base-endpoint. ([cdcd477](https://github.com/base-rs/base-buffer/commit/cdcd4772a38be0877d169c240afb226c28b0c4fc))

<!-- bake-readme:releases:end -->

## See Also

- [base-buffer](https://github.com/base-rs/base-buffer) — Reusable stream buffers and shared bytes for protocols built on Base scheduler capabilities <!-- bake-readme:package -->
