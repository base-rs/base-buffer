# Buffers

A protocol keeps a buffer for each stream it reads: bytes arrive in it, a parser takes them from its front, and data that must outlive the next read, such as a forwarded body's piece, a queued write or a kept message, leaves it. It also gathers data from several places into one write. This crate provides those buffers above base-scheduler, whose read primitives and pool stay simple, so that base-http's bodies, its WebSocket codec, a future HTTP/2 framer and other protocols share one implementation and one set of rules for when data is shared and when it is copied.

In plain terms: a `StreamBuffer` is one contiguous region with a cursor, like Ruby's `IO::Buffer` with a slice as the cursor, or a socket buffer's linear area. Reads fill the room after the data, parsers read and change the data in place, and the front leaves as a `SharedBuffer`, shared when large and copied when small. A `BufferList` is the ordered list a writer fills and a vectored write sends in one transfer: shared buffers, and the writer's own data, written into a `StreamBuffer` of the list's own, anywhere among them.

This note describes the current implementation. The [buffer model](buffer-model.md), accepted on 2026-12-23, is the design it moves to, step by step, each step revising this note; it describes step 1, `BufferList` with the writer's own data as ranges anywhere, with the renames of `SharedBytes` to `SharedBuffer` and `SharedBytesList` to `BufferList`.

## Summary

- **Scheduler primitives stay unopinionated.** base-scheduler keeps `read_into(&mut [u8])`, owned reads into an `IoBufMut`, and its pool's leases and frozen views; it adds no buffer type or trait method. Buffer policy, when to share and when to copy, how to size and when to shrink, lives here.
- **One contiguous region.** A `StreamBuffer`'s data is always one slice, so a parser never handles data split across segments, and its room is always after its data. Data from several places is gathered by a `BufferList`, not by the stream buffer.
- **No copies of their own for large data, and bounded retention.** Reading into the buffer, parsing it and sending from it copy nothing. A piece taken out is shared when it is at least 512 bytes and half of its storage, and copied into a block of its own otherwise, so a piece kept alive keeps at most about twice its length of storage.
- **No atomic operation on the hot path.** Filling the room, reading the data and advancing perform no atomic operation once the storage exists, except one acquiring load when data empties while some of the storage is shared or lent. Sharing performs one atomic increment per piece.
- **Disjoint access.** No byte is written while anything else can read it: shared pieces lie before the data, lent room after it, and the buffer reaches the rest of its storage again only once nothing else holds it.
- **Owned-read safety.** A loan's room stays untouched by the buffer until the loan is restored or dropped, including after a read's future is abandoned and a backend keeps the loan until the kernel retires the operation.
- **Initialized memory.** Reads take `&mut [u8]`, so every byte offered to a read is initialized: a heap block is zeroed once, the first time each byte is offered, and a pool slot is initialized by its pool.
- **Order without cost.** A `BufferList` keeps the writer's own data where it is written, before, between and after shared buffers, as ranges of its own storage, so keeping a header before a shared payload, or a chunk's framing around one, costs no allocation, count or copy.
- **Unsafe code confined and checked.** The unsafe code is in `block.rs`, `shared_buffer.rs` and `stream_buffer.rs`, each operation's safety argued beside it, and the tests run under Miri with Stacked Borrows and Tree Borrows, the model check with many seeds.

## Design

### `StreamBuffer`

```rust
impl StreamBuffer {
    pub const READ_SIZE: usize = 16 * 1024;
    pub const fn new() -> Self;
    pub const fn with_read_size(read_size: usize) -> Self;
    pub fn with_pool(self, pool: HeapBufferPool) -> Self;
    pub fn read_size(&self) -> usize;
    pub fn set_read_size(&mut self, read_size: usize);

    pub fn spare(&mut self) -> &mut [u8];
    pub fn spare_up_to(&mut self, limit: usize) -> &mut [u8];
    pub fn filled(&mut self, n: usize);
    pub async fn read_from<E>(&mut self, limit: usize, read: impl AsyncFnOnce(&mut [u8]) -> Result<usize, E>) -> Result<usize, E>;
    pub fn try_read_from<E>(&mut self, limit: usize, read: impl FnOnce(&mut [u8]) -> Result<usize, E>) -> Result<usize, E>;
    pub fn extend(&mut self, bytes: &[u8]);
    pub fn adopt(&mut self, data: Vec<u8>);
    pub fn reserve(&mut self, room: usize);

    pub fn data(&self) -> &[u8];
    pub fn data_mut(&mut self) -> &mut [u8];
    pub fn advance(&mut self, n: usize);
    pub fn take_front(&mut self, n: usize) -> SharedBuffer;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn capacity(&self) -> usize;
    pub fn clear(&mut self);

    pub fn lend(&mut self) -> StreamBufferLoan;
    pub fn lend_up_to(&mut self, limit: usize) -> StreamBufferLoan;
    pub fn restore(&mut self, loan: StreamBufferLoan, n: usize);
    pub fn take_loan(&mut self) -> Option<(StreamBufferLoan, usize)>;
    pub fn lend_to(&mut self, target: &mut StreamBuffer);
    pub fn restore_from(&mut self, target: &mut StreamBuffer) -> bool;

    pub fn fence(&mut self, piece: Range<usize>) -> bool;
    pub fn fence_floor(&self) -> usize;
    pub fn share(&self, bytes: &[u8], before: usize) -> Option<SharedBuffer>;
}

impl From<Vec<u8>> for StreamBuffer;
impl From<StreamBufferLoan> for StreamBuffer;

```

