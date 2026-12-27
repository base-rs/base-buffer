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

### v0.5.0

**Breaking changes**

- `SlotPool::try_acquire` and `acquire` return an `OwnedBuffer` whose window is the whole slot, and `BufferLease`, `SharedLease` and `ReceiveBuffer` are removed; use `OwnedBuffer::share` where a lease was frozen, `OwnedBuffer::split_to` followed by `share()` where a lease was split, since the old split gave a shared piece, `SharedBuffer::try_unique` where `is_unique` was asked, and `SharedBuffer::range` where a `SharedLease` was viewed; `SharedBuffer` converts from an `OwnedBuffer` in place of a `SharedLease` or a `BufferSlice` of one. A stream buffer reclaims its storage itself; where a lease was reclaimed after its pieces were dropped, share it and take it back with `try_unique`, which succeeds once no piece remains and gives the window that was left, with the rest of the slot as room, where `reclaim` widened it to the whole slot. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `SlotPool::capacity` is renamed `buffer_count`. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `Provider` requires `allocate(payload) -> Option<OwnedBuffer>`, which returns storage with the room the provider reserves, in place of `slot_pool(&self) -> &SlotPool`, which is no longer to be implemented; it gains `reservation()`, returning `Reservation::NONE` by default, and `StreamBuffer::with_provider` and `BufferList::with_provider` take a provider that is `Send + Sync + 'static`. A provider over a `SlotPool` passes the pool itself, which implements `Provider`, or delegates to it with `self.pool.allocate(payload)`, which reserves no room, composing a `Layer` over the pool to declare some, and drops its `slot_pool` implementation. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `StreamBufferLoan` is replaced by `OwnedBuffer`: `StreamBuffer::lend(limit)` replaces `lend()` and `lend_up_to(limit)`, `restore` takes the `OwnedBuffer` back, and `take_loan` and `From<StreamBufferLoan> for StreamBuffer` are removed; replace `lend()` with `lend(usize::MAX)` and `lend_up_to(n)` with `lend(n)`, and lend one stream buffer's room to another with `lend_to` and take it back with `restore_from` where a loan was taken out or made into a stream buffer. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `StreamBuffer::share(bytes, before)` becomes `share(bytes)`, which shares as `before` 0 did; drop the second argument. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `BufferList::iter`, `count` and `data` are removed, and `data_mut` is renamed `make_contiguous`; use `segments()` for `iter()`, `segments().len()` for `count()`, and `front()`, which returns `None` for an empty list, for `data()`, which gave the front segment or an empty slice. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `SharedBuffer::as_mut_slice` is removed; use `try_unique`, which gives the last holder an `OwnedBuffer`, and its `data_mut`. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- `BufferList::push` takes `impl Into<SharedBuffer>`, as `give` does, so a call that converted with `.into()` no longer infers its type; drop the `.into()`, or name `SharedBuffer::from`. ([#17](https://github.com/base-rs/base-buffer/pull/17))

**Changes**

- Release step 3's buffers: every storage kind behind one owner and counted inline, pools handing out OwnedBuffer, and a simpler interface, with the record of step 3's rounds on hana. ([#17](https://github.com/base-rs/base-buffer/pull/17))
- Record step 3's targets as the user decided them, with the waker fix counted rather than timed and target 3's accepted miss. ([#16](https://github.com/base-rs/base-buffer/pull/16))

### v0.4.1

- Wake a pool's waiters after releasing their list, so that a waker may return a slot, or poll or drop an acquire, of the same pool within wake. ([#14](https://github.com/base-rs/base-buffer/pull/14))

### v0.4.0

**Breaking changes**

- `StreamBuffer::with_pool` and `BufferList::with_pool`, which took base-scheduler's `HeapBufferPool`, are replaced by `with_provider(impl Provider)`; replace `.with_pool(pool)` with `.with_provider(pool)`, which base-scheduler 0.8's `HeapBufferPool` implements, or pass a `SlotPool`. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- base-buffer no longer depends on base-scheduler: the owned-I/O traits its types implement, and `BufferSlice`, are base-buffer's own, and `SharedBuffer` converts from a `SharedLease`, or a `BufferSlice` of one, in place of base-scheduler 0.7's `FrozenBuffer`; base-scheduler 0.8 re-exports these types, so use base-buffer 0.4 with base-scheduler 0.8, since 0.7's traits are different traits. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- the crate is `no_std` without its default `std` feature, and `IoBufSequence::io_slices`, `IoBufSequenceMut::io_slices_mut` and `BufferList::fill_io_slices`, which return `std::io::IoSlice`s, exist only with it; a build that turns default features off and uses them adds `features = ["std"]`. ([#12](https://github.com/base-rs/base-buffer/pull/12))

**Changes**

- Make base-buffer a no_std bottom crate holding the owned-I/O traits and the slot pool, moved from base-scheduler, with stream buffers and lists taking slots from any Provider. ([#12](https://github.com/base-rs/base-buffer/pull/12))

<!-- bake-readme:releases:end -->

## See Also

- [base-buffer](https://github.com/base-rs/base-buffer) — Stream buffers, shared bytes, pooled slots and the owned-I/O traits beneath Base scheduler capabilities <!-- bake-readme:package -->
