# Releases

## v0.5.3

- Share kept pieces of a stream buffer's storage within a bound, and allocate its heap storage zeroed. ([#28](https://github.com/base-rs/base-buffer/pull/28))

## v0.5.2

- Add `SlotPool::available_count`, the number of slots no buffer holds, so that a pool's owner can tell when every slot it handed out is back. ([#26](https://github.com/base-rs/base-buffer/pull/26))
- Update base-project to 0.2.0 and bake-cargo to 0.16.0. ([#25](https://github.com/base-rs/base-buffer/pull/25))
- Allocate a slot pool's slab uninitialized and zero each slot the first time it is handed out. ([#24](https://github.com/base-rs/base-buffer/pull/24))
- Update base-project to 0.1.20, bake-test to 0.4.3 and bake to 0.30.1. ([#23](https://github.com/base-rs/base-buffer/pull/23))

## v0.5.1

- Publish each release when its pull request merges, using Bake Cargo 0.15.0. ([#20](https://github.com/base-rs/base-buffer/pull/20))
- Add `BufferList::append_from`, which moves up to a limit of another list's front to the end of this one, moving shared handles and copying small own data into the destination's own storage. ([#19](https://github.com/base-rs/base-buffer/pull/19))

## v0.5.0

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

## v0.4.1

- Wake a pool's waiters after releasing their list, so that a waker may return a slot, or poll or drop an acquire, of the same pool within wake. ([#14](https://github.com/base-rs/base-buffer/pull/14))

## v0.4.0

**Breaking changes**

- `StreamBuffer::with_pool` and `BufferList::with_pool`, which took base-scheduler's `HeapBufferPool`, are replaced by `with_provider(impl Provider)`; replace `.with_pool(pool)` with `.with_provider(pool)`, which base-scheduler 0.8's `HeapBufferPool` implements, or pass a `SlotPool`. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- base-buffer no longer depends on base-scheduler: the owned-I/O traits its types implement, and `BufferSlice`, are base-buffer's own, and `SharedBuffer` converts from a `SharedLease`, or a `BufferSlice` of one, in place of base-scheduler 0.7's `FrozenBuffer`; base-scheduler 0.8 re-exports these types, so use base-buffer 0.4 with base-scheduler 0.8, since 0.7's traits are different traits. ([#12](https://github.com/base-rs/base-buffer/pull/12))
- the crate is `no_std` without its default `std` feature, and `IoBufSequence::io_slices`, `IoBufSequenceMut::io_slices_mut` and `BufferList::fill_io_slices`, which return `std::io::IoSlice`s, exist only with it; a build that turns default features off and uses them adds `features = ["std"]`. ([#12](https://github.com/base-rs/base-buffer/pull/12))

**Changes**

- Make base-buffer a no_std bottom crate holding the owned-I/O traits and the slot pool, moved from base-scheduler, with stream buffers and lists taking slots from any Provider. ([#12](https://github.com/base-rs/base-buffer/pull/12))

## v0.3.0

**Breaking changes**

- `SharedBytes` is renamed `SharedBuffer`, with the same methods; rename uses of `base_buffer::SharedBytes` to `base_buffer::SharedBuffer`. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- `SharedBytesList` and `SharedBytesListIter` are replaced by `BufferList` and `BufferListIter`, which keep the list's `new`, `push`, `len`, `is_empty`, `count`, `front`, `iter`, `fill_io_slices`, `advance`, `take_front`, `clear`, `Extend<SharedBuffer>` and `FromIterator<SharedBuffer>`, and add the writer's own storage, with `with_read_size`, `with_pool`, `extend`, `spare_up_to`, `filled`, `own_mut`, `give`, `give_part`, `data`, `data_mut` and `segments`; `BufferList` is not `Clone`. Rename the types; call `Extend::extend(&mut list, segments)` where `list.extend(segments)` added shared buffers, since the inherent `extend` copies bytes; and clone the segments rather than the list where a list was cloned. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- `StreamBuffer::fence(piece, prefix)` becomes `fence(piece)`, which writes no prefix and returns whether it fenced the piece rather than an `Option<usize>`; drop the prefix argument, and write any header as own data before the piece instead. ([#9](https://github.com/base-rs/base-buffer/pull/9))

**Changes**

- Curate the next release's breaking changes, and lock bake-releases 0.3.13, which reads a curated list. ([#10](https://github.com/base-rs/base-buffer/pull/10))
- Replace SharedBytesList with BufferList, an ordered list that keeps a writer's own data as ranges anywhere among shared buffers, and rename SharedBytes to SharedBuffer. ([#9](https://github.com/base-rs/base-buffer/pull/9))
- Record the accepted buffer model, with segments framed in their headroom, a list keeping the writer's own data as ranges, room declared from below and base-buffer as the bottom crate, and the measurements that settled it. ([#8](https://github.com/base-rs/base-buffer/pull/8))
- Record the future direction of pooled storage that is shared and returned to its pool. ([#6](https://github.com/base-rs/base-buffer/pull/6))

## v0.2.0

**Breaking changes**

- requires base-scheduler 0.7, whose buffer types base-buffer uses and exposes, such as `HeapBufferPool` in `StreamBuffer::with_pool`, so a crate using both moves to base-scheduler 0.7 with it. ([#4](https://github.com/base-rs/base-buffer/pull/4))

**Changes**

- Shrink grown storage lazily, adopt owned vectors, lend to one buffer reused for every read, and share fenced data from a shared borrow, on base-scheduler 0.7. ([#4](https://github.com/base-rs/base-buffer/pull/4))

## v0.1.0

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