- **Fields.** Thirteen: the storage, with a pool slot's size recorded when the slot is taken, its first byte's address, the cursor's `head`, `tail` and `end`, the end of the room last offered, `split`, before which bytes may be held by others, the initialized length, the read size, the room reserved, where the data started after the storage last emptied or moved it, the emptyings in a row that did not need grown storage, and the pool. The data is `head..tail` and the room `tail..end`, where `end` is the storage's capacity, or `tail` while a loan holds the room.
- **Sizing.** Two settings remain, each with a caller that needs it. The read size is the room a read is offered and the size the buffer returns to: a WebSocket session reads smaller frames than a bulk transfer. The room reserved, `reserve(n)`, is contiguous room after the data for a message whose length the owner knows, offered to reads and kept when the buffer shrinks, so a decoder that has read a frame's header gets the frame's whole payload in one region. A reservation replaces the previous one rather than adding to it, and lasts until the next reservation or `clear`. The reviewed buffer's retained room, a third setting for storage kept when shrinking, is gone: an owner that wants larger storage kept sets a larger read size. Its threshold for given data and its read limit are gone with given data and with the limit as a parameter.
- **Reading.** `spare_up_to(limit)` offers the read size or the room reserved, whichever is larger, at most `limit`, after making room; `filled(n)` marks what a read filled, checked against the room `spare_up_to` last offered, which any other change to the buffer withdraws, so a reader that reports more than it read never turns bytes it did not write, such as a pool slot's earlier tenant's, into data. `read_from(limit, read)` does both around one read, given as an async closure of the spare room, so any reader fits: `buffer.read_from(limit, async |spare| stream.read_into(spare, &cancellation).await)`. It is an async closure because the read's future borrows `spare`; a plain closure returning that future is not general over the slice's lifetime and does not compile. `try_read_from` does the same with a read that does not wait: `buffer.try_read_from(limit, |spare| stream.try_read_into(spare))`. A read's result is the buffer's once it returns, so progress wins over cancellation, and a dropped future marks nothing filled; the closure must transfer bytes only within the poll that returns them, so a completion-based reader uses a loan instead.
- **Taking.** `take_front(n)` returns up to `n` bytes from the front as a `SharedBuffer`. It shares a piece of at least a floor of 512 bytes and at least half of the storage's capacity, and copies any other piece into a heap block of its own length. Once data is shared, the buffer writes only after it.
- **Room.** When the room after the data is short, the buffer reuses its storage if nothing else holds it: a heap block moves its data to the front only when the data is no longer than the room before it, so that moving it costs no more than the room it frees and data accumulated in pieces, as a frame assembled across reads, moves a bounded number of times, and otherwise grows with the data where it is; an adopted vector, which cannot grow, moves its data to its front when the room then fits; with a pool lease whose split views remain, it moves the data to the start of the lease's range when the room fits there; and otherwise it moves the data to new storage. Storage that must grow grows to at least twice its capacity, and to at least the read size, so data accumulated without a reservation moves a logarithmic number of times, and the emptying rule returns it to the read size. A buffer's first storage holds what its first use asks for, a read's room up to its limit, a reservation or a copy, as a vector's would, so a buffer created for a 1 KiB message allocates 1 KiB, which malloc serves from its per-thread cache, where the whole read size would not be. Growing a heap block in place that cannot be represented or allocated panics with the buffer whole; moving to new storage that cannot be allocated aborts, as a vector's allocation does.
- **Emptying.** When the data empties, the buffer starts again at its storage's front once nothing else holds it, without an atomic operation for heap storage it alone holds or a pool lease from which nothing was split. Heap storage grown past twice the size it keeps, its read size or the room reserved, shrinks lazily: it is kept while it keeps being needed, and returned to that size once 16 emptyings in a row found no data reaching past twice that size since the previous one and the storage made no room meanwhile, or at once when it is larger than 4 MiB. A heap block is resized, and a vector, which is not, released; shared heap storage that shrinks is released, and its holders free it. Heap storage that must move because others hold it, as when a kept message took all of it, moves to storage as large as it was while it was needed, within the cap, so that a run of large messages kept one after another does not grow the storage again from the read size for each. `clear` drops the data and the room reserved, returns heap storage grown past twice the read size to the read size at once, since the owner is done with the data, and returns a pool slot to its pool: an owner that clears its buffer when it goes idle gives the memory back, while one that just stops reading keeps its storage, up to the 4 MiB cap, until the data next empties.
- **Over a loan.** `StreamBuffer::from(loan)` builds a buffer whose storage is another buffer's lent spare room, empty, offering reads all of it, so that an owner can hand a reader a whole `StreamBuffer`, or a body buffer built on one, that reaches only that room: `data_mut`, `advance`, `clear`, compaction and `take_front` work within it, a piece taken from it is copied rather than shared, room needed beyond it moves the buffer's own data to storage of its own, leaving the loan, and lending from it moves the data first, since a loan is not lent on. `take_loan` takes the loan back with the length of the data it holds from its start, for the lender to `restore` in place, or leaves the buffer as it is when its data is no longer there, for the lender to copy. A buffer dropped or leaked instead commits nothing; a leaked one keeps its loan, whose room the lender never writes.
- **Moving.** Making room may move the data to the front of its storage, to grown storage or to new storage. The buffer preserves the data's contents and order, never its address: a slice of the data is good until the buffer is next changed, and data that must stay where it is, unchanged, leaves the buffer as a `SharedBuffer`.
- **Adopting.** `adopt(vec)` adds a vector's bytes after the data, taking the vector itself as the storage, without a copy, when the buffer has no data, and copying its bytes otherwise; `From<Vec<u8>>` builds a buffer that way. The vector is kept behind an `Arc`, and written as a heap block is: through the address taken from it when it was given, without a reference to its bytes, after the ranges it shared or lent, which hold the `Arc` too, and reclaimed with `Arc::get_mut`, which acquires every other holder's release. Its spare capacity is room for reads; room it cannot hold, after compacting its data to the front, moves the data to a heap block, since a vector's allocation is not a block's. Storage the buffer held before is released.

### Storage

- **A counted heap block.** One allocation holding the bytes and then an 8-byte header: a 32-bit atomic count of holders, with no weak count, and the size in 8-byte units, so at most 32 GiB. The bytes keep the allocation's alignment, as a vector's do, and a block of a common size, such as a copied kilobyte, stays in the allocator's size class for that size. Uniqueness is one acquiring load, and so is dropping a handle the count shows alone: it frees the block without a decrement, since no other handle is left to share it or to be dropped meanwhile, and the load orders every earlier holder's accesses, released by their drops, before the deallocation; any other handle decrements with acquire-release ordering, and frees the block when it was the last after all. A block is reallocated as the vector of units it was made as, with every unit an element so reallocating keeps them, sized before the allocation is taken so that a failure leaves it whole. Sharing past `i32::MAX` holders aborts, as `Arc` does.
- **A pool slot.** With `with_pool`, the buffer takes a slot when one is free and large enough for the room, and the heap otherwise, without waiting. Sharing pooled data splits the lease with base-scheduler's `BufferLease::split_to`, up to the end of the piece, and the lease keeps writing after it in the same slot; once no view remains, `reclaim` gives the lease the whole slot again, which the buffer takes only with no data, since the bytes the views covered are then unspecified. The buffer takes one address from the lease, when it takes the slot, and derives every later access, its own and its loans', from it, so no later borrow of the lease invalidates an earlier pointer under either of Miri's aliasing models. The slot's size is recorded then too, so a buffer given another pool keeps its slot's bounds.
- **Writing a slot.** The buffer writes a pool slot only within its lease's range, as base-scheduler's pool requires: views split from the lease, its own and the pieces it shared, are never written. Data a loan of the slot leaves before the lease's range is held by a view while the loan is out, and, once the loan is restored in place, by the slot's joint claim, which the lease shares with the views split from it; either way it is outside the lease's range, so it is read in place, and moved to other storage before `data_mut` changes it.

### Loans

`lend` and `lend_up_to(limit)` lend the room after the data as an owned `StreamBufferLoan`, an `IoBufMut` for completion-based reads, and the buffer stops writing at its tail until the loan returns. A loan from a heap block holds a counted handle; a loan from a pool slot takes the lease, whose range starts at the room, and the buffer keeps its data in a view split from the lease's front. `restore(loan, n)` adds the first `n` bytes after the data, in place when the buffer has not moved on since lending, and by copy otherwise, as for a loan from another buffer; restoring after `clear` adds them as data too. Clearing a lent buffer releases its storage, so a pool slot returns once the loan is dropped. A loan outlives its buffer, and writing while lent moves the buffer's data to other storage.

### `SharedBuffer`

A window of bytes shared without copying: an owner, and the address and length beside it, so reading never asks the owner. Owners are a heap block, a pool slot held by a `FrozenBuffer` with the capacity of the storage it keeps alive, a vector or `Arc<[u8]>`, any owner behind an `Arc`, or a static slice. `SharedBuffer` converts from a `FrozenBuffer` or a `BufferSlice<FrozenBuffer>` without an allocation; since a frozen buffer does not tell the size of the slot behind it, such conversions count the frozen buffer's range as the storage, so retention is bounded relative to the view rather than the slot. It clones, slices with `range`, `split_to`, `advance` and `truncate`, is mutable with `as_mut_slice` while it is the only holder of a vector or heap block, takes a whole unshared vector back with `into_vec`, and is an `IoBuf`.

### `BufferList`

The ordered list a writer fills and a consumer sends: shared buffers, given without a copy, and the writer's own data, written into a `StreamBuffer` of the list's own, `own`, anywhere among them. Own data is only ever appended and only consumed from the front, so its ranges follow each other in `own`, and the list records them by length alone: the own data before the first shared buffer, `front`; the shared buffers after the first, each with the length of own data written before it, in a queue; and, implicitly, the own data after the last. The first shared buffer is kept inline, with `front` and the total length of the shared data, and the queue, with the length of the own data in it, behind a box allocated the first time a second shared buffer arrives and kept when the list is cleared, so the list is 240 bytes, no larger than base-http's `BodyBuffer` it replaces, a stream buffer and a `SharedBytesList`, 152 and 104 bytes, and a list of own data alone, of one shared buffer, or of a header and a shared payload, the shapes reads, bodies and fan-out leave, never reaches the queue. Keeping the order costs no allocation, count or copy in steady state, however own and shared data interleave.

- `give` adds a shared buffer after the data, or copies one of at most 1 KiB, or of the read size when that is smaller, `COPIED_GIVEN`, into `own` instead, since a segment of its own costs more to keep and to write than the copy; `give_part` gives a range of one, copying a small part from where it is; `push` adds one without a copy whatever its size, and keeps no empty one. `extend`, and `spare_up_to` with `filled`, write own data after the data.
- `data` is the front segment, `len` and `is_empty` cover all of it, and `segments`, `iter` and `IntoIterator for &BufferList` give every segment in order as `&[u8]`, own ranges included, through a `BufferListIter`, double-ended, exact-size and fused, with `count`, `front` and `fill_io_slices` over the same segments; `Debug` lists them.
- `advance(n)` drops data from the front across segments, own ranges included, and `take_front(limit)` takes the front segment out to keep, a shared buffer split when longer and copied when it is a small part of a heap block or pool slot more than twice its length, as before, with no floor, and a piece that is all of its block but the block's rounding to 8 bytes counted as all of it, so a small piece copied once moves through further lists without another copy, or own data shared or copied as `StreamBuffer::take_front` decides; `clear` drops everything, keeping `own` and the queue's room. The queue's memory follows the stream buffer's rule for grown storage. When the queue empties, by `clear`, `advance`, `take_front` or a gather, it keeps its memory if it has room for at most sixteen entries or that emptying held more than half of it. Past 4 MiB it returns to room for eight at once. Otherwise it returns, to room for the most entries any of them held, once sixteen emptyings in a row held no more than half of it. A list batching the same number of messages each round, written out at once or in parts, so allocates nothing once warm, nor one whose batches vary while one needing more than half the room comes at least every sixteen emptyings; one that held many once gives them back after sixteen smaller emptyings. The count is of emptyings, not rounds: a round that adds to the list after its queue emptied, as a writer adding messages during a write in parts does, empties it twice. Batches varying more widely, a large one rarely among many small, regrow the queue after each return, the price of bounding its memory, as a stream buffer regrows for a large message after small ones. A queue that never empties is not returned until it next does, and grows meanwhile only as its length requires. Both share the stream buffer's constants. Half rather than the stream buffer's twice its read size marks an emptying that needed the memory, since the queue has no read size and batches of more than eight messages are common: by that test, a batch whose queue doubled to hold it always counts as needing it.
- `data_mut` gathers everything into `own`, in order, copying the shared buffers among the own data, which stays in place when all of it comes before them; `own_mut` hands out `own`, after moving any own data before or between shared buffers into the list as shared buffers of their own, so that what is added there follows them, as base-http1's writer relies on when it swaps its head in to read a small body.
- `new`, `with_read_size`, `with_pool`, `Default`, `From<SharedBuffer>` and `From<Vec<u8>>`, holding either as one segment, and `Extend<SharedBuffer>` and `FromIterator<SharedBuffer>`, which push. It is an `IoBufSequence` for owned vectored writes: its own ranges lie in `own`'s storage, a heap block, pool slot, vector or loan whose bytes stay where they are when the list moves, and the list changes them only through `&mut self`. `buffer(index)` walks the segments from the front, since own ranges are recorded by length, so preparing every segment's vector costs the square of their count; owned vectored writes of a list are step 3's, which decides how own data is handed to owned I/O.

## Rationale

### A separate crate

Buffer policy has opinions, a share-or-copy rule, sizes and shrinking, that a scheduler's primitives should not impose on every backend and user. Placing the buffers in a crate above base-scheduler keeps the scheduler's interface to reads, owned buffers and pools, lets the buffers change on their own schedule, and still lets them use the scheduler's `IoBuf` traits and pool directly.

### A contiguous buffer and a list, not one type

The reviewed buffer fused both: own storage and queues of given segments before and after it, with rules to share the own data into a segment to keep order. That made every operation consider the queues, a branch on the hot path and an atomic operation when own data followed a given segment, and a parser still needed contiguous data. Separating them leaves the stream buffer a cursor over one region, which parsers want, and gives writers that gather data from several places a list, which is all a vectored write needs.

### Own data in the list, as ranges

Step 1 puts the writer's own data back in the list, which base-http's body buffer had held beside its list since 2026-12-14, without the fused type's costs: the stream buffer stays one region, which readers and parsers use alone, and the list records own data by length, so keeping order needs neither a count nor a split of `own` into a segment of its own. A counted segment split off the own data, as the buffer model first prototyped it, cost 35–57% more than one piece on hana, and own data kept only before the first given piece, on base-buffer 0.2's list, made the body buffer 264 bytes and took 3 allocations for the second large message batched into one buffer; ranges anywhere avoid both ([buffer model](buffer-model.md#order), step 1).

### Copying small pieces

A shared piece keeps its whole storage alive. A producer that reads a transport asks for the read size each time, so after sharing even a small piece it moves to new storage, and each small kept piece holds a whole block: sixteen 64-byte pieces in base-http's channel held 263,600 bytes for a 1,024-byte limit when every piece was shared, and 1,936 bytes when small pieces were copied. The floor keeps small pieces of small storage copied, where a copy costs little; the fraction bounds what a shared piece keeps alive to about twice its length.

### Loans on a contiguous buffer

On a contiguous buffer a loan is the reserved room after the data, so restoring in place adds the bytes the kernel wrote with no copy, and a completion-based reader keeps the same buffer as a readiness-based one.

### The lease split

Without splitting a lease, sharing pooled data meant freezing the whole lease, handing out views, and acquiring a new lease and copying any data not yet consumed, giving up the rest of the slot. With `split_to`, the buffer shares a piece and keeps reading into the same slot, as it does with a heap block.

## Measurements

The rule for taking pieces and the block's layout were set by measurement on the reviewed buffer, in base-scheduler's `buffers` branch, with base-http's bodies benchmark on hana, an Intel Xeon E3-1240 v6, five runs of each build alternating:

- **The rule.** Every rule that shares large pieces cost 8–18% less than base-http's previous frame for channel writes of 4 KiB to 16 KiB in those builds; sharing at least a quarter of the storage gained about 4% more at 4 KiB but kept 3.7 times the data alive, and sharing only whole storage lost 12% at 8 KiB with pooled storage. The floor, from none to 4 KiB, made no difference with 16 KiB storage.
- **The header.** A 16-byte header pushed a copied kilobyte to 1,040 bytes, past glibc's 1,032-byte per-thread cache, and cost 10%; with 8 bytes after the bytes, the cost matched the previous frame, and forwarding a `Content-Length` body measured −2.4% against +3.6% with a 16-byte header before the bytes.

Step 1's measurements, on the same host, against base-http 0.5:

- **`BufferList`.** Measured on hana on 2026-12-24 with base-http's WebSocket and bodies benchmarks, the buffer model's step 1 against base-http 0.5 and its held branch, five runs alternating in aligned and default builds, recorded in base-http's `benchmarks/websocket/results/buffer-list-20261224`. The list is 240 bytes. Fan-out of a header written for each connection before a shared payload of 2,049 bytes to 1 MiB cost 7–34% less than the previous one-piece path, with no allocation; a reused list batching large messages, or with own data after or between shared pieces, allocates nothing once warm, as `tests/allocations.rs` checks for batches of the same size, and of the varying patterns it tests, written out at once or in parts. Small gathered sends with their storage at eight places in memory were within 6% of base-http 0.5, slower and apart at 43 of 144 placement cases; at the benchmark's own placement, 125 bytes cost 5–25% more in three of its five modes, and precise samples locate that on the payload's copy into the list's own storage, which there starts 14 bytes before a 4 KiB page boundary, so that its first store crosses the page: inferred from the addresses and a shifted control, not isolated. The user accepted the small-send target as met on 2026-12-24. Aligning the list or every block to 64 bytes moved the storage off that placement, at up to 7% more than base-http 0.5 elsewhere, though aligned blocks were 12–14% faster to 16 connections in the aligned build; neither is proposed for this step, and page-aligning heap blocks is a question for the buffer model's step 3.

## Decisions

### Scheduler primitives stay unopinionated

Decided by the user on 2026-12-14: base-scheduler keeps its read primitives, `read_into(&mut [u8])` returning 0 at the end with the slice's length as the limit, `read_owned` into an `IoBufMut`, and its pool's leases and frozen views, with no new trait method; buffer policy moves out of it. The reviewed buffer, base-scheduler pull request #167, stays open as the reference implementation and does not merge.

### A separate crate, `base-buffer`

Decided by the user on 2026-12-14: the buffers are a new crate above base-scheduler, which it depends on, rather than part of base-scheduler's root crate, as decided on 2026-12-13 for the reviewed buffer.

### A contiguous stream buffer and a list of shared bytes

Decided by the user on 2026-12-14: `StreamBuffer` is one contiguous region with a cursor, with no given segments, queues or settling, and `SharedBytesList` gathers shared bytes for vectored writes; the reviewed buffer's one fused type, with segments in order before and after its own data, is replaced.

### `SharedBytes` here

Decided by the user on 2026-12-14: `SharedBytes` lives in this crate, with the same owners and operations as reviewed, converting from the scheduler's frozen views without an allocation.

### Loans now

Decided by the user on 2026-12-14: `lend`, `lend_up_to` and `restore` ship now; on a contiguous buffer a loan is the reserved room after the data.

### Names

Decided by the user on 2026-12-13: `StreamBuffer`, `SharedBytes` and `StreamBufferLoan`, with `SharedBytesList` for the list. By the [buffer model](buffer-model.md#names)'s decision of 2026-12-23, step 1 renames `SharedBytes` to `SharedBuffer` and replaces `SharedBytesList` with `BufferList`, which holds own data too, and `SharedBytesListIter` with `BufferListIter`; `StreamBuffer` and `StreamBufferLoan` keep their names until step 3.

### `BufferList` with own data as ranges anywhere

Decided by the user on 2026-12-23 and 2026-12-24, as the buffer model's step 1: `BufferList` holds shared buffers with the writer's own data as ranges of its own storage anywhere in the order, and takes base-http's `BodyBuffer`'s place in its body traits, with `BodyBuffer`'s constructors and methods, `give_part` public, and the 1 KiB copy rule, `COPIED_GIVEN`, beside the 512-byte sharing floor; `SharedBytesList`'s `push`, `count`, `front`, `iter`, `fill_io_slices`, `Extend`, `FromIterator` and `IntoIterator` stay, `count`, `front` and `iter` covering every segment, own ranges included, and `front` and `iter` giving each as `&[u8]`. `BodyBuffer` is removed, not aliased. The list is not `Clone`, as `BodyBuffer` was not and `StreamBuffer` is not; cloning a list would copy its own data.

### `fence` without `prefix`, returning whether it fenced

Decided by the user on 2026-12-24 for removal, with the return decided on the merits in step 1: `fence(piece)` takes no prefix, which nothing passes once base-http's WebSocket header machinery goes, and returns `bool`, whether it fenced the piece. That is the information the old `Option<usize>` carried beyond the prefix's count: a reader that fenced a piece learns at once whether `share` will share it, and may copy it then without asking `share`, and a reader that does not care ignores it, as the WebSocket decoder does. Returning nothing would drop that for no saving, since the flag is already computed. `share(bytes, before)` keeps its `before`, as the buffer model carries `share` over unchanged: with no prefix written, it still shares a range that starts in the data before a fenced piece, which fencing leaves unwritten too, though base-http's decoder now passes 0.

### The lease split, in base-scheduler

Decided by the user on 2026-12-14, replacing the same day's decision to defer it pending measurement: base-scheduler adds `BufferLease::split_to`, `is_unique` and `reclaim` as inherent methods, a patch release, 0.6.8, and pooled storage here uses them rather than freezing a lease and acquiring another.

### The pooled interface

Decided by the user on 2026-12-13 and kept: a buffer takes a pool as `with_pool(HeapBufferPool)`, falling back to the heap without waiting. Buffers the kernel chooses, as io_uring's multishot receive with a provided buffer ring does, arrive as `SharedBytes` through a list without a copy; a separate abstraction for sources of blocks is added when a second storage kind exists, such as io_uring registered memory, and `with_pool` then accepts any source.

### Copying small pieces

Decided by the user on 2026-12-13 and kept: own data is shared when the piece is at least 512 bytes and half of its storage and copied otherwise, by private constants set by measurement; pieces of storage in a list are shared when at least half of it, with no floor, a piece that is all of its block but the rounding counting as all of it.

### Initialized memory

Decided by the user on 2026-12-14: storage offered to reads is initialized, since reads take `&mut [u8]`; a heap block is zeroed once per allocation, as each byte is first offered, and pool slots are initialized by the pool.

### Reading through a closure

Decided by the user on 2026-12-14: `read_from(limit, read)` takes the read as an async closure given the spare room, named `spare`, and `try_read_from` a closure that does not wait, rather than a reader type. base-endpoint's `ReadableStream` is the natural reader, but depending on base-endpoint would make every user of buffers depend on endpoints, including base-http's core crate, which does not today, and would keep endpoints from using buffers; a trait of this crate's own could not be implemented for base-endpoint's streams here. A closure fits any reader and keeps the future `Send` whenever the reader's is.

### Lazy shrinking

Decided by the user on 2026-12-15, noting that shrinking is largely unnecessary with virtual memory but that shrinking lazily makes sense: an emptied buffer keeps its grown storage while it keeps being needed, and shrinks only after it has stayed small for a while, with a cap, by an internal rule. A WebSocket decoder reading one 1 MiB message after another had returned its storage to its read size after each and grown it again for the next, which, with glibc mapping each large block afresh, made it 2.7 times as slow as keeping an assembly buffer.

### Adopting a vector

Decided by the user on 2026-12-15: a buffer can take an owned `Vec<u8>` as its storage without copying when it has no data, so that a WebSocket decoder pushed each received chunk owned reads it in place, as it did before its input became a buffer, and copies only when earlier input is unread.

### The shrinking rule's values

Decided by the user on 2026-12-16, as proposed the day before: storage is kept until 16 emptyings in a row have not needed it, and storage larger than 4 MiB is returned at once, by internal constants. Sixteen emptyings let a few small messages pass between large ones without losing the storage, and still return it soon once an owner settles on small messages; the measure is how far the data reached since the previous emptying, and any room made, which costs one comparison when the data empties, out of line, and nothing on the read path. The 4 MiB cap keeps repeated messages of up to about 2 MiB, whose storage doubles past them, without regrowth, while bounding what an idle owner keeps: an owner that stops reading keeps its storage until the cap applies at its next emptying. Both are private constants and can change in any release.

### `adopt` and `From<Vec<u8>>`

Decided by the user on 2026-12-16, as proposed the day before: a vector is taken with `adopt(&mut self, Vec<u8>)`, which copies when the buffer has data, and `From<Vec<u8>>`. A protocol decoder is fed only through its input buffer, with this crate's methods, so that copying is explicit in the method: `read_from` or `spare_up_to` and `filled` for reads, `extend` for borrowed bytes, and `adopt` for an owned vector. One method serves a decoder whatever its state, never losing order, and its name says the vector is taken rather than copied; `From` matches `SharedBytes::from(Vec<u8>)`. The `Arc` it allocates, a few dozen bytes, lets a large message the decoder keeps be shared from the vector as from a block.

### Compacting no more than is freed

Decided by the user on 2026-12-16, for the release then planned as 0.1.1, which is 0.2: a heap block moves its data to the front of its storage only when the data is no longer than the room before it, and grows otherwise. A WebSocket decoder assembling a 1 MiB frame from sixteen 64 KiB pieces had moved it to the front each time it ran out of room, up to a megabyte at a time, costing 16% more than a decoder copying the frame once; moving at most what is freed bounds the copying to the data's length overall, as a deque's growth does, at the cost of storage of up to about four times the data while it accumulates, since a block that grows doubles its capacity and the room before the data, as long as the data, is kept. A pool lease still compacts within its slot, which cannot grow.

### Clearing returns grown storage

Decided by the user on 2026-12-17, after review: `clear` returns heap storage grown past twice the read size to the read size at once, since the owner is done with the current data, while lazy shrinking still applies as the data empties during use. An owner that clears when it goes idle gives the memory back; one that just stops reading keeps its storage, up to the 4 MiB cap.

### An appender for feeding (superseded)

Superseded on 2026-12-17 by [freezing checked data](#freezing-checked-data): the appender is removed before release. Decided by the user earlier on 2026-12-17, after a review found that a WebSocket decoder handing out its `&mut StreamBuffer` let safe code change text it had checked and would offer as `&str` without checking again: `StreamBuffer::appender` borrows the buffer as a `StreamBufferAppender<'a>`, which offers only additions, `spare_up_to` and `filled`, `read_from` and `try_read_from`, `extend`, `adopt`, and `lend` and `restore`, with read-only queries for feeding, its length, read size and capacity. Nothing that changes or consumes data, `data_mut`, `advance`, `take_front`, `clear` or the buffer itself, is reachable through it, which compile-fail doctests check. Every base-buffer protocol decoder exposes its input this way, so each is fed alike.

### Unwind safety

Decided on 2026-12-17, after review found that base-http's types holding these buffers, such as the WebSocket decoder, lose `UnwindSafe` and `RefUnwindSafe` when they move to them: 0.1.0 never had the traits for `StreamBuffer`, `SharedBytes` or `SharedBytesList`, and 0.2 implements both for `StreamBuffer`, `StreamBufferLoan` and `SharedBytes`, so `SharedBytesList` has them through them. The automatic traits are missing only through types whose interior mutability the crate never reaches across a panic: a pool slot's bytes are cells so that slots can be written separately, and the pool changes a slot's ownership in single atomic operations; a foreign owner of shared bytes is never called after the bytes' address is taken, only dropped. The buffer checks what it is given before changing anything, leaves a block that cannot grow whole, and marks nothing filled when a reader's closure panics. A test checks the traits.

### Bounded retention for adopted vectors

Fixed on 2026-12-17, after review: bytes a stream buffer shares from a vector it adopted as its storage are owned as adopted storage, distinct from a vector given as data, and count the vector's capacity as the storage they keep alive, so that a small piece of them taken from a list is copied rather than kept as a view, as for a heap block. A vector given as data, through `SharedBytes::from`, is still all data, and its pieces are shared whatever their size and its spare capacity, as a channel and an HTTP/2 writer rely on.

### Freezing checked data

Decided by the user on 2026-12-17, after a second review found that the appender did not suffice, since a WebSocket session reading a body into the decoder's input hands the body the whole buffer, and in place of the appender: a decoder that checks data as it arrives takes what it checked out of its buffer as `SharedBytes` in the same call, so that the check holds whatever is done with the buffer afterwards, and the guarantee rests on the buffer's rule that shared bytes are never written again rather than on what is reachable through a borrow. `StreamBufferAppender` and `StreamBuffer::appender` are removed before release, and a decoder hands out its input as `&mut StreamBuffer`.

Superseded by the user on 2026-12-18: safety comes from types and borrows the compiler checks, never from work at run time on hot paths, so the WebSocket decoder checks text in the call that offers it and freezes nothing, and the additions that served freezing are removed before release, below.

### A buffer over a loan

Decided by the user on 2026-12-18, for base-http's WebSocket decoder, whose input becomes append-only by type: a session lends a body only the decoder's spare room, as a `StreamBuffer` built over a `StreamBufferLoan` of it, so that nothing the body does with its buffer reaches the decoder's data, and commits what was read by restoring the loan after the read; a read dropped or leaked commits nothing by construction. Proposed, and taken: `From<StreamBufferLoan> for StreamBuffer` and `StreamBuffer::take_loan`, the minimal pair, rather than a buffer type of its own, so that base-http's `BodyBuffer`, which holds a `StreamBuffer`, needs no change. Growth beyond the loan moves only the buffer's own data, and the decoder reserves room for a frame in progress before lending, so a read rarely needs it. Measured, building, lending and restoring cost about 250 instructions a read, two atomic operations among them, for the loan's share of the storage, which keeps a leaked loan's room alive.

### Lending to one buffer again

Decided by the user on 2026-12-20, to remove what a WebSocket session's read paid for lending: building a buffer over each loan and taking it back cost about 250 instructions a read, in a dozen small pieces, struct moves, drops and matches, rather than in the count. `lend_to(&mut target)` lends the room as `target`'s storage in place, as `*target = StreamBuffer::from(self.lend())` would, dropping what `target` held, and `restore_from(&mut target)` takes the loan back and commits what `target` holds from its start, as `take_loan` and `restore` would, in place when the loan is the buffer's room still and copied otherwise, leaving `target` empty without storage; it refuses, leaving both as they are, a `target` holding no loan or its data elsewhere than the loan's start. An owner that lends to the same buffer for every read builds none. The loan is counted and owned as before, so whatever a reader does with `target`, swapping, stashing or keeping it, keeps the storage alive and commits nothing in place. Measured in base-http's WebSocket session, a read costs about 280 instructions fewer, and every message spanning reads costs as much as before the decoder's input was append-only, or less.

### Sharing data handed out by reference

Decided by the user on 2026-12-21, for base-http's WebSocket decoder, whose messages are kept with one call, `Message::into_owned`, made where only a shared borrow of the decoder, and so of its input, is held, inside a closure or after a decode: the input must share a large message where it lies, never writing it again, from that shared borrow. `fence(&mut self, piece)`, `fence(&mut self, piece, prefix)` until step 1, does the part that needs the buffer itself, when a reader finds something it hands out by reference: when the piece is large enough to share, as `take_front` shares a piece, at least 512 bytes and half of the storage, in heap storage, it moves `split`, the mark before which bytes may be held by others, past the piece, so the buffer writes none of it, or of the data before it, again until the storage is reclaimed, which needs nothing else to hold it; it returns whether it fenced the piece, and until step 1 returned how much of the prefix it wrote, as below, or `None` when it fenced nothing; a cheap test decides most pieces inline. `share(&self, bytes, before)` then shares any bytes before the fence's end, a fenced piece, any part of one, or data before one, with the `before` bytes before them, an atomic increment of the storage's count, and returns `None` for anything else, for the caller to copy, and `fence_floor` gives the length below which no piece is fenced, so that a reader can tell which pieces it need not fence at all. It is a bound, not the exact length: in storage it does not fence, a pool slot's or a loan's, `fence` fences nothing however long, and the floor says the same as for heap storage, since telling the kinds of storage apart cost the decoder about 10 instructions for every message of 512 bytes or more, 3% of a 1 KiB text message, measured on 2026-12-21. Sharing from a shared borrow is sound because the only writes before `split` follow reclaiming, which a share prevents, and a share made before any is counted; `share_front`, behind `take_front`, now never lowers `split` below a fence. `SharedBytes::copy_from_slice`, `SharedBuffer`'s from step 1, returns, to copy what is not shared in one block of the crate's own. Pool slots and loans are not fenced, so their pieces are copied when kept.

Review on 2026-12-21 found two ways safe code could reach freed memory, both fixed before release. A loan was taken back in place when its address was right after the data, in storage of the same kind; a full vector's end can be the start of another vector's allocation, so a loan of that one was taken as the full vector's room. A loan is now taken back in place only when it lies within the storage, lent from the same block or vector, which no other storage's can. And `restore_from` left the buffer it took a loan from pointing at the loan while it copied it, so that a copy panicking, as storage failing to grow does, left that buffer reaching freed memory; it is now emptied first.

### A prefix fenced with a piece (superseded)

Superseded in step 1 by [`fence` without `prefix`](#fence-without-prefix-returning-whether-it-fenced): with the writer's own data kept before a shared payload in base-http's `BufferList`, the WebSocket header machinery that wrote the header before a fenced message goes, and the prefix with it. Decided on 2026-12-21, with the user's decision that day that the WebSocket decoder's kept messages, assembled from fragments too, are sent to many connections as one piece, header and payload, without a copy or an allocation for each. `fence(piece, prefix)` writes `prefix` right before the piece and fences it with it, when the bytes it goes in are the buffer's alone: the data before the piece, which is the owner's, or bytes before the data that were consumed, which are at or after `split`, so nothing else holds them, and were initialized as data. It returns how much of the prefix it wrote, all or none, or `None` when it fenced nothing, and writes nothing then. `share(bytes, before)` shares a fenced piece with the `before` bytes right before it, so a reader shares header and payload as one; it checks that every byte lies before `split` in the buffer's own heap storage, as for any slice, and so is sound for any slice and any count, which it declines when they are not. The decoder's fast path for fragmented messages leaves a message's first fragment where it arrived and consumes its header rather than moving the payload over it, so that the input keeps those bytes before the message.

### Not taken: a fenced token

Measured on 2026-12-21, at the user's request, as a way to share by type rather than by a run-time check (branch `fenced-token`). `fence(&mut self, piece, prefix)` returns `Fenced<'_>`, which only the buffer makes, its fields private, holding the buffer borrowed with the piece's place in the storage, how many bytes before it were fenced with it, and its length; `Fenced::share` shares it without a check, since the buffer cannot change, be dropped, or reclaim its storage while it is borrowed, and the token names the buffer it came from, so it is never used with another. `fenced(&self, bytes, before)` makes the check `share` makes and returns the token, for a reader that hands the piece out from a later shared borrow, as the WebSocket decoder's `message()` does after `decode_message`: a token borrowing a buffer cannot be kept in the struct that owns the buffer. `fence_floor` stays, for a reader that must know without fencing which pieces it never fences. The check costs one or two instructions, and the token, 32 bytes beside the slice the reader hands out, made the decoder's borrowed message 24 bytes larger and reading it 46% slower, so `share` stays.

### Not taken: lending without a counted share

Decided by the user on 2026-12-20, to be adopted only if it removed most of a WebSocket session's per-read cost at 4 KiB reads, and not taken: measured on hana, a `lend_pinned_up_to` lending the room without a counted handle cost the same as `lend`, within 2.4% either way and 14 instructions a read fewer of about 165 over the previous round's swap of the whole input, since the two atomic operations are not what a read's loan costs; building the body buffer over the loan, taking it back and restoring it are. It was sound by the buffer's own state rather than a contract: the buffer, marked lent, never reclaimed the room and leaked rather than freed its storage when moving, releasing or dropped, until that loan was restored in place, so no safe caller could free storage a loan still reached, at the cost of leaking storage whose loan was dropped, kept or restored elsewhere. Reverted before release.

### Not taken: one comparison for the fence

Measured on 2026-12-18, for the user's decision that day to make `data_mut` test one comparison rather than `split` and the storage's kind if measurement confirmed the gain: at best, with the second test removed outright, 2 instructions of 161 for a WebSocket message of 16 bytes, 1.2%, before the cost of keeping a fence field in step wherever sharing, lending and restoring change it. Not taken.

### Withdrawn: `share_front`, `room`, `SharedBytes::try_join` and `SharedBytes::copy_from_slice`

Withdrawn on 2026-12-18, unreleased, when the user removed freezing from the WebSocket decoder, their one user: nothing needs them, so 0.2 does not add them, but for `SharedBytes::copy_from_slice`, which returned on 2026-12-21 with sharing fenced data, above, to copy what is kept and not shared. As proposed on 2026-12-17, for 0.1.1, to freeze checked data: should the buffer offer `share_front(n)`, which takes the front shared whatever its length, and `SharedBytes::try_join(next)`, which joins the next piece onto one it directly follows in the same storage, without a copy, giving it back otherwise, `room()`, the room after the data that reads can fill without the data moving, and `SharedBytes::copy_from_slice(bytes)`, which copies into a heap block of its own in one allocation, as `take_front` copies a small piece? Recommended: yes, all four public. A decoder is in another crate, so neither can be internal; `take_front` copies a piece under 512 bytes, which for text of a few bytes, checked and frozen per message, would cost an allocation each, and without joining, a message whose fragments are frozen one after another would need an assembly copy even where they lie next to each other. Joining is limited to owners whose identity can be checked, a heap block, a vector or an `Arc<[u8]>`; pool slots, static bytes and foreign owners never join, since storage that merely lies next to theirs cannot be told apart, and their pieces take the copy instead. A frozen piece keeps the storage from being reused in place, so a read needing more room than follows the data moves the data to new storage, an allocation, after which the next piece cannot join; asking `room` first, the owner copies what it froze instead, without an allocation, and leaves the storage to be reused. A decoder keeping a small frozen piece long copies it, so that it does not keep the storage alive, and without `copy_from_slice` could copy only through `From<Vec<u8>>` or `From<Box<[u8]>>`, two allocations rather than one.

### Possible: completing a unit from an owned vector

Noted by the user on 2026-12-16 as a possible later feature, not now: for transports that only produce owned chunks, a buffer could copy from a vector only what completes the unit its owner is parsing, such as a frame spanning two chunks, and adopt the rest of the vector once its data empties, rather than copying the whole vector after unread data. It would hold the pending vector beside its storage, and every other way of adding data would first have to copy it.

### Two sizing settings (proposed)

Proposed on 2026-12-14: the read size and the room reserved are the only settings, and the reviewed buffer's retained room is dropped, since a larger read size keeps larger storage just as well. Recommended.

### Future directions

Recorded on 2026-12-21, as the user's direction for base-http, not changes now. Its ideal pipeline allocates buffers before the server loop, in a pool, hands one buffer from layer to layer, lets a message kept for fan-out own its buffer, and returns the buffer to the pool at the end. Here the gap is that sharing and pooling do not combine. Only heap storage is shared without a copy, since `share` and `take_front`'s sharing decline pool slots, so a piece kept from pooled storage is copied, and shared heap storage goes back to the allocator, never to a pool, when its last holder drops it. The direction: a pooled block whose last holder returns it to its pool, building on base-scheduler's `BufferLease` (`split_to`, `is_unique`, `reclaim`). The interfaces would not change: `StreamBuffer`, `fence`, `share` and `SharedBytes` stay as they are, and only where shared storage comes from and where it goes changes underneath them. base-http's own note is in its body frames design.

## Open questions

- **Changing data after a pooled completion read.** A completion read into a pool slot's loan, taken while the buffer held data, leaves that data below the lease's range once the loan is restored in place, so the next `data_mut` copies all of the data to other storage. A WebSocket decoder that reads frames with owned reads and unmasks them in place would pay that copy whenever a frame's start arrived in an earlier read. Measure it when the decoder reads through loans; restoring by copy when data precedes the loan, or lending only from an empty buffer, are the alternatives.

## Compatibility

base-scheduler's types are part of this crate's public interface: `with_pool` takes a `HeapBufferPool`, `SharedBuffer` is an `IoBuf` and `BufferList` an `IoBufSequence`, and pooled storage is a `BufferLease`'s. A base-scheduler release that changes them, a minor release before 1.0, therefore requires a minor release of this crate. `with_pool` takes base-scheduler's pool alone; accepting any source of blocks later, such as a trait for other pools, will change its signature and so be a breaking release.

## Release order

The crate requires base-scheduler 0.7, whose buffer types it uses and exposes, published on crates.io, and its lockfile resolves against it; it moved from 0.6.8, which added the lease split, on 2026-12-20, when 0.7.0 was published. base-http depends on this crate, so this crate is released before base-http's body buffers. The next release, planned as 0.1.1, is 0.2, decided by the user on 2026-12-17, as it moves to base-scheduler 0.7 in the coordinated naming round, and base-http's dependency moves with it. It adds lazy shrinking, adopting vectors, buffers over loans with `From<StreamBufferLoan>` and `take_loan`, and lent to again with `lend_to` and `restore_from`, sharing fenced data with `fence`, `fence_floor` and `share`, `SharedBytes::copy_from_slice`, and the unwind-safety traits, and removes nothing released, and is released before base-http's WebSocket decoder, which uses `adopt` and buffers over loans. Step 1 is breaking, the renames, `BufferList` in `SharedBytesList`'s place and `fence` without `prefix`, so it is a minor release before 1.0, released before base-http's release that names `BufferList` in its body traits; when is the user's decision.

## History

The first stream buffer was base-scheduler's `Buffer`, on 2026-12-13, which hands its data out as shared bytes and lends its room; base-http's body frames were built on it. Review that day renamed it `StreamBuffer`, `SharedBytes` and `StreamBufferLoan`, moved its storage to counted heap blocks and jointly claimed pool slots, added the copy-or-share rule, and measured it. A second round made given data follow own data without sharing it, which brought 64 KiB responses given to base-http's writer level with the previous frame, and fixed a use-after-free while unwinding a failed growth. A third round made small pieces copied once move on without another copy. On 2026-12-14 the user moved buffers out of the scheduler, into this crate, with a contiguous buffer and a list instead of the fused type, and added the lease split to base-scheduler. On 2026-12-24, step 1 of the buffer model moved base-http's body buffer into the crate as `BufferList`, the list now holding the writer's own data as ranges, and renamed `SharedBytes` to `SharedBuffer`.

## Scope

`StreamBuffer`, `StreamBufferLoan`, `SharedBuffer` and `BufferList`, their storage, their tests, and this note. base-http's bodies on them are in base-http's body frames design.

## Validation

- `src/stream_buffer/tests.rs` covers lazy shrinking, keeping storage while large data keeps coming and returning it after small data, at once past the cap, and releasing shared storage that shrinks; adopted vectors taken without a copy, copied after data, compacted within, moved to a block, shared, lent, reclaimed and released, and adopting over a pool slot and a lent one; reading and emptying, the room offered, `filled` refusing more than was offered, logarithmic growth, sharing and copying, sharing within storage with room, compaction and growth, growth too large panicking with the buffer whole, shrinking and releasing, heap loans restored in place, by copy, after `clear` and after the buffer is dropped, pooled storage sharing into its slot and reclaiming it, compacting within the lease's range, keeping a slot's size when the pool changes, falling back to the heap, pooled loans, moving data outside the lease's range before changing it, releasing a lent slot on `clear`, reading through closures, buffers over loans and lent to again in place, from heap, pool and vector storage, and copied when stale, foreign or after the storage moved, fencing and sharing fenced data, and declining foreign slices, slices outside the storage and pool slots, and a seeded model check of random reads, takes, advances, loans, restores, in-place changes, clears and reservations against a plain vector, with heap and pooled storage.
- `tests/shared_buffer.rs` covers every owner, ranges, mutability, comparison, hashing, threads and pool views; `tests/buffer_list.rs` order, advancing, slices and sequences, and sharing or copying when taking, own data before, between and after shared buffers, `own_mut` moving it and a swap as base-http1's writer makes, gathering with `data_mut`, the copy rule, and a seeded model check of every way of adding and consuming against a plain vector, iterated from both ends; `tests/allocations.rs` counts with an allocator that a reused list allocates nothing for a header before a shared payload, several batched, or chunk framing and trailers around and after shared pieces, and asserts the list is no larger than 256 bytes; `tests/retention.rs` counts with an allocator what small pieces keep alive, as one test, so nothing else in the binary allocates while it counts; `tests/adjacent.rs` places a full vector right before another's storage with an allocator, and checks that a loan of the other is copied, never taken in place; `tests/failed_growth.rs` refuses to grow storage with an allocator, and checks that a loan copied when growth fails leaves its buffer empty.
- Run `cargo test`, and under Miri with Stacked Borrows and with `-Zmiri-tree-borrows`, each in its own target directory, `cargo miri test`, and the model check with several values of `MIRI_SEED`, which reaches the program only with `-Zmiri-env-forward=MIRI_SEED` in `MIRIFLAGS`. CI runs both models as parallel jobs with seeds 1 to 3. Coverage stays at 100% of regions, and clippy and rustdoc pass with warnings denied.
