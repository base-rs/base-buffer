# Buffer model

Proposed on 2026-12-22 and accepted by the user on 2026-12-23, with three decisions added on 2026-12-24 and step 2's on 2026-12-25. It defines the high-level buffering interfaces that allow the best implementation, even where today's internals compromise, so that later kernel and driver work stays beneath them and protocols do not change when it lands. The [buffers design](buffers.md) describes the current implementation, which changes step by step, in the [order](#order) below, as this design is implemented; each step revises that note to match. base-http 0.5, released on 2026-12-23 on base-buffer 0.2's names with #130's machinery and `BodyBuffer` as they were, comes before it; each step begins once its performance targets are agreed with the user.

In plain terms: a buffer is an onion. A segment is a block of storage with a window of data in it and room on both sides. Sending, each layer wraps the payload in its framing by growing the window outward into that room, a header before and a trailer after, as Linux's `skb_push` and `skb_put` do and DPDK's mbuf headroom allows. Receiving, each layer peels its framing by shrinking the window inward. Where a layer cannot write in place, because the payload is shared with other connections or lies in a file's pages, it puts a segment of its own beside the payload in an ordered list, and the list goes out in one vectored or scatter-gather write. A protocol asks for "a segment for n payload bytes", and the layers below have already said how much room they need, so the segment it gets has room for all of them.

## Summary

- **Two fast paths and a slow path.** Headroom: the payload is produced straight into a transport-provided segment, and each layer frames it in place. Scatter-gather: a payload that already exists goes out as a small header segment followed by a reference to the payload. Slow path: slices are copied into one buffer and copied again into the network buffer. The interfaces make the fast paths possible; they do not require them.
- **One segment type for both directions.** `OwnedBuffer` is a unique, writable window over stable storage, with headroom and tailroom; `SharedBuffer` is a refcounted, immutable window that can be narrowed but never written; `BufferList` is an ordered list of segments: shared segments with the writer's own data as ranges of its storage, or, handed up by a transport, received segments, which are owned. Writing grows a window outward; reading shrinks it inward.
- **The list is the I/O vector with ownership,** on both sides. Writing, a layer adds a segment for what it cannot write in place. Reading, the transport hands up segments as they arrive, and a protocol unit is a window across one or more of them. Measured on hana: a writer's own data in front of a shared segment costs one piece's price as a range of the writer's storage, and 35–57% more as a counted owned segment, so a writer's own data becomes an owned segment only for owned I/O. `BodyBuffer` moves into base-buffer as `BufferList`, which base-http's body traits name directly.
- **Copies where they are the right tool.** A layer that transforms every byte, encryption, decryption, compression, writes into a new segment at almost no extra cost. Zero copy matters for layers that move bytes unchanged: framing, forwarding, fan-out.
- **Contiguity is not bought with copies.** Incremental parsers take data a segment at a time; "make the next n bytes contiguous" is a fallback for small fixed headers, and copies only across a segment boundary.
- **Room is declared from below.** Each layer adds its headroom and tailroom to what the layers beneath it need, as Linux sums `LL_RESERVED_SPACE`, and the provider of segments, heap, pool, io_uring registered memory or a driver's DMA buffers, hands out segments with that room.
- **Scarcity is part of the share-or-copy rule.** Keeping a segment of scarce storage, such as a driver's receive buffer, pins it; such storage is copied out when kept, abundant storage shared.
- **Borrowed views and owned segments both exist,** and neither costs the other: a borrowed view stays `Copy` with no destructor.
- **The same buffers go all the way down.** The types are primitives that base-scheduler and base-kernel expose, so a driver's transmit buffer is an `OwnedBuffer` the protocol writes into, and a received frame is handed up as one, with no conversion at any boundary. base-buffer becomes the bottom crate, `no_std` with `alloc`, holding the types and the owned-I/O traits, which base-scheduler, base-kernel and base-http all depend on.
- **Owned I/O needs stable storage.** A segment handed to a completion-based operation must keep its bytes where they are when its handle moves, so no segment type holds bytes inline.

## Requirement

### The best implementation, from the OS up

The goal for a payload of n bytes is that each byte is written once, where it is produced, and read once, by the device, with every layer's framing added around it. Three paths reach the wire, in order of preference:

1. **Headroom.** The transport hands out a segment with room reserved before and after the window. The payload is produced straight into it, by a serializer, a read from a file, or decryption; each layer then prepends its header into the headroom and appends its trailer into the tailroom, in place, and the segment goes to the device as one descriptor. This is Linux's socket buffer, reserved with `skb_reserve` and grown with `skb_push` and `skb_put`, and DPDK's mbuf with its 128-byte default headroom. base-kernel's `Transmitter::send(write)` approximates it: the driver hands the writer a 2 KiB DMA buffer with the virtio-net header, 12 bytes, or 10 on a legacy device without mergeable buffers, already reserved before it, and TCP's writer writes the Ethernet, IP and TCP headers and the payload after that. What it lacks is the payload produced there: on virtio-net and gVNIC's GQI queues TCP copies it in from its send queue, and on gVNIC's DQO queues the device reads it from the send queue's chunks where they are, after the headers written into the buffer, but for the payloads DQO still copies ([below](#base-kernel-today)).
2. **Scatter-gather.** The payload already exists elsewhere: one message fanned out to many connections, a cached response, file pages. It goes out as a small header segment followed by a reference to the payload, in a descriptor chain: virtio's chained descriptors, Linux's `MSG_ZEROCOPY`, io_uring's `IORING_OP_SEND_ZC`. For TCP the payload must be retained until the peer acknowledges it, since it may be sent again, which is why owned, refcounted segments, base-scheduler's `IoBuf` contract, matter: the transport holds a reference, and the application never learns when the bytes stop being needed except by the reference being dropped.
3. **The slow path.** Slices are copied into one contiguous buffer, and that buffer is copied again into the network buffer. It is always correct and sometimes the fastest for small data.

Where layering hides the device's layout, as POSIX sockets do, only payload slices cross the boundary, by `writev` or `sendmsg`, and the kernel copies them once into socket buffers that it then frames in place, path 1 beneath the boundary. Above the boundary, our own layers can still use paths 1 and 2 among themselves: the WebSocket header written before its payload, a header slice beside a shared payload in one `writev`.

### One segment for both directions

A segment is an owned storage block and a window of data within it. The bytes before the window are its headroom and the bytes after it its tailroom, both belonging to the segment's holder alone.

- **Writing grows the window outward.** A layer prepends its header into the headroom and appends its trailer into the tailroom. A variable-length header is written right against the payload once its length is known, so the window's start moves back by exactly the header's length, as `skb_push` does: a WebSocket header's length depends on the payload's.
- **Reading shrinks it inward.** A layer consumes its header from the front and trims its trailer from the back, and hands the window that remains to the layer above. Nothing moves.
- **An owned segment is unique and writable.** No other holder reaches its window, headroom or tailroom. Several owned segments may lie in one block, disjoint, as a pool lease and the views split from it do today.
- **A shared segment is immutable and refcounted.** It can be narrowed, consumed or trimmed, which changes only its own window, but never written, prepended to or appended to. Freezing an owned segment into a shared one costs no copy; a shared segment whose holder is the last may become owned again.

### Framing as prefix and suffix

Every framing we send or receive is a prefix, a suffix, or both, of a known maximum length:

| Layer | Prefix | Suffix |
| --- | --- | --- |
| WebSocket frame | 2–14 B: 2–10 from a server, 6–14 masked from a client | — |
| HTTP/2 frame | 9 B | padding, if used |
| HTTP/1 chunk | `len\r\n`, at most 18 B | `\r\n`, 2 B |
| TLS 1.3 record | 5 B | 16 B AEAD tag, plus 1 B inner content type |
| TCP | 20–60 B | — |
| IPv4 / IPv6 | 20–60 B / 40 B | — |
| Ethernet | 14 B, 18 with a VLAN tag | — |
| virtio-net | 12 B, 10 from a legacy device without mergeable buffers | — |

TCP and the layers below it in base-kernel prefix at most 126 bytes, about DPDK's mbuf headroom, since base-kernel sends IPv4 without options and has no VLAN tagging; below TCP alone, 66. Above it, an HTTPS response over HTTP/2 needs 14 bytes of prefix and 17 of suffix, and a WebSocket message over HTTP/1 at most 10 bytes of prefix from a server.

### An ordered list of segments

A `BufferList` is the iovec with ownership: an ordered list of shared segments and the writer's own data, or of received segments handed up by a transport, which a vectored write sends in one transfer, as `writev`, `sendmsg` or a descriptor chain.

- **Writing,** a layer adds a segment for what it cannot write in place, such as a header before a shared payload. The writer's own data, a header it wrote, a chunk's framing, data read from a source, stays a range of the writer's own storage wherever it falls in the order, before, between or after shared segments, so keeping order never costs an allocation, a count or a copy. It becomes a counted `OwnedBuffer` only where it must outlive the writer's storage, as when the list is handed to owned I/O. Today base-http's `BodyBuffer` freezes its own data into a shared piece whenever a given piece follows it, which is what made a WebSocket header given before a shared payload cost an allocation for every connection, and what #130's header machinery exists to avoid ([Migration](#replacing-the-websocket-header-machinery)).
- **Reading,** the transport hands up segments as they arrive: one per read today, one per received frame in base-kernel, one per provided buffer with io_uring's multishot receive. A protocol unit is a window across one or more of them, split off the front of the list without a copy.
- **Progress** after a short write, or a TCP acknowledgement, consumes from the front and drops each segment it passes, so storage is released as soon as nothing needs it.

### Copies where they are the right tool

The interfaces make zero copy possible, not mandatory. A layer that transforms every byte, TLS encryption and decryption, compression and decompression, masking a client's WebSocket payload, reads one segment and writes another, so writing into a new segment from the provider adds almost nothing to the work it does anyway. Zero copy matters for layers that move bytes unchanged: framing, forwarding a body, fanning a message out to many connections, sending a file. Small data is copied wherever a segment of its own would cost more than the copy, as base-buffer's share-or-copy rule already decides; recorded measurements of io_uring's zero-copy send show no repeatable gain at 64 and 128 KiB on one connection ([Measurements](#measurements)), so even large sends choose per workload.

### Reading without copying for contiguity

Data arriving in several segments is not copied just to make it contiguous.

- **Incremental parsers are driven segment by segment.** A JSON tokenizer, HPACK's decoder, HTTP/1's head parser and the WebSocket decoder's UTF-8 check, which already carries an incomplete character across reads, take each segment as it is and keep the little state a boundary needs.
- **`contiguous(n)` is the fallback,** for small fixed headers such as a WebSocket frame header split across two segments: it returns the next n bytes as one slice, copying only when they span a boundary, and then only those n bytes, as Linux's `pskb_may_pull` and DPDK's `rte_pktmbuf_read` do.
- **Where a reader chooses the destination,** as with a borrowed `read_into` from a socket, contiguity is free: base-buffer's `StreamBuffer` reserves room for the unit it expects, so a large WebSocket frame can arrive contiguous with the kernel's one copy. Over HTTP/1 today it does only when HTTP/1 holds nothing and the room offered is at least its read size (`copy_or_read` in base-http1's `input.rs`); otherwise it is copied through HTTP/1's buffer, which the connection's buffer becoming the decoder's input on upgrade is to remove, as base-http's body frames design records in its future directions. Segmented input arises only where the provider chooses where bytes land: kernel-chosen buffers, DMA. A decoder accepts both.

### The provider and the room each layer needs

Segments come from a provider: the heap, a base-scheduler pool, io_uring registered buffers, a base-kernel driver's DMA buffers. Each transport declares the headroom and tailroom it needs and the largest payload one segment carries in one descriptor; each layer above adds its own, as Linux's `LL_RESERVED_SPACE` and `MAX_TCP_HEADER` sum the device's and the protocols' headers. A protocol asks for a segment for n payload bytes and gets room for every layer beneath it, so a change below, a driver gaining scatter-gather, TSO, a larger header, changes only the declared numbers. This is what isolates kernel and driver work from protocols. A transport that hides its layout, a POSIX socket, declares no room, and the protocols' own room is all a segment carries.

### Retaining scarce storage

Keeping a segment pins its storage. A received segment kept beyond the call that received it, as `Message::into_owned` shares a large message today, keeps a heap block alive at no cost to anyone else; kept from a driver's receive buffer, it keeps a slot of the receive ring out of use, and enough of them starve the ring. So the share-or-copy rule knows the storage's scarcity: share abundant storage, the heap; share bounded storage, a pool, within its budget; copy out of scarce storage, a driver's or io_uring's provided buffers, when kept beyond the call. Linux makes the same choice when TCP collapses socket buffers whose true size overshoots the receive budget, and DPDK applications that hold mbufs exhaust their pool. This generalises the gap body-frames.md records in its future directions, that sharing and pooling do not combine: pooled storage shared and returned to its pool is one class of the rule.

### Borrowed views and owned segments

Parsing in place wants borrowed views: `&[u8]`, the WebSocket decoder's `Message<'a>`, `Copy`, with no destructor. Retaining and transmitting want owned segments. Both exist, and neither costs the other: a borrowed view carries no owner, refcount or drop, and becomes owned only through an explicit call, `into_owned`, which shares or copies by the rule above. The WebSocket decoder learned this the hard way: one message type able to own cost every borrowed message about 34 instructions, so borrowed and owned messages became separate types ([Measurements](#measurements)). A borrowed view stays as small as it is today; a view that grew to carry what owning needs cost measurably on every message.

### TLS in the middle of the onion

TLS transforms every byte, so it is a copy layer by nature, and the onion still helps on both sides of it.

- **Receiving,** decryption needs a whole record, up to 16 KiB plus 22 bytes of framing, contiguous, or decrypts while copying from segments into a new segment, which costs about the same since every byte is touched. Decrypted in place, the record's window is consumed by 5 bytes and trimmed by 17, and the plaintext is handed up without moving.
- **Sending,** encryption in place needs 5 bytes of headroom and 17 of tailroom around at most 16 KiB of plaintext, which the provider's declared room supplies, so the layers above TLS frame their data in the same segment TLS then encrypts.
- **Fan-out breaks.** Each connection has its own keys, so a shared payload is encrypted once per connection, a copy that is the encryption itself. Only offload, kernel TLS with a NIC that encrypts, lets a shared payload go out by scatter-gather under TLS.
- base-endpoint's TLS is rustls 0.23 today, which keeps plaintext and ciphertext in buffers of its own; its unbuffered interface encrypts and decrypts in caller-provided buffers, and is the way in, in a release after base-http 0.5.

### Stable storage for owned I/O

base-scheduler's `IoBuf` forbids storage whose address changes when the owner moves, since a completion-based backend keeps pointers into a buffer after the future holding it is moved or abandoned. On 2026-12-22 a prototype (`base-buffer-inline`) held up to 16 bytes inline in `SharedBytes`' handle; such a handle cannot implement `IoBuf`, because the bytes move with it. So:

- `OwnedBuffer`, `SharedBuffer` and every segment of a `BufferList` keep their bytes in storage that does not move with the handle, and implement `IoBufMut`, `IoBuf` and `IoBufSequence` respectively.
- Small headers live in stable storage: the connection's own write segment, a pool slot, a block. A segment type holding bytes inline, if one is ever wanted for small kept data, is a different type that is not `IoBuf`, and is copied into stable storage before an owned operation.

## Down to the driver

The buffer types are primitives that base-scheduler and base-kernel expose, so the same buffers go all the way down to the network driver: a driver's transmit buffer with reserved headroom is an `OwnedBuffer` the protocol writes into, and a received frame is handed up as one, with no conversion at any boundary.

### Layering and dependencies

Today base-buffer depends on base-scheduler, for `HeapBufferPool`, `BufferLease`, `FrozenBuffer`, `BufferSlice` and the `IoBuf` traits. base-kernel is split: its root crate runs on Hermit's standard library and depends on base-scheduler's `portable-native` branch, for the selector that serves the scheduler's capabilities; `base-kernel-net`, the TCP/IP stack, `base-kernel-system`, the drivers, and `base-kernel-gvnic`, gVNIC's queues, are `#![no_std]` with `alloc`, and depend on neither. `base-kernel-net` already has its own owned-bytes type, `tcp::Owner = Box<dyn Output>`, an allocation and a vtable for each submission, because it cannot name `IoBuf`. For buffers to reach the drivers, the primitives must sit below all of these.

- **(a) Move the types into base-scheduler.** One crate for storage and I/O. But base-scheduler is `std`, with `std::io`, threads and `event-listener` with its `std` feature, so the `no_std` stack and drivers still could not use them without making base-scheduler's core `no_std`, a large change; and it reverses the 2026-12-14 decision that buffer policy stays out of the scheduler.
- **(b) Invert: base-buffer becomes the bottom crate.** base-buffer holds `OwnedBuffer`, `SharedBuffer`, `BufferList`, the provider trait, and the owned-I/O traits, `IoBuf`, `IoBufMut`, `IoBufSequence` and `IoBufSequenceMut`, with `BufferSlice`, which `IoBuf::slice` returns, moved from base-scheduler, which re-exports them; base-scheduler, `base-kernel-net`, `base-kernel-system`, `base-kernel-gvnic` and base-http all depend on it. base-scheduler's pools implement the provider trait, and the pool's leases and frozen views, moved into base-buffer with the slab, become storage kinds of the one type. The trade-offs: both crates break in one coordinated round; the safety contract for owned I/O moves to the crate that implements it for most types, which is where its reviewers already look; base-scheduler's releases follow base-buffer's rather than the reverse, as tightly coupled as today.
- **(c) Keep the traits low, the types higher.** The traits move to the scheduler's bottom or a tiny `no_std` crate, and each layer has its own types implementing them. Cheapest to do, but a driver's buffer is then a driver type, TCP's another, base-buffer's a third, and every boundary converts or is generic over all of them: the conversions this section exists to remove, and `Box<dyn Output>` is what that looks like today.

Decided: (b). What it requires of base-buffer:

- **`#![no_std]` with `alloc`,** and a `std` feature, on by default, for what only `std` has: `IoSlice` and `IoSliceMut`, in `IoBufSequence::io_slices`, `IoBufSequenceMut::io_slices_mut` and the list's `fill_io_slices`, and `catch_unwind` in tests. `UnwindSafe` and `RefUnwindSafe` are in `core`.
- **Atomics from `core` only.** The block's 32-bit count is already a `core` atomic; `Arc` comes from `alloc`; no `std::sync::Mutex` or thread-local storage. Aborting on a count overflow, today `std::process::abort`, needs a `no_std` substitute, as does the pool slab's `retain` once it moves here in step 2, and so does the pool construction's `io::Error`. The slab also brings `event-listener`, without its default features, for its waking of acquirers; without `std` that guards its list of waiters with a spinlock, and with `std` with a `Mutex`. Since 2026-12-26 the pool keeps its own list of waiters in place of `event-listener`, guarded the same way ([below](#wakers-run-outside-the-waiters-list)).
- **Allocation through a provider,** not only the global allocator. In base-kernel the heap is identity-mapped RAM without an IOMMU, so a heap block is already device-visible and physically contiguous; but receive rings need fixed sets of buffers returned to their ring, and other platforms, an IOMMU, a confidential VM's shared pages, need memory a driver chose. Heap blocks stay the default provider.
- **No scheduler types in its interface.** `StreamBuffer::with_pool(HeapBufferPool)` becomes `with_provider(impl Provider)`, as base-buffer's Compatibility section anticipates in accepting any source of blocks.

### Storage kinds behind one type

One `OwnedBuffer` and one `SharedBuffer` represent every kind of storage, and reading one never asks which: the handle keeps the window's address and length beside the owner, as `SharedBytes` does today, so data access is a pointer and a length. Only cloning, dropping and becoming unique again look at the kind.

| Kind | Where it is | Returned on the last drop to | Class |
| --- | --- | --- | --- |
| Heap block | the global allocator; in base-kernel, device-visible | the allocator | abundant |
| Pool slot | the pool's slab, base-buffer's from step 2, behind base-scheduler's `HeapBufferPool` | its pool | bounded |
| Registered | a pool whose slab io_uring has registered, used with fixed-buffer operations | its pool | bounded |
| Provided | io_uring's provided-buffer ring, chosen by the kernel for a multishot receive | its ring | scarce |
| Device | a driver's DMA buffers: device-visible, physically contiguous | its driver's free list or receive ring | scarce for receive, bounded for transmit |
| Foreign | a vector, `Arc<[u8]>`, static bytes, any owner (shared only) | its owner's drop | abundant |

- **Representation.** The kind is a small enum in the handle, not a header in the storage: a heap block keeps its 8-byte header after the bytes, since a 16-byte header cost 10% on copied kilobytes by pushing them past glibc's per-thread cache size ([buffers design](buffers.md#measurements)). Heap blocks and, since 2026-12-27, the pool's slots match inline; registered, provided and device storage share one variant holding a pointer to the slot's count, a pointer to the provider's state and a `&'static` table of `release`, `capacity`, `base`, `class` and `available`, so a driver adds a kind without a change to base-buffer, as Linux's `ubuf_info` callback and DPDK's external buffer free callback do. Since the [fan-out record](#fan-out-no-slower-than-main) of 2026-12-27, every counted kind holds a pointer to its count first and the handles count it inline, as `ubuf_info`'s count beside its callback and DPDK's `refcnt` beside its free callback are, so the table is called only to release the slot. The drop path is a short chain of tests of the tag and, for the provider variant's last holder, one indirect call.
- **Soundness rules.** Storage does not move while any handle reaches it, so every kind is `IoBuf`. An owned window is disjoint from every other holder's, which makes it writable; a shared window is never written, and its storage is written again only after the last holder drops it, which the release's ordering publishes. A device buffer is handed back to its device only on the last drop, never while a handle can read it. A provided or device receive buffer that is kept pins ring capacity, so it is copied when kept beyond the call, by the scarcity rule.
- **Coherence.** base-kernel runs on x86-64, whose DMA is cache-coherent; a provider on a platform that is not would synchronise at hand-over, inside its `release` and allocation, beneath the interface.

### What a driver exposes

```rust
// base-kernel-system's drivers, a sketch.
impl Transmitter<'_> {
    /// Room the device needs before and after a frame, and the largest frame one buffer carries:
    /// 12 bytes of virtio-net header (10 on a legacy device without mergeable buffers) and 1514 bytes,
    /// or, with TSO, 65,455 bytes of payload in a 66 KiB buffer.
    pub fn reserve(&self) -> Reserve;
    /// A transmit buffer for `payload` bytes with the device's header room reserved, from the driver's
    /// transmit buffers or, beyond 2 KiB, its large ones; `None` when none is free.
    pub fn buffer(&mut self, payload: usize) -> Option<OwnedBuffer>;
    /// Send one frame: its segments in a descriptor chain where the device takes scatter-gather and the
    /// storage is device-visible, and copied into one transmit buffer otherwise. Each segment's handle
    /// is held until the device returns its descriptor. Gives the frame back when the queue is full.
    pub fn send(&mut self, frame: BufferList, offload: Offload) -> Result<(), BufferList>;
}

impl QueuePair {
    /// Hand up each received frame as a list of one `OwnedBuffer` narrowed to the frame, the device's header
    /// consumed, or of several for a frame spread over buffers, as with mergeable buffers and receive offload.
    /// The ring is refilled from the driver's free buffers, so a frame kept for a while does not leave a hole.
    pub fn receive(&mut self, limit: usize, handle: impl FnMut(BufferList, Offload, Transmitter<'_>)) -> usize;
}
```

- **virtio-net.** A modern device, or a legacy one with `VIRTIO_F_ANY_LAYOUT`, takes the header in the first segment's headroom; a legacy device without it takes the header in a descriptor of its own, as the driver already does. The queue's `chain` builds chained descriptors today only for control commands, and `post_at` already points a transmit descriptor at a large buffer outside the fixed ones; `send(BufferList)` generalises both, and the per-descriptor table of large buffers in use becomes a table of segment handles.
- **gVNIC.** Its DQO queues, with raw addressing, which machines from C3 on use alone, already post data descriptors pointing at a TCP payload's fragments, up to 16 of the send queue's chunks, where they are, within the device's limits of 10 descriptors a frame and 9 a cut segment, and copy payloads under 512 bytes (`Transmitter::send_gathered`, base-kernel #56); `send(BufferList)` generalises that from the send queue's chunks to any segments. Its GQI queues with queue page lists, which E2 and N2 machines use, copy frames into and out of pages registered with the device, so there `send(BufferList)` copies into a registered page. `buffer(n)` can hand out a window of a registered page itself, so the headroom path is zero copy even there; scatter-gather of a shared payload is not, and the driver says so in its offload capabilities.
- **Received frames** today are lent as `&[u8]` into virtio-net's 2 KiB receive buffer, or gVNIC's receive buffers, and re-posted as soon as the handler returns; on virtio-net a frame spread over several buffers is copied into one vector, and gVNIC drops such a frame. Under the model the handler gets the buffer itself; the driver posts a free buffer in its slot, and the received one returns to the free list on its last drop. base-kernel prototyped this on gVNIC's DQO queues and did not adopt it (#63, recorded in its `context/architecture.md`): in 8 connections' 64 KiB echo on a c4-standard-4, lending the device's buffers to the connections' receive queues removed the copy into them, 2.6% to 2.8% of the samples, but reading the payloads into the application from the device's buffers, now cold, grew by 1.2% to 1.3%, and lending's reference counts and bookkeeping cost about as much again, leaving CPU a request within the rounds' spread. It put what lending could still save, without the reference counts, at perhaps 1% of a bulk receiver's samples. So receive leases are worth having only where measured to pay.

### TCP between

TCP sits between the application's segments and the driver's, and holds segments rather than bytes.

- **Sending.** The send queue is a `BufferList`. An owned write, an `IoBuf` given to the socket, is pushed as it is and retained until acknowledged, then dropped; a borrowed write is copied once, into a segment from the transmitter's provider with room for every header below. Transmitting a segment of at most one MSS narrows a shared view of the queue's bytes, without a copy, and sends it after a header segment from a small header slab, in one descriptor chain; with TSO, up to 64 KiB of the queue goes after one header and the device cuts it. A payload sent once whole, as a large buffer under TSO is, takes its headers in its own headroom; a retransmission takes a header segment, since the first transmission's descriptor may still read the headroom.
- **Checksums.** With checksum offload, which virtio-net and gVNIC both offer for transmission, the CPU never reads the payload. Without it, the stack sums the payload, reading it, not copying it, and a shared segment can carry its payload's sum, so fan-out sums it once, as Linux's socket buffers carry a partial checksum.
- **Receiving.** Each layer consumes its header from the frame's window, and TCP queues the payload's window: in order onto the receive queue, out of order into the reassembly queue, both lists of segments. A reader takes segments by an owned read, or copies once into its slice by a borrowed read. A small payload in a 2 KiB receive buffer, or any payload once the ring runs low, is copied into a heap block and the device buffer released, by the same half-of-storage rule base-buffer applies to pieces it shares; the receive budget counts the storage segments keep alive, not their length.

### base-kernel today

Sending, `Connection::write` copies the application's slices into the send queue, `send_buffer: SendQueue`, of shared chunks, `Arc<Chunk>`, of 4 KiB to 64 KiB, appended to and freed once the connection is done sending. Owned output given with `submit` of 16 KiB or more, `ADOPT_AT`, is adopted whole when it is next in line and fits the send room, as a chunk of its own, and released once acknowledged and no device holds it; shorter owned output is copied in like a borrowed write (base-kernel #56). `transmit` then copies each segment's piece of the queue into a 2 KiB DMA buffer, or one of a queue pair's large buffers with TSO, through `Transmitter::send(write)` and `send_segmented`, on virtio-net and gVNIC's GQI queues; on gVNIC's DQO queues, `send_gathered` has the device read the payload's fragments where they are, and copies instead a payload under 512 bytes, one not all in chunks or in memory the device reaches at its address, and one spanning more descriptors than the device takes. So a sent byte is copied twice in-kernel, once when it is adopted owned output or is sent in place on DQO, and not at all when both. Receiving, the driver lends the frame from its receive buffer, a frame spread over mergeable buffers is gathered into one, `receive_buffer: VecDeque<u8>` copies the payload, and `Connection::read` copies it again into the reader's slices, through the selector's `tcp_read` in `src/selector/stream.rs`: two or three copies. virtio-net's data descriptors carry one buffer each, but for a legacy device without `ANY_LAYOUT`, whose header takes a descriptor of its own; only control commands chain more. These are base-kernel's `main` at `c1c89ed` (#67).

base-scheduler's owned-I/O traits already provide what the target needs above the stack: `IoBuf` and `IoBufSequence` keep owners alive and their bytes in place until the backend retires an operation, including after the future is abandoned, which is exactly TCP's retain-until-acknowledged; `ReceiveBuffer` with `truncate` and `freeze`, and `BufferPool`, are receive leases; `IoBufSequence::io_slices` is a prepared descriptor list. What they lack is the declared room, and releasing a sequence's segments one at a time as they are acknowledged rather than all at once on `into_inner`.

### Staging: user space first

The protocol-facing interfaces, `OwnedBuffer`, `SharedBuffer`, `BufferList`, the provider's `allocate(n)` with its declared room, and above them the body traits, the WebSocket decoder's `Input`, `Message<'a>` and `into_owned`, are fixed by the [order](#order)'s first three steps. Every later stage, below, changes what a provider declares and where storage comes from, beneath them. The order's steps 2, 4 and 5 implement these stages.

1. **The bottom crate.** base-buffer becomes `no_std` with its types and the owned-I/O traits; base-scheduler depends on it and re-exports the traits; its pool implements the provider. Once reserves arrive, Linux sockets, readiness and io_uring alike, declare no room: protocols frame in their own segments, and a vectored write sends the list.
2. **io_uring storage kinds.** Registered pools as a provider for fixed-buffer operations, and multishot receives handing up provided buffers as scarce `OwnedBuffer`s, the user-space rehearsal of driver receive buffers and the scarcity rule. Zero-copy send stays opt-in, per measurement.
3. **base-kernel TCP holds segments.** The send queue's chunks become provider segments, and owned output is held as segments of its own until acknowledged, replacing `Box<dyn Output>`; borrowed writes copy once into provider segments, as they copy into chunks today. Since main already adopts owned output of 16 KiB or more and transmits chunks in place on DQO, this stage changes the type, one handle for the stack's storage and the application's, more than the copies: owned writes under 16 KiB copy once fewer, unless the copy rule copies them anyway; virtio-net and GQI still copy into DMA buffers.
4. **Drivers take and give segments.** `buffer(n)` with the device's room, `send(BufferList)` with chained descriptors on virtio-net, and receive leases with ring refill. Owned writes copy nothing in-kernel on virtio-net too, borrowed writes once. Receive leases would let owned reads copy nothing and borrowed reads copy once, but base-kernel's DQO prototype of them saved too little to adopt ([above](#what-a-driver-exposes)), so they come only where measured to pay.
5. **TSO and checksums by reference,** headers in headroom for whole large buffers, and a shared payload's sum carried for fan-out.

## Interfaces (sketch)

The shape the steps implement: types and key methods, in base-buffer unless marked. Each step settles its own details, and the buffers design records them as they land.

```rust
/// Room the layers below need around a payload, and the largest payload one segment carries
/// in one descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reserve { pub headroom: usize, pub tailroom: usize, pub unit: usize }

impl Reserve {
    /// What a POSIX socket declares: the kernel hides its layout.
    pub const NONE: Reserve;
    /// The reserve seen above a layer adding `headroom` and `tailroom` around at most `unit`
    /// payload bytes per unit: room is summed, the unit is the smaller of the two.
    pub const fn above(self, headroom: usize, tailroom: usize, unit: usize) -> Reserve;
}

/// Where segments come from: the heap, base-scheduler's pools, io_uring's registered buffers,
/// base-kernel's drivers.
pub trait Provider {
    fn reserve(&self) -> Reserve;
    /// A segment for `payload` bytes: an empty window after `reserve().headroom`, with room for
    /// the payload and the tailroom after it, or `None` when the provider has none free.
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer>;
}

/// How costly it is to keep storage alive.
pub enum Class { Abundant, Bounded, Scarce }

/// A unique, writable window over stable storage, with room before and after it. `IoBufMut`.
pub struct OwnedBuffer { /* owner, address, window, room */ }

impl OwnedBuffer {
    pub fn with_room(headroom: usize, capacity: usize) -> Self;   // heap storage
    pub fn data(&self) -> &[u8];
    pub fn data_mut(&mut self) -> &mut [u8];
    pub fn headroom(&self) -> usize;
    pub fn tailroom(&self) -> usize;
    pub fn tail_mut(&mut self) -> &mut [u8];          // the tailroom, for a read or a producer
    pub fn filled(&mut self, n: usize);               // the window grows over what was written
    pub fn prepend(&mut self, n: usize) -> Option<&mut [u8]>;  // skb_push; None without the room
    pub fn append(&mut self, n: usize) -> Option<&mut [u8]>;   // skb_put
    pub fn consume(&mut self, n: usize);              // skb_pull: a header read
    pub fn trim(&mut self, n: usize);                 // a trailer read
    pub fn split_to(&mut self, n: usize) -> OwnedBuffer;  // disjoint unique windows, one storage
    pub fn share(self) -> SharedBuffer;               // freeze, without a copy
    pub fn class(&self) -> Class;
}

/// A refcounted, immutable window. `IoBuf`, `Clone`, `Deref<Target = [u8]>`.
pub struct SharedBuffer { /* owner, address, length */ }

impl SharedBuffer {
    pub fn consume(&mut self, n: usize);
    pub fn trim(&mut self, n: usize);
    pub fn range(&self, range: impl RangeBounds<usize>) -> SharedBuffer;
    pub fn split_to(&mut self, n: usize) -> SharedBuffer;
    pub fn try_unique(self) -> Result<OwnedBuffer, SharedBuffer>;  // the last holder writes again
    pub fn keep(self) -> SharedBuffer;   // for keeping beyond a call: share or copy by size and class
    pub fn class(&self) -> Class;
}

/// A segment handed to owned I/O. A list's own data is not a `Segment::Owned`: it stays a
/// range of the writer's storage until the list must outlive it (see Decisions).
pub enum Segment { Owned(OwnedBuffer), Shared(SharedBuffer) }

/// An ordered list of shared segments and the writer's own data, as ranges of its own storage
/// anywhere in the order, or, handed up by a transport, of received segments, which are owned.
/// `IoBufSequence`. It is base-http's `BodyBuffer`, moved here, with its methods' names.
pub struct BufferList { /* the writer's own data as ranges of its storage, shared segments between them; see claim 1c */ }

impl BufferList {
    pub fn give(&mut self, data: impl Into<SharedBuffer>);   // a shared segment after the data, or copied in at 1 KiB or less
    pub fn extend(&mut self, bytes: &[u8]);                   // copied into the writer's own data
    pub fn spare_up_to(&mut self, limit: usize) -> &mut [u8]; // room after the writer's own data at the end
    pub fn filled(&mut self, n: usize);
    pub fn data(&self) -> &[u8];                              // the front segment
    pub fn len(&self) -> usize;
    pub fn segments(&self) -> impl Iterator<Item = &[u8]>;
    #[cfg(feature = "std")]
    pub fn fill_io_slices<'a>(&'a self, slices: &mut [IoSlice<'a>]) -> usize;
    pub fn advance(&mut self, n: usize);       // drops what it passes: a write's progress, an acknowledgement
    pub fn split_to(&mut self, n: usize) -> BufferList;  // a protocol unit across segments
    pub fn contiguous(&mut self, n: usize) -> Option<&[u8]>;  // copies only across a boundary
    pub fn take_front(&mut self, limit: usize) -> Option<SharedBuffer>;  // kept, shared or copied
    pub fn clear(&mut self);
}

// base-scheduler: a writer reports the room beneath it, none by default.
pub trait SocketStreamWriter {
    // ...
    fn reserve(&self) -> Reserve { Reserve::NONE }
}
```

Measured (claims 1b and 1c): own data as a range of the writer's storage, not a `Segment::Owned` entry, sends a header before a shared payload at one piece's cost, and the model's list of an owned-or-shared enum ran about 20 instructions a send above base-buffer 0.2.0's, attributed to the enum and the model base-buffer's other changes, not isolated further. So a writer's own data in a list is ranges. `Segment::Owned` appears where storage is someone else's to give: in a list a transport hands up, whose received segments are owned, and in a list handed to owned I/O.

`StreamBuffer` keeps its interface, but for `with_pool`, which becomes `with_provider` in step 2, and `fence`, which loses its `prefix` parameter in step 1, built on an `OwnedBuffer`: reads fill its tailroom, parsers consume its window, `take_front` returns a `SharedBuffer`, a loan is an `OwnedBuffer` of its room, and `fence` and `share` share from a shared borrow as they do now. A protocol layer composes reserves once per connection, `transport.reserve().above(5, 17, 16 * 1024)` for TLS, then its own framing, and allocates every outgoing unit from the provider with that reserve.

## Names

### One concept per name

Decided by the user on 2026-12-23, as the user proposed them: `OwnedBuffer` for the unique, writable segment with headroom and tailroom, `SharedBuffer` for the refcounted, immutable window, and `BufferList` for the ordered list. With them, one concept per name across both crates:

- **"Buffer"** is a segment of bytes with an owner: `OwnedBuffer`, `SharedBuffer`, `StreamBuffer`, and `BufferList` for a list of them. `IoBuf` and its relatives stay as the traits naming the owned-I/O contract.
- **"Lease"** is a claim on a pool's slot, unique or shared: the pool's storage, base-buffer's from step 2, which most code no longer names once it sits behind `OwnedBuffer` and `SharedBuffer`.
- **"Bytes"** goes, as a type name in base-buffer and base-scheduler: `SharedBytes` is `SharedBuffer`. The WebSocket decoder's borrowed `Bytes<'a>` stays.
- **"Provider"** is a source of segments; **"Reserve"** the room a provider declares.

### Mapping from today's types

| Today | Crate | Under the model | Step |
| --- | --- | --- | --- |
| `StreamBuffer` | base-buffer | `StreamBuffer`, the reader's buffer with its sizing, shrinking, share-or-copy and fence policy, over an `OwnedBuffer` | 1, `fence` without `prefix`; 2, `with_provider`; 3, over an `OwnedBuffer` |
| `StreamBufferLoan` | base-buffer | an `OwnedBuffer`: the room, an empty window with tailroom | 3 |
| `SharedBytes` | base-buffer | `SharedBuffer` | 1, renamed; 2, its pool views moved into base-buffer; 3, its owners as storage kinds |
| `SharedBytesList` | base-buffer | `BufferList`, with the writer's own data as ranges of its storage | 1 |
| `IoBuf`, `IoBufMut`, `IoBufSequence`, `IoBufSequenceMut` | base-scheduler | the same traits, moved to base-buffer and re-exported by base-scheduler | 2 |
| `BufferLease` | base-scheduler | a pool slot's unique claim, the storage behind a pooled `OwnedBuffer`; `split_to`, `is_unique` and `reclaim` serve it | 2, moved into base-buffer; 3, behind `OwnedBuffer` |
| `FrozenBuffer` | base-scheduler | a pool slot's shared claim, the storage behind a pooled `SharedBuffer`; renamed `SharedLease` in the round that moves the owned-I/O traits | 2, renamed and moved into base-buffer; 3, behind `SharedBuffer` |
| `BufferSlice<B>` | base-scheduler | the generic owned range of any `IoBuf`, moved into base-buffer with `IoBuf`, whose `slice` returns it; base-buffer's types narrow their own windows | 2 |
| `ReceiveBuffer` (`truncate`, `freeze`) | base-scheduler | `OwnedBuffer::trim` and `share`; a pool's receive buffer is an `OwnedBuffer` | 3; 4 for io_uring's receives |
| `BufferPool`, `HeapBufferPool` | base-scheduler | a `Provider`, bounded; `HeapBufferPool` keeps its name, a wrapper over base-buffer's slab with the waiting `acquire`; `BufferPoolOptions` and the pool's construction move into base-buffer | 2 |
| `IoBuffers` | base-scheduler | stays, prepared vectors over any sequence, a `BufferList` among them | none |
| `tcp::Owner = Box<dyn Output>` | base-kernel-net | `Segment` | 5 |
| `BodyBuffer { given, own }` | base-http | `BufferList` itself, in base-buffer, which the body traits name directly ([below](#bodybuffer-moves-into-base-buffer)) | 1; 2, `with_provider` |

### Which crate owns which

base-buffer, at the bottom, owns the segment types, the list, the provider trait and `Reserve`, the storage-kind table, the owned-I/O traits, and from step 2 the pool's generic storage, its slab, leases and shared leases. base-scheduler owns what is specific to it and its backends: `BufferPool` and `HeapBufferPool`'s waiting, which implement the provider over that slab, io_uring's provided-buffer groups, `IoUringBuffer` and `IoUringBufferPool`, its backends, which consume the traits, and each writer's report of its reserve. base-kernel's stack and drivers own their providers, device storage kinds and reserves. base-http owns the protocols and their body traits, which name base-buffer's `BufferList` and only allocate, frame, list and keep.

## Migration

### What maps onto the model unchanged

Several interfaces already hide the implementation, as decided on 2026-12-21 for the WebSocket decoder ("the best interface does what it says, efficiently, and hides the implementation"), so they carry over unchanged: the decoder's `Input`, borrowed `Message<'a>` with `Bytes<'a>` and `Text<'a>`, `into_owned` returning an `OwnedMessage`, `session::read` and `write_message`; base-buffer's `StreamBuffer`, `fence`, but for its `prefix` parameter, removed in step 1, `fence_floor` and `share`. `BodyBuffer`'s methods, `give`, `extend`, `spare_up_to` and `filled`, `data`, `segments`, `advance` and `take_front`, carry over as `BufferList`'s. Only the names change: `SharedBytes` becomes `SharedBuffer` and `BodyBuffer` becomes `BufferList` wherever they appear in a signature, and `with_pool` becomes `with_provider`, on `StreamBuffer` and `BufferList`, in step 2.

### Replacing the WebSocket header machinery

#130, merged into base-http on 2026-12-22, has three mechanisms that exist only because `BodyBuffer` freezes own data placed before a given piece, so that a header written for each connection before a shared payload cost an allocation for each:

- the header written in place before a fenced message, through `fence`'s prefix;
- the block of header and first 1025 bytes kept apart for a reassembled or adopted message, built on its first send, with `OwnedMessage`'s `apart` cell;
- the framed copy of an application's own message with its header.

With the writer's own data kept as a range in front of the given payload, they are not needed. Measured on hana in claim 1c ([below](#measurements-of-the-design)), with the body buffer on base-buffer 0.2.0's list, `at0`, a header written for each connection then costs what one piece does, gathered: −12% to +3% against #130's one piece, none apart and slower. It is 39–45% below #130's block and rest, and within −6% to +11% of one piece through base-http1's writer, 2 of 60 chunked cases apart and slower. Bodies and session show no regression. As first prototyped, a counted owned segment split off the own data, it cost 35–57% more than one piece on hana; a local profile put about 50 cycles a send in the count and 30 for the split into a list entry, not the second slice.

base-http 0.5 shipped with #130's machinery and `BodyBuffer` as on its main. The held branch `own-data-in-front` removes the machinery ([below](#order), step 1).

### `BodyBuffer` moves into base-buffer

Decided by the user on 2026-12-23: `BodyBuffer` leaves base-http and becomes base-buffer's `BufferList`, which base-http's body traits, `ReadableBody::read` and `try_read` and `WritableBody::write`, take directly as `&mut BufferList`.

- **Nothing in it is HTTP's.** `src/body/buffer.rs` uses only base-buffer's `SharedBytes`, `SharedBytesList` and `StreamBuffer`, and base-scheduler's `HeapBufferPool`. A body's end and trailers travel beside it, in `Read` and `End`.
- **It carries buffer policy**, which lives in base-buffer. It keeps given and own data in order, copies given pieces of at most 1 KiB (`COPIED_GIVEN`), or of the read size when that is smaller, and shares or copies own data when a given piece follows it.
- **It stayed in base-http by history.** It was designed there as `Frame` on 2026-12-09, before base-buffer existed, and remained as the type the body traits name when buffers moved to base-buffer on 2026-12-14, for no recorded reason.
- **Others need the same type without base-http.** TLS frames records around a body's segments, the WebSocket encoder writes into one, base-kernel's TCP holds a send queue of them, and proxies forward them.

`BufferList` gains `BodyBuffer`'s constructors and methods: `new`, `len`, `is_empty`, `From<SharedBytes>` and `From<Vec<u8>>`, `give`, `give_part` made public, `extend`, `spare_up_to` and `filled`, `own_mut`, `data`, `data_mut`, `segments`, `advance`, `take_front` and `clear`, and `with_read_size` and `with_pool`, the last becoming `with_provider`. `SharedBytesList`'s own methods stay on `BufferList` too: `push`, which appends a shared piece uncopied whatever its size, beside `give`, which copies pieces of 1 KiB or less, and `count`, `front`, `iter` and `fill_io_slices`, which cover every segment, own ranges included, so `front` and `iter` give each segment as `&[u8]`, as `data` and `segments` do, rather than as `&SharedBytes`. Its `Extend` and `FromIterator` implementations stay, and `IntoIterator for &BufferList` with them, its `Item` becoming `&[u8]` as `iter`'s does; `SharedBytesListIter`, double-ended, exact-size and fused, becomes `BufferList`'s iterator over `&[u8]`. The 1 KiB copy rule becomes base-buffer's, beside the 512-byte sharing floor. `BodyBuffer` is removed, not aliased. Claim 1c measured the nearest arrangement to the chosen one, own data as a range in front of the first given piece on base-buffer 0.2.0, with all 120 bodies cases overlapping `main`, and the held branch's hana run found the same against #130's merged head; the move itself changes no code path.

### Order

Decided by the user on 2026-12-23, with steps 1 and 2 refined by the decisions of 2026-12-24. Each step begins with its performance targets agreed with the user, is measured against the step before, and revises the [buffers design](buffers.md) to describe what it implemented. Step 1 follows base-http 0.5, released on 2026-12-23.

1. **`BufferList` with own data as ranges anywhere.** `BufferList` in base-buffer holds shared segments with the writer's own data as ranges of its storage anywhere in the order, and takes `BodyBuffer`'s place in base-http's body traits. #130's header machinery goes, as above. The step picks up the held branch `own-data-in-front`, base-http's worktree `~/Developer/base-rs/base-http-own-front`, commits `984dd629`, `bf9d540f` and `a3a11eb3`. That branch keeps own data only before the first given piece. On hana it met the fan-out target, but gathered sends of 1 KiB or less were 2–13% slower, much of which its review attributed to `BodyBuffer` growing from 256 to 264 bytes. Its review also counted batching a second large message into one buffer at 3 allocations, and 2 for each after, where #130 took none. Own data as ranges anywhere, with the list kept small, is to remove both. The renames, `SharedBytes` to `SharedBuffer` and `SharedBytesList` to `BufferList`, are breaking for base-buffer and for base-http, which re-exports them. They come in this step's breaking releases, since base-http 0.5 shipped on base-buffer 0.2's names, and so does `fence` without its `prefix` parameter, which nothing passes once #130's header machinery goes. Implemented on 2026-12-24 and measured on hana against base-http 0.5 and the held branch, in base-http's `benchmarks/websocket/results/buffer-list-20261224`: `BufferList` is 240 bytes; fan-out of a header and a shared payload over 2 KiB costs 7–34% less than #130's one-piece path with no allocation; batching large messages, and own data after or between shared pieces, allocate nothing once warm; small gathered sends with their storage at eight places, in the aligned build for three of the five ways a message is made, are at most 6% slower than base-http 0.5, slower and apart at 43 of 144 placement cases; and the rest of base-http's benchmarks are level or less but for a few cases 0.4–6.4% more. The user accepted the small-send target on 2026-12-24 on that record, with fewer instructions a send in every small case and built 16 bytes' slowdown at every place in the aligned build reversing in the default build, 5.5–8.1% faster, consistent with code layout, revising an acceptance the same day on the sweep summarized as level after review found that overstated; and two kinds of miss as placement rather than work, with instruction counts level or lower: gathered sends of 125 bytes at the benchmark's own heap placement, 5–25% more in three of five modes, which precise samples locate on the payload copy's first store, crossing a 4 KiB page there, and which a shifted control removes; and the default build's session at 16 and 125 bytes, 3.5–11.3% more in six cases, with more uops from the legacy decoders in the four that reproduced, consistent with code placement under the JCC erratum's microcode, which the aligned build avoids, and present with only the WebSocket crate's change. The erratum affects Intel's Skylake through Cascade Lake cores, among them some older GCE machine series, so default builds there would see the same, and not Ice Lake or later or AMD's. On a fourth diagnostic run the user also accepted, on the same basis, the `decode_messages` session misses not shared by the WebSocket change alone and the aligned build's later-run misses; fragmented text of 1 KiB by `decode_messages`, 1.9% more aligned, is unexplained, for a later step to revisit if it persists. Four default-build misses of the round's last three runs that the WebSocket change alone does not share, 1.9–3.1% more, were accepted by the user on 2026-12-24 as undiagnosed, for a later step to revisit if they persist: none misses over all five runs, their instructions are level, and six of eight such later-run misses did not reproduce in the fourth diagnostic run.
2. **The bottom crate.** base-buffer becomes `no_std` with `alloc` and a `std` feature; the owned-I/O traits move into it from base-scheduler, which depends on it and re-exports them; `BufferSlice` moves with them, since `IoBuf::slice` returns it; `FrozenBuffer` becomes `SharedLease`. Today `SharedBytes` holds the pool's frozen views and `StreamBuffer` its leases, and once base-scheduler depends on base-buffer, base-buffer can name neither, so this step moves into base-buffer whatever in base-scheduler's buffer storage is generic: the pool's leases, `BufferLease`, its frozen views, `SharedLease`, and the slab they hold. The slab moves with its free-slot protocol, which every lease's and view's drop runs and which wakes waiting acquirers through `event-listener`, `no_std` with its default features off (since 2026-12-26, through a list of the pool's own, [below](#wakers-run-outside-the-waiters-list)), and with `try_acquire`, acquiring without waiting, which `StreamBuffer` uses. By the same test the pool's construction moves too: `BufferPoolOptions`, a count, a size and an alignment independent of any backend's registration, and `with_options`' validation and allocation of the slab, whose `io::Error` needs a `no_std` substitute; base-scheduler re-exports the options, which its backends' `BufferPooling` takes. The slab exposes to it the free words' waiting and closing bits, which the pool sets as acquirers wait and when it drops. By the same test the waiting for a free slot moved too, as the user decided on 2026-12-25 ([below](#waiting-moves-into-base-buffer)): base-buffer's `SlotPool::acquire` waits without cancellation, and base-scheduler's `HeapBufferPool::acquire` adds it. What is specific to a scheduler or a backend stays in base-scheduler: io_uring's buffer registration, the provided-buffer groups its multishot receives `register` with the ring, `IoUringBuffer`, and `IoUringBufferPool`, a wrapper over `HeapBufferPool`; the `BufferPool` trait; and `HeapBufferPool`, then a wrapper over base-buffer's slab adding `acquire`, which waits with base-scheduler's `Cancellation`, the `BufferPool` implementation, and the `ReceiveBuffer` implementation for the moved lease. The test is whether it is generic ([Decisions](#generic-buffer-storage-moves-into-base-buffer)). Since base-buffer can no longer name base-scheduler's pool, the `Provider` trait arrives here, as a source of storage base-scheduler's pools implement, without declared room, and `with_provider` replaces `with_pool`; the trait gains `reserve`, and its `allocate` returns an `OwnedBuffer` with headroom, in step 3, where `OwnedBuffer` first exists. Breaking for base-buffer and base-scheduler, in one coordinated round.
3. **Reserves, `OwnedBuffer` and storage kinds.** `Reserve` and the provider's declared room, writers reporting their reserve, and `OwnedBuffer` with headroom, `prepend` and `append`. `StreamBuffer` is rebuilt over an `OwnedBuffer`, and its loan, `StreamBufferLoan`, becomes an `OwnedBuffer` of its room, which buffers over loans take in its place. Storage kinds become an enum in the handle with a provider table, and the share-or-copy rule gains the scarcity class, including pooled storage shared and returned to its pool, body-frames.md's second future direction.

   Questions for this step, each answered by the user on 2026-12-26 with the step's targets, the last left formally open for step 4 ([Decisions](#step-3s-targets)):

   - **Where own data becomes a counted `OwnedBuffer` for owned I/O.** A list keeps the writer's own data as ranges of its storage, and owned I/O needs it counted: whether the list converts when it is handed over, as an `IoBufSequence`, or the writer's storage is itself the counted owner.
   - **Page-aligned heap blocks.** Raised by step 1's measurement, where a 127-byte frame written 16 bytes before a page boundary, on hana's Kaby Lake core, made the payload copy's first store cross the page, located by precise samples as the cost: heap blocks of a page or more could start on a page, so that a frame of up to a page written at a block's front cannot cross a page boundary. In the same run, aligning every block's storage to 64 bytes made fan-out to 16 connections 12–14% faster than base-http 0.5 in the aligned build, and cost up to 7.5% in the default build; what a page split costs differs by core. A good target in principle, as the user agreed on 2026-12-24, but dynamic: the page size depends on the host and its hardware, 4 KiB on x86-64, 16 KiB on Apple silicon, 4, 16 or 64 KiB on other Arm, and huge pages beside them, so the provider would take it from the platform at run time rather than as a constant, and its cost, larger aligned allocations, is unmeasured.
   - **Changing data after a pooled completion read,** the [buffers design](buffers.md#open-questions)'s open question. Step 3 keeps pooled loans copy-free, as the user decided on 2026-12-26: a completion read into a pool slot's loan, taken while the buffer held data, is restored in place when the loan comes back whole and the buffer has not moved on since, and the next `data_mut` changes the earlier data and the read's in place, in the slot, unless the data starts before the end of a piece shared or fenced, which others may hold, when all of it moves to storage of the buffer's own. Restoring by copy when data precedes the loan, or lending only from an empty buffer, remain the alternatives, and the question stays formally open for step 4, with restoring in place now the expected answer, to be confirmed on the io_uring WebSocket echo with a pooled input, once sessions exist ([Decisions](#step-3s-targets)).
4. **io_uring storage kinds.** Registered pools for fixed-buffer operations and provided buffers from multishot receives, as [above](#staging-user-space-first); zero-copy sends opt-in. The step decides pooled completion reads by measurement, on the io_uring WebSocket echo with a pooled input, which needs WebSocket sessions ([Decisions](#step-3s-targets)).
5. **base-kernel's TCP and drivers,** in the stages [above](#staging-user-space-first): TCP holding segments, drivers taking and giving them, then TSO and checksums by reference. None changes the protocol-facing interfaces. Interrupt handlers never return slots ([Decisions](#interrupt-handlers-never-return-slots)), and base-kernel enforces it at compile time: leases stay owned by tasks, so a handler, which reaches only `static`s and so only `Sync` state, has no path to them; registering a handler accepts only shared state implementing a sealed `unsafe` marker trait, `InterruptSafe`, implemented for atomics and similar plain data and not for leases, wakers or anything that allocates; a driver's handler records completion, such as the descriptors up to N done, and its polled task reclaims the buffers and wakes; and explicit operations that need a context take a context token, as RTIC's, Embassy's or `critical_section::CriticalSection` do, which `Drop` cannot take, so dropping stays in tasks.

Two decisions run beside the steps on timings of their own: TLS through rustls's unbuffered interface, in a release after base-http 0.5, and profiling base-http1's cost a slice, before HTTP/1 chunks, HTTP/2 frames or TLS records add slices under the model ([Decisions](#decisions)). Page-aligned heap blocks are planned work after step 3, a policy of the heap provider with its costs measured when it is built ([Decisions](#step-3s-targets)).

## Rationale

### One segment type for both directions

Framing is symmetric: what a sender prepends, a receiver consumes. One window with room on both sides serves both, so a received segment can be reframed and forwarded, as a proxy would, without a copy, and layers share one vocabulary, prepend and append, consume and trim, whichever way data flows. Linux and DPDK each use one structure for both directions for the same reason.

### Room declared from below

The layer that knows how much room is needed is the one beneath, and only at run time: a device's header length depends on its negotiated features, TCP's on its options, TLS's on its cipher. Declaring it upward lets every protocol allocate once per unit with room for everything, and lets a driver change without any protocol changing, which is the point of fixing these interfaces before the kernel work.

### A list rather than one contiguous region for writing

Writing gathers data from several owners: a header the connection writes, a payload shared with other connections, a trailer. A contiguous buffer can hold them only by copying; a list holds them where they are, and the device or kernel gathers them. base-buffer already separates the contiguous reader's buffer from the list for this reason ([buffers design](buffers.md#a-contiguous-buffer-and-a-list-not-one-type)); the model keeps the writer's own data in the list as ranges of its storage, wherever it falls, so order never forces a freeze.

### Copies allowed

A rule requiring zero copy everywhere would contort the layers that transform every byte, where a copy is free, and the small data, where a segment costs more than a copy. Making zero copy possible where bytes move unchanged, and leaving the choice to measurement, keeps the interfaces simple and the cost where it is paid.

### The bottom crate

The one conversion-free path from a protocol to a device needs one set of types that every layer, including the `no_std` stack and drivers, can name. base-buffer already has the storage, the counts and the safety arguments, checked under Miri; moving the small owned-I/O traits down to it, with the pool's generic storage, its slab and leases with their safety arguments, is a smaller change than making base-scheduler `no_std`, and keeps the scheduler free of buffer policy.

## Measurements

Recorded data the design leans on; causes are stated only where they were isolated.

- **Step 1.** `BufferList` with own data as ranges anywhere, against base-http 0.5, in base-http's `benchmarks/websocket/results/buffer-list-20261224`, as [Order](#order) summarizes: fan-out over 2 KiB 7–34% less with no allocation; a cost at one heap placement located by precise samples on the payload copy's first store, crossing a 4 KiB page, not isolated; and a default-build session cost consistent, in four of six cases' counts, with the JCC erratum's code placement.
- **Retention.** Sixteen 64-byte pieces in base-http's channel held 263,600 bytes when every piece was shared and 1,936 bytes when small pieces were copied ([buffers design](buffers.md#copying-small-pieces)): sharing pins storage, the basis of the scarcity rule.
- **Block header size.** A 16-byte block header cost 10% on copied kilobytes against 8 bytes after the bytes, attributed to crossing glibc's 1,032-byte per-thread cache size ([buffers design](buffers.md#measurements)): the reason the storage kind lives in the handle, not the block.
- **Fan-out.** A WebSocket message of 64 KiB or 1 MiB sent to 1, 16 or 256 connections as one piece costs 46–51 ns a connection with no allocation, against 1.5–3.2 µs and 420 µs encoding and copying it for each, recorded in base-http's `benchmarks/websocket/results/owned-20261221`, from #130. In `benchmarks/websocket/results/built-20261222`, a message the server built takes 46–49 ns a connection and a decoded one kept with its header 44–50 ns; a reassembled message takes 45–48 ns at 2049 bytes, sent whole in its block, and 75–79 ns from 2050 bytes, sent as block and rest, neither allocating, the difference not isolated. Before the header machinery, giving the header and an owned payload cost an allocation per connection, 30 ns of 44, as body-frames.md records in its decision "One message, kept with `into_owned`", without a separate results directory. On hana on 2026-12-22, in base-http's model worktree's `benchmarks/websocket/results/model-20261222` (`claim1-summary.md`), a header written for each connection before the shared payload, as two segments, took 67–76 ns a connection in the aligned build, against 46–53 ns for #130's one piece and 76–83 ns for its block and rest, with no allocation; [claim 1](#measurements-of-the-design) has the detail.
- **Borrowed and owned.** With a payload able to own, reading a message through `event` took 194 instructions against 160 when it was `Copy`, measured locally and recorded in body-frames.md; on hana, small messages read borrowed after `decode_message` took 18.3 ns against 13.3 for 16 bytes, 38% more (`owned-20261221`). A fenced token carried in the borrowed message grew `Bytes` from 24 to 48 bytes and made reading 16 bytes 46% slower, 19.0 ns against 13.0, recorded in body-frames.md's "Not taken: a fenced token".
- **One block for header and payload.** Keeping a decoded 16 KiB message the input did not share takes 2.0 allocations against 1.0, 320–470 instructions more and 1–5% more time, since #130's framed copy joins header and payload in a vector kept behind an `Arc`. base-http's body frames design records it, under "Messages an application builds, sent as one piece", as a known cost on base-buffer 0.2.0 that this design removes. One block for both, `SharedBytes::copy_from_slices` in base-buffer #7, closed unmerged, took it back to 1.0 allocations, measured on hana on 2026-12-22 and recorded in the buffers design on base-buffer's `copy-from-slices` branch, local only, kept in `~/Developer/base-rs/base-buffer`.
- **Zero-copy and registered sends.** In base-scheduler's [`benchmarks/buffers/pipeline.md`](https://github.com/base-rs/base-scheduler/blob/main/benchmarks/buffers/pipeline.md), io_uring's fixed zero-copy send against ordinary sends over a physical network, one connection, stop and wait, gave median throughput ratios of 1.004 at 64 KiB and 0.989 at 128 KiB, and no repeatable CPU saving, the CPU variation unexplained. In [`registered.md`](https://github.com/base-rs/base-scheduler/blob/main/benchmarks/buffers/registered.md), fixed registered buffers improved direct writes by 33–36% at 64 KiB with one operation in flight, gave no gain at depth 16, and slowed the cached-file and large TCP cases. Neither establishes a general result; both say zero copy is a choice, not a rule.

### Measurements of the design

Planned before the design was committed to, with targets the user agreed on 2026-12-22, and run on 2026-12-22 and 23 on hana, an Intel Xeon E3-1240 v6. The prototype exists only to settle the design: local worktrees and branches, unsigned local commits, no pull requests or releases, kept in place where the results live.

- **base-buffer**, worktree `~/Developer/base-rs/base-buffer-model`, branch `buffer-model-proto`, from `e82bc84`, the published 0.2.0's code. It has owned segments in `SharedBytesList` as a `Segment::{Owned, Shared}`, with `StreamBuffer::split_owned`, `OwnedBuffer::with_room` and `prepend`, `SharedBytesList::push_owned` and `push_owned_front`, with `front()` returning a `Segment`, and `contiguous(n)`. `--cfg list_two_inline` keeps two segments inline, and `--cfg owned_uncounted` drops the count, for measurement only. The storage-kind enum is on its own branch, `buffer-model-kind`, in `~/Developer/base-rs/base-buffer-kind`, against `buffer-model-kind-base`.
- **base-http**, worktree `~/Developer/base-rs/base-http-model`, branch `buffer-model-proto`, from #130's head at `d9dea7c8`.
  - `BodyBuffer` keeps own data before a given piece as an owned segment.
  - The features `model-send` and `model-prepend` change how `session::write_message` sends an owned message.
  - The fan-out harness gains `FANOUT_VIA=http1` and `http1-chunked`, through base-http1's imperative body writer over an in-memory stream that counts slices and spills, and a `built-room` mode.
  - The baselines are `base-http-model-r20` (#130 with the same harness), `base-http-model-k` (the storage-kind enum alone), `base-http-model-main` (`fdc805af`) and `base-http-model-inline` (the user's inline `SharedBytes`, unsound for owned I/O, reference only).
- **The fixes**, branches `buffer-model-at` (`base-http-model-at`), a body buffer whose own data may precede its given data, on the model's list, and `buffer-model-at0` (`base-http-model-at0`), the same on base-buffer 0.2.0.

| Build | What it is |
| --- | --- |
| `main` | base-http `main` at `fdc805af` |
| `r19` | #130 as last run on hana, `bc1c757f`, reused for continuity |
| `r20` | #130's head, `d9dea7c8` |
| `m`, `m2`, `m2u` | the model as first prototyped, with two segments inline, and without the count |
| `inlm` | the user's inline `SharedBytes` sending as `m` does, reference only |
| `p` | the model keeping the header written before a payload as one piece |
| `k` | `r20` with the storage-kind enum alone |
| `at`, `at0` | own data in front of given data, on the model's list and on base-buffer 0.2.0's |

**Targets, agreed by the user on 2026-12-22.**

- **No regression.** Every bodies, session and fan-out case within noise of its baseline. "Within noise" means the five runs' ranges overlap. A case apart in one build kind only, with the same instruction count, is code placement; apart in both is a regression.
- **Fan-out.** Two segments at or below `r20`'s one-piece path for decoded, built and adopted messages, from 2049 B, to 1, 16 and 256 connections. Reassembled messages at or below the whole-block path. No allocation per send. No spill through base-http1's writer with raw framing.
- **Read paths.** `as_slice`, deref and `data` compile to the same instructions as 0.2.0's, and session instructions a message are no more than `r20`'s.
- **Prepend.** One segment by headroom costs no more than two to one connection, and building in headroom costs less than `built`'s copy from 2 KiB.
- **`contiguous(n)`.** Reported, without a target.

**Procedure.** Hold `/tmp/base-benchmark-host.lock` throughout, stop falcon under a trap that restarts it and confirm `falcon: active` afterwards, and pin to CPU 3. Build default and aligned, with `-x86-branches-within-32B-boundaries`. Run five rounds alternating between builds, each case in a process of its own. Report median [min–max], change and apart or overlap, with `perf stat` instructions once per case.

**Claim 1, results on hana, 2026-12-22.** Run as planned, from 15:01 to 16:25 under the host's lock, with falcon stopped and `falcon: active` confirmed afterwards. Recorded in base-http's model worktree (`base-http-model`, branch `buffer-model-proto`) under `benchmarks/websocket/results/model-20261222`: `claim1.sh`, `claim1.log`, the JSON lines in `fanout/`, every case in `tables1.md` and the summary in `claim1-summary.md`. Cases ran 0.5 s each, not the earlier rounds' 1 s, to fit the matrix. `r19`'s binary, rerun with its own harness, reproduced its recorded `built-20261222` figures, one piece at 45.5–47.6 ns and block and rest at 75.1–77.8 ns, so the runs are comparable.

At 16 connections, aligned, gathered, nanoseconds a connection, median [min–max] of five runs:

| Message | Size | `r20` | `m`, two segments | `m2`, two inline | `inlm`, no atomics | `m` against `r20`'s one piece |
| --- | --- | --- | --- | --- | --- | --- |
| decoded (`shared`) | 2049 | 46.8 [45.2–48.6] | 70.8 [69.2–72.3] | 68.1 [67.0–69.5] | 70.7 [68.7–71.3] | +51%, apart |
| decoded (`shared`) | 1 MiB | 48.4 [46.6–48.8] | 71.8 [69.2–73.1] | 68.3 [67.5–69.7] | 70.7 [68.3–71.7] | +48%, apart |
| `built` | 64 KiB | 48.3 [44.5–48.5] | 71.8 [69.0–72.3] | 69.3 [67.9–71.8] | 69.9 [69.1–70.2] | +50%, apart |
| `adopted` | 64 KiB | 78.5 [76.9–80.5], block and rest | 67.1 [66.6–69.3] | 66.0 [64.0–67.3] | 66.6 [65.5–68.5] | +40%, apart; −15% against `r20` itself, apart |
| `assembled` | 64 KiB | 77.8 [73.7–80.2], block and rest | 68.3 [65.8–70.3] | 66.7 [64.4–67.0] | 66.0 [65.3–68.8] | +43%, apart; −12% against `r20` itself, apart |

- **Fan-out target: not met.** At every size from 2049 bytes and to 1, 16 and 256 connections, in both build kinds, `m` is 35–57% above the one-piece path, apart in every case: 38–57% aligned and 35–55% by default. It is 10–15% below `r20`'s block and rest for `adopted` and `assembled` from 2050 bytes, apart in all but one case. No case allocated in any build.
- **Where the cost is.** Profiled locally on 2026-12-22 and confirmed by hana's claim-1b run, both below. `inlm`'s overlap with `m` did not show that the handle is free: its inline handle has costs of its own. Eliminating one piece at a time puts about 50 cycles a send in the owned handle's count, about 30 in splitting the own data into a list entry, and nothing net in the header's copy or the second slice. `m2`'s two inline slots save up to 5 ns gathered, and nothing measurable through base-http1's writer.
- **Through base-http1's writer**, whose own work is added to every path: one piece took 109–122 ns, `m` 122–142 ns, 8–21% more and apart in almost every case. Block and rest took 137–152 ns, against which `m` is 7–12% less. Fixed framing sent 1 or 2 slices a write and chunked framing 3 or 4; no write spilled the writer's six inline slices.
- **Copied sizes**, 16 B to 1 KiB: `m` was apart and slower than `r20` in 31 of 168 cases, by up to 11% (about 2 ns) at 16 bytes aligned, and up to 8% faster at 16 and 125 bytes in the default build. Counted locally, it runs 1–5 more instructions a send: mostly code placement, with a few instructions from the list's `Segment` enum, not isolated further.
- **What it changed.** The second segment proved cheap once it is a range of the writer's own storage, as the profile and claims 1b and 1c below show; its cost here was the list's handle and split.

**Claim 1's cost, profiled, 2026-12-22.** Asked by the user after claim 1: whether a second segment is inherently expensive or just our list. Counted exactly with `perf stat`, locally, decoded 64 KiB to 16 connections, nanoseconds, instructions and cycles a send. Sampled attribution proved unreliable: samples skidded past each `lock` instruction, charging the payload's count to whatever followed it. So the cost was taken apart by elimination, each build removing one piece:

| Build | What it does | ns | Instructions | Cycles |
| --- | --- | --- | --- | --- |
| `r20` | #130's one piece | 28.5 | 407 | 151 |
| `m2` | an owned, counted handle split off the own data; two segments inline in the list | 41.9 | 562 | 223 |
| `m2u` | `m2` without the count (measurement only, unsound beyond it) | 32.4 | 503 | 173 |
| `at` | the header kept as the body buffer's own data in front of the given payload: no split, no handle, one list entry, two slices | 27.0 | 450 | 144 |

For adopted messages, which #130 sends as block and rest, the figures were `r20` 44.5 ns and 238 cycles, `m2` 39.4 ns and 210 cycles, `m2u` 30.4 ns and 162 cycles, and `at` 28.9 ns and 154 cycles.

So the count costs about 50 cycles a send: the increment, the decrement on drop and the uniqueness check on clear. Splitting the own data into a list entry costs about 30 more: building the handle, matching its enum when gathering and dropping it, and the split's state. Copying the header and the second slice cost nothing net. `at` is base-http's `buffer-model-at` branch, which passes base-http's 82 test binaries: a body buffer change on the prototype base-buffer, which gained `push_owned_front` for it; its cold path, own data after given data, also uses the prototype's `split_owned` and `push_owned`, while the fan-out path uses none of them. `at0` is the same change on base-buffer 0.2.0, a body buffer change alone with no interface change. Recorded locally only, not in a results directory.

**Claim 1b, results on hana, 2026-12-22.** `at`, `m2`, `m2u` and `r20`, run from 17:36 to 18:10 under the same protocol. Recorded in base-http's `base-http-model-at` worktree (branch `buffer-model-at`) under `benchmarks/websocket/results/second-segment-20261222`, with the summary in `claim1b-summary.md`. Over every case from 2049 bytes, to 1, 16 and 256 connections:

| Path | `at` against one piece | `m2u` against one piece | `m2` against one piece | `at` against block and rest |
| --- | --- | --- | --- | --- |
| gathered, aligned | −10% to +3%, none apart | +4% to +26%, 58 of 60 apart | +28% to +52%, all apart | −43% to −39% |
| gathered, default | −5% to +7%, none apart | | +31% to +52%, all apart | −42% to −36% |
| base-http1, fixed, aligned | −1% to +11%, 2 of 60 apart | | +8% to +21%, 52 apart | −20% to −12% |
| base-http1, chunked, aligned | +4% to +16%, 17 of 60 apart | | +10% to +23%, 58 apart | −16% to −10% |

At 64 KiB to 16 connections, aligned, gathered, the one piece took 48.2 ns, `at` 48.5, `m2u` 58.2 and `m2` 70.0. So a second segment is not inherently expensive: it costs what one piece does once the writer's own data in front is a range of its storage. On hana the count accounts for a little over half of the first prototype's gap, and the split into a list entry for the rest. The residual through base-http1's writer was not isolated. Counted locally, one more slice costs the writer's vectored path and the harness's sink about 50 instructions, in `r20`, from fixed to chunked, as in `at`, from one piece to two; not profiled further. Hana's claim-1c run measures the same body buffer on base-buffer 0.2.0's list (`at0`), whose segments are all shared, against `r20` and `at`, with the bodies and session benchmarks as regression checks.

**Claim 1c, results on hana, 2026-12-22.** `at0` against `r20` and `at`, run from 18:10 to 19:21 under the same protocol, with `falcon: active` afterwards. Recorded in base-http's `base-http-model-at0` worktree (branch `buffer-model-at0`, which passes base-http's 82 test binaries) under `benchmarks/websocket/results/second-segment-20261222`, with the summary in `claim1c-summary.md`. Over every case from 2049 bytes, to 1, 16 and 256 connections:

| Path | `at0` against one piece | `at` against one piece | `at0` against block and rest |
| --- | --- | --- | --- |
| gathered, aligned | −12% to 0%, none apart slower, 9 apart faster | −7% to +5%, none apart | −43% to −40% |
| gathered, default | −9% to +3%, none apart slower, 7 apart faster | −6% to +9%, none apart slower | −45% to −39% |
| base-http1, fixed, aligned | −6% to +6%, none apart slower | −4% to +12%, 12 apart slower | −23% to −16% |
| base-http1, chunked, aligned | −5% to +11%, 2 of 60 apart slower | −4% to +9%, 9 apart slower | −24% to −17% |

- **The fan-out target is met by `at0`**, at or below one piece in every gathered case, with no allocation.
- **Its body buffer passes the regression checks**: all 120 bodies cases overlap `main`, and none of 108 session cases is apart and slower, while 12 are faster.
- **Counts.** `perf stat`, exact for instructions and from one run each for cycles, which are indicative only, gives, a send at 64 KiB to 16 connections, decoded, 439 instructions and 179 cycles against `r20`'s 423 and 188. Adopted, it gives 409 and 176 against `r20`'s block and rest at 663 and 309.
- **`at` above `at0` throughout.** `at`, on the model's list with its owned-or-shared enum and the model base-buffer's other changes, ran about 20 instructions a send above `at0` on base-buffer 0.2.0's, and slightly above it everywhere; the enum's share was not isolated.

**The `at0`-style change built and held, 2026-12-22 and 23.** Built on base-http's main after #130 as branch `own-data-in-front`, reviewed, and measured on hana as run 23, from 22:36 to 00:39 under the lock, with falcon stopped and `falcon: active` afterwards; results on that branch under `benchmarks/websocket/results/own-front-20261223`. Against #130's merged head in the same run:
- **Fan-out over 1 KiB:** no allocation for any connection. Gathered, 10–51% less; through base-http1's writer, 1–28% less; none slower.
- **Bodies and session:** bodies overlap in all 120 cases. Aligned session cases are within −5.3% to +1.9%, none apart and slower. By default, `decode_messages` on fragmented text of 16 bytes to 1 KiB took 0.8–3.9% more than #130's, and text kept at 125 bytes 2.3% more, both apart; the rest overlapped or were faster.
- **Small sends:** gathered, of 1 KiB or less, 2–13% more, apart in 56 of 72 cases. The branch's review attributed much of this to the change taking `BodyBuffer` from 256 to 264 bytes, reproduced by adding an unused 8-byte field to #130's; that finding is not recorded in the results.
- **Batching:** counted by review, not measured, a second large message batched into one buffer took 3 allocations, and each after it 2, where #130 took none, as the branch's body frames design records.
- **Correctness:** reported by the branch's review as passing the full bar, both fuzz targets and Miri under both aliasing models; not recorded in the results.

It was held for the size cost and the batching allocations, both expected to go with own ranges anywhere in the list.

**Claims 2 to 5, results on hana, 2026-12-22.** Run from 16:26 to 17:34 under the lock, with falcon stopped and `falcon: active` afterwards. Recorded beside claim 1, with the summary in `claims2to5-summary.md` and every case in `tables2.md`.

- **Claim 2, owned segments behind `BodyBuffer`: met for bodies.** All 120 bodies cases overlap `main`: 30 cases, on the heap and pooled, aligned and default. Medians are within ±3% but for `respond-owned` at 16 MiB, bimodal in both builds. The hello benchmark was not needed. Session instructions a message are at or below `r20`'s, but for fragmented messages, 5–7 more, under 1%. Of the timings, 20 of 108 are apart, both ways; text-mixed, 8% faster aligned and 17% slower by default with the same instructions, is code placement, and the rest were not isolated. One cost showed outside the bodies benchmark. Sending one piece through the model tree's body buffer took 8–16% longer per connection than `r20`, apart: 51–57 against 46–52 ns. Locally that is 37 more instructions a send, attributed to the list holding a `Segment` enum and the model base-buffer's changes, not isolated further. A body buffer that needs no owned segments in its list ran 21 fewer instructions than the same on the model's list, counted locally, and about 20 fewer on hana (claim 1c).
- **Claim 3, storage kinds: met.** `as_slice` and deref compile to the same instructions as 0.2.0's in hana's builds, only field offsets differing. `SharedBytes` shrinks from 64 to 48 bytes. Clone and drop are 3–9% faster for heap blocks, vectors and static bytes, and 18–19% faster for pool views, through an `Arc` stand-in for the pool's state. Session instructions are at or below `r20`'s. Fan-out `shared` overlaps or is faster in all but one case: 125 bytes to 16 connections, aligned, 12% slower, overlapping by default.
- **Claim 4, headroom prepend: met to 16 KiB.** A message built in a segment with headroom, its header prepended once, goes to one connection as one segment in 54–57 ns, against 72–74 ns for the model's two segments as first prototyped. To many connections it costs what the framed copy's one piece does. Building it costs 26% less than `built`'s framed copy at 2049 bytes and 12% less at 16 KiB, and overlaps it at 64 KiB and 1 MiB, where copying the payload dominates. It takes one allocation against two, and saves the application's own copy into a vector, which the harness does not count.
- **Claim 5, `contiguous(n)`: reported.** A 2-byte header takes 4.3 ns in one region and 5.6–5.8 ns from a list, 30–33% more. Splitting one header in 32 across segments adds 0.2–0.7%. The list's walk costs about 1.3 ns a unit; copying across a boundary costs almost nothing.

## Decisions

Each decided by the user on 2026-12-23, accepting the design as drafted with its recommendations, but for those decided on 2026-12-24, 2026-12-25 and 2026-12-26, which say so.

### The model

Segments with headroom and tailroom, a list of them, providers declaring room from below, and the share-or-copy rule knowing scarcity, as the requirement above states: the interfaces that allow the best implementation, from headroom and scatter-gather down to the driver, with copies where a layer transforms every byte.

### base-buffer as the bottom crate

Option (b) of [layering](#layering-and-dependencies): base-buffer becomes `no_std` with `alloc`, holds the segment types, the list, the provider trait and the owned-I/O traits moved in from base-scheduler, and base-scheduler, base-kernel and base-http depend on it. Moving the types into base-scheduler would need its core made `no_std`; keeping only the traits low would leave a conversion at every boundary, as base-kernel's `Box<dyn Output>` does today.

### Names, and when they change

`OwnedBuffer`, `SharedBuffer` and `BufferList`; `SharedBytes` becomes `SharedBuffer`, `SharedBytesList` `BufferList`, `StreamBufferLoan` an `OwnedBuffer` in step 3, and base-scheduler's `FrozenBuffer` becomes `SharedLease` in the round that moves the traits, when base-scheduler breaks anyway. The base-buffer type renames come with step 1's breaking releases: base-http 0.5 shipped on base-buffer 0.2's names, without a renames-only base-buffer 0.3.

### `BodyBuffer` is `BufferList`

`BodyBuffer` moves into base-buffer as `BufferList`, named directly by base-http's body traits, without an alias, [as above](#bodybuffer-moves-into-base-buffer): it holds nothing HTTP-specific, carries buffer policy, and is needed below base-http.

### The writer's own data as ranges

`BufferList` holds shared segments, with the writer's own data as ranges of its own storage anywhere in the order; an `OwnedBuffer` with its count is made only when the data must outlive the writer's storage. A list handed to owned I/O is to be, by step 3's [targets](#step-3s-targets), itself the owner of its ranges, with no count a range; counted segments split from own data wait for base-kernel's TCP in step 5, which releases acknowledged segments singly. This governs a writer's own data; a list a transport hands up holds `Segment`s, owned or shared. Measured: own data as a range sends a header before a shared payload at one piece's cost. The model's owned-or-shared list ran about 20 instructions a send above base-buffer 0.2.0's, not isolated further from the model's other changes. A counted segment split off the own data cost, in a local profile, about 50 cycles for the count and 30 for the split.

### `StreamBuffer` stays

The reader's policy type, read size, shrinking, share-or-copy and fence, over an `OwnedBuffer`, which stays minimal: a driver's frame needs the window, not the policy.

### The order

The five steps [above](#order), each with its performance targets agreed with the user before it begins, step 1 following base-http 0.5, released on 2026-12-23, picking up the held branch `own-data-in-front`.

### Generic buffer storage moves into base-buffer

Decided by the user on 2026-12-24. Step 2 avoids a dependency cycle by moving into base-buffer whatever in base-scheduler's buffer storage is generic: the pool's leases, its frozen views and the slab they hold, which base-buffer's types hold today, with the slab's free-slot protocol and `event-listener`, default features off, `try_acquire`, and the pool's construction with `BufferPoolOptions`, as [step 2](#order) lists. `HeapBufferPool` stays, a wrapper over the slab with the waiting `acquire`. What is specific to a scheduler or a backend, such as io_uring's buffer registration for its multishot receives' provided buffers, stays in base-scheduler. The deciding test is whether it is generic.

### The list's own methods cover every segment

Decided by the user on 2026-12-24. `BufferList`'s `count`, `front` and `iter`, kept from `SharedBytesList`, cover every segment, the writer's own ranges included, and `front` and `iter` give each as `&[u8]` rather than as `&SharedBytes`. The names were revised on 2026-12-26: `count` and `iter` went, and `segments` and `front` stay ([below](#the-lists-segments-and-front)).

### Breaking changes that improve the design or performance

Decided by the user on 2026-12-24: breaking changes are fine when they improve the design or performance. So `fence`'s `prefix` parameter, unused once #130's header machinery goes, is removed in step 1's breaking release rather than kept.

### What this supersedes in the buffers design

These [buffers design](buffers.md) records stand until the step that implements this design's replacement for them, which then revises them. The rest, among them initialized memory, reading through a closure, lazy shrinking and its values, adopting vectors, compacting, clearing, unwind safety and bounded retention, carry over unchanged as `StreamBuffer`'s, whose policy step 3 keeps when it rebuilds it over an `OwnedBuffer`:

- **"Scheduler primitives stay unopinionated"** (2026-12-14): base-scheduler adds no buffer type or trait method. Buffer policy stays out of the scheduler, but the owned-I/O traits, and the pool's leases, frozen views and slab, which it keeps by this record, move out of it in step 2, and its stream writers gain `reserve`, a provided method declaring none by default, in step 3.
- **"A separate crate, `base-buffer`"** (2026-12-14): base-buffer sits above base-scheduler and depends on it. It becomes the bottom crate in step 2, which also supersedes the reasons the buffers design gives for it, in its introduction, "above base-scheduler", and its Rationale's "A separate crate", using the scheduler's `IoBuf` traits and pool directly.
- **"Names"** (2026-12-13, kept): `StreamBuffer`, `SharedBytes`, `StreamBufferLoan`, and `SharedBytesList` for the list. `SharedBytes` and `SharedBytesList` become `SharedBuffer` and `BufferList` in step 1, and `StreamBufferLoan` becomes an `OwnedBuffer` in step 3; `StreamBuffer` keeps its name.
- **"Loans now"** (2026-12-14), **"A buffer over a loan"** (2026-12-18) and **"Lending to one buffer again"** (2026-12-20): `lend`, `lend_up_to`, `restore`, `From<StreamBufferLoan> for StreamBuffer`, `take_loan`, `lend_to` and `restore_from` lend and take back a `StreamBufferLoan`. In step 3 the loan is the `OwnedBuffer` of the room, and these lend and take back that. The rules that a loan is the reserved room after the data, counted and owned, stay.
- **"The lease split, in base-scheduler"** (2026-12-14): `BufferLease::split_to`, `is_unique` and `reclaim`, in base-scheduler. The methods stay, serving the pooled `OwnedBuffer`, and in step 2 the lease moves into base-buffer with them.
- **"`SharedBytes` here"** (2026-12-14): `SharedBytes` stays in base-buffer, converting from base-scheduler's frozen views without an allocation. It is `SharedBuffer` from step 1; in step 2 the frozen views it holds move into base-buffer with the pool's leases and slab, still without an allocation; and in step 3 its owners become storage kinds, a pool's views held through the provider variant, still without an allocation.
- **"A contiguous stream buffer and a list of shared bytes"** (2026-12-14): the list gathers shared bytes only. From step 1 it also holds the writer's own data as ranges of its storage, and the `SharedBytesList` the Design section describes, with its inline first segment and queue, becomes `BufferList`.
- **"The pooled interface"** (2026-12-13): kernel-chosen buffers arrive as `SharedBytes` through a list without a copy. From step 4 they arrive as scarce `OwnedBuffer`s, copied when kept beyond the call. Its `with_pool` accepting any source once a second storage kind exists comes earlier, in step 2.
- **"Sharing data handed out by reference"** (2026-12-21): pool slots and loans are not fenced, so their pieces are copied when kept. From step 3 bounded pool storage is shared while the pool has free slots, and returns to its pool on its last drop.
- **Release order**: base-buffer requires base-scheduler 0.7, whose buffer types it uses and exposes, and is released after it. From step 2 base-scheduler depends on base-buffer, and the order of releases reverses.
- **"A prefix fenced with a piece"** (2026-12-21): `fence(piece, prefix)` writes a header before a fenced piece for #130's header in place. That use goes with #130's header machinery in step 1, and `fence`'s `prefix` parameter is removed in step 1's breaking release.
- **"Copying small pieces"** (2026-12-13, kept): a piece is shared when at least 512 bytes and half of its storage, and copied otherwise. The rule stays; in step 1 base-http's copying of given pieces of 1 KiB or less, `COPIED_GIVEN`, moves into base-buffer beside it, and in step 3 it gains the scarcity class, copying scarce storage whenever it is kept beyond the call.
- **"Future directions"** (2026-12-21): a pooled block whose last holder returns it to its pool. Step 3 implements it, as bounded storage in the scarcity rule.
- **Compatibility**: base-scheduler's types are part of base-buffer's interface, and `with_pool` takes base-scheduler's pool. From step 2 base-scheduler depends on base-buffer, and `with_provider` takes any provider. Breaking changes are fine when they improve the design or performance ([Decisions](#breaking-changes-that-improve-the-design-or-performance)).

### `prepend` without room returns `None`

The layer then pushes a segment of its own before the window. Declared room makes it rare, and the fallback is always correct, where Linux's `skb_under_panic` would end the program.

### Storage kinds as an enum in the handle with a provider table

Heap blocks match inline, keeping their 8-byte header after the bytes; pool, registered, provided and device storage share one variant holding the provider's state, a slot index and a `&'static` table of `retain`, `release`, `capacity` and `class`. Measured: `as_slice` and deref compile to the same instructions as 0.2.0's, the prototype's `SharedBytes` shrinks from 64 to 48 bytes, and clone and drop are faster. Reversed for the pool's slots on 2026-12-27, which have a variant of their own, matched inline, so that sharing a slot is no slower than step 3's lease ([below](#sharing-a-pool-slot-no-slower-than-step-3s-lease)); the table stays for other providers. Revised again on 2026-12-27 by the [fan-out record](#fan-out-no-slower-than-main): the variant holds the slot's count, the provider's state and the table, the handles count every holder inline, and the table loses `retain` and `is_unique`, so it keeps `release`, `capacity`, `base`, `class` and `available`.

### The scarcity rule

Scarce storage, a driver's or io_uring's provided receive buffers, is copied whenever it is kept beyond the call that received it. Bounded storage, a pool, is shared while the pool has free slots. Abundant storage, the heap, is shared by today's size rule. Finer thresholds are set by measurement with io_uring's provided buffers first, before base-kernel's rings.

### `contiguous(n)` copies into the first segment's tailroom

Into the first segment's tailroom when it is owned, as a received segment is, and has room, and otherwise into a small segment from the provider that replaces the spanned bytes at the list's front; bounded by the caller's n, for at most a few dozen bytes. Measured: splitting one header in 32 across segments adds under 1%; the list's own walk costs about 1.3 ns a unit.

### TLS through rustls's unbuffered interface, after base-http 0.5's release

Encryption and decryption in provider segments, measured against today's buffered connection; kernel TLS later, and only where a NIC offloads it, since software kernel TLS still copies once per connection.

### Zero-copy sends are opt-in

By size and workload, since recorded measurements show no repeatable gain; the interfaces make them available without protocols choosing.

### The provider: a concrete slot pool behind a one-method trait

Decided by the user on 2026-12-25. `Provider` has one method, `slot_pool`, returning base-buffer's concrete `SlotPool`; `StreamBuffer` and `BufferList` take no type parameter, and `share_front`, `fence_slowly`, `reclaim`, `share` and `From<SharedLease> for SharedBuffer` are `#[inline]` (and `release` was, until step 2's measurements had it without, which brought fan-out to main's instruction count, as its comment records), so that the pooled paths inline across the crate boundary without LTO. Three forms were prototyped from one base moving the slab into base-buffer: `StreamBuffer` generic over its provider, the provider as a trait object, and the concrete handle, with and without the `#[inline]`s. On hana on 2026-12-24 and 25, five alternating runs of each case in a process of its own against base-buffer 0.3.0 with base-scheduler's pool, in [`results/provider-forms-20261225`](https://github.com/base-rs/base-buffer/blob/main/design/results/provider-forms-20261225/tables.md), the concrete handle with the `#[inline]`s took pooled `acquire` 13% and `fence` 60–65% less time than main, with 283–288 instructions against 341–346 for `acquire`, and level or less in every other case and in base-http's pooled bodies. The generic form's one win beyond noise was the default build's `take_front`, 3.3% faster than the inlined concrete form, with 411 instructions against its 409, so not explained by the work done and not isolated; its `acquire` took 336–340 instructions, near main. The trait object, counted locally only, lost `try_acquire`'s inlining through the call. The concrete form adds no type parameter to every type that holds a stream buffer, and costs the least on the measured paths.

### Names of the moved types

Decided by the user on 2026-12-25, as proposed:

| Name | Reason |
| --- | --- |
| `SlotPool` | A pool of fixed-size slots, "slot" being the docs' word for one; `HeapBufferPool` stays base-scheduler's pool over it, and `BufferPool` the trait for any backend's. |
| `Provider::slot_pool` | It names what it returns. |
| `BufferPoolOptionsError` | It reports on `BufferPoolOptions`, as `TimeoutError` and `SpawnError` name their domain; it replaces `io::Error`, which `no_std` lacks, and converts into one with `std`. |
| `BufferLease`, kept | The unique claim, paired with `SharedLease`; step 3 puts it behind `OwnedBuffer`, so `OwnedLease` would churn every backend for a type leaving view. Removed on 2026-12-26, with `SharedLease` and `ReceiveBuffer`, when pools began handing out `OwnedBuffer` ([below](#pools-hand-out-ownedbuffer)). |
| `SharedLease`, for `FrozenBuffer` | Decided with the model's names. |
| `BufferPoolOptions`, kept | The portable options for any backend's pool, which `BufferPooling::buffer_pool` takes. |
| `ReceiveBuffer`, with `freeze` and `Frozen`, kept | Step 3 replaces them with `OwnedBuffer::share`; renaming now would rename them twice. Removed on 2026-12-26. |
| `IoBuf`, `IoBufMut`, `IoBufSequence`, `IoBufSequenceMut`, `BufferSlice`, kept | The model keeps them as the owned-I/O contract and its generic owned range. |

### No abort in the pool or its blocks

Decided by the user on 2026-12-25. Nothing in base-buffer or base-scheduler calls `abort`. The block's reference count and the slab's reader count, raised by `Clone`, undo their increment on the cold path and then panic at their limit, so that a caught panic leaves both counts as they were. `resize` checks its size and returns an error. Blocks are allocated with their exact layouts, as boxed slices of header-sized units, so freeing and reallocating them needs no layout the code cannot reach, and the abort that guarded one went; a failed shrink keeps the block, and a failed growth panics.

### Not taken: `try_clone`

Decided by the user on 2026-12-25. A fallible clone for the two counts was not added: no legitimate caller can reach either limit, which takes about 2.1 billion live holders of one block, `i32::MAX`, or `isize::MAX` of one slot, or a leak; it would add surface to every type that clones; and adding it later is not breaking. Since the [fan-out record](#fan-out-no-slower-than-main), the limit is 2³¹ for every counted kind, slots included.

### The waiters' count needs only a debug assertion

Decided by the user on 2026-12-25, revising the same day an error from `acquire` at a limit. A waiter is counted from inside the `acquire` future after its first poll, so while pinned, and Pin keeps a pinned value's memory from reuse until it is dropped: a waiter counted forever is a future leaked with its memory. At 96 bytes for `SlotPool::acquire`'s future and 232 for `HeapBufferPool::acquire`'s, measured in a release build, fewer than 2^58 can exist on any 64-bit target and 2^29 on a 32-bit one, below the count's changing bit at 2^63 or 2^31. So a `debug_assert!` checks the bound, and `BufferPool::acquire`'s error stays `Cancelled`. The reader count differs: `mem::forget(shared.clone())` raises it without keeping any memory, so its guard stays, undoing and panicking.

### Waiting moves into base-buffer

Decided by the user on 2026-12-25, by the test of [generic buffer storage](#generic-buffer-storage-moves-into-base-buffer): waiting for a free slot is generic, so it moves into base-buffer with the slab, and `event-listener` with it; what base-scheduler adds is cancellation. The plan had kept the waiters' `Mutex<usize>` in base-scheduler, but `Mutex` is not in `core`. So the waiters' count is an `AtomicUsize` in base-buffer, with its top bit, `CHANGING`, set while the first waiter arriving or the last leaving flags or unflags every free word's waiting bit; others spin until it clears. That keeps the free words' protocol, notifying only while someone waits, without `std`, and removes the lock's `unwrap`. `SlotPool::acquire` waits through `event-listener` without cancellation; `HeapBufferPool::acquire` checks its `Cancellation`, tries once, then polls the cancellation before the wait, as before. The step's independent review found the protocol sound: the first waiter's flagging is a read-modify-write on each word, so a return either sees the waiting bit and notifies, or comes earlier in the word's order, where the waiter's following `try_acquire` sees it; a leaving transition cannot overlap an arriving one; and nothing awaits inside a transition. Tests cover a waiter arriving during another's transition, and a notified waiter dropped or cancelled passing its slot on.

### Interrupt handlers never return slots

Decided by the user on 2026-12-25, on the step's review, which found that without `std` `event-listener` guards its list of waiters with what its source calls a "Dangerous spinlock for when neither std nor critical-section are enabled" (`src/intrusive.rs` in 5.4.2), and that the waiters' `CHANGING` transition spins the same way, so a handler dropping a lease while the code it interrupted held either would spin forever. The review recommended a `critical-section` feature; the user decided instead that busy-waiting in an interrupt handler is wrong, and so is waking other tasks from one, since a wake runs arbitrary executor code. So interrupt handlers never return slots, in every build: a handler records completion, such as the descriptors up to N done, and a polled task drops the leases, as Linux's NAPI does. base-buffer adds no `critical-section` feature and keeps its protocol; `SlotPool`, `BufferLease`, `SharedLease` and the crate's `no_std` notes state the contract, and that without `std` the spinlock and `CHANGING` can spin briefly between tasks while a holder is preempted, over sections of a few instructions, which is not a deadlock. base-kernel enforces the contract at compile time, as [step 5](#order) records.

Corrected on 2026-12-26 by the PR review: `event-listener` runs the notified waiters' wakers while holding the list, so the sections include them, and a waker that within `wake` returned a slot of the same pool, or polled or dropped a pending `acquire` of it, would take the list again and never return, with `std` or without, as base-scheduler 0.7's pool would. The contract adds that a woken waker only schedules its task, stated where the interrupt contract is. Replaced the same day by the fix, [below](#wakers-run-outside-the-waiters-list).

### Wakers run outside the waiters' list

Decided by the user on 2026-12-26, replacing the rule [above](#interrupt-handlers-never-return-slots) that a woken waker only schedules its task: the pool wakes waiters after releasing their list, as Tokio's `Notify` does, so a waker may return a slot of the same pool, or poll or drop a pending `acquire` of it, within `wake`, in every build. `event-listener` runs wakers while holding its list and has no way to wake outside it, so base-buffer keeps its own list in place of it, and no longer depends on it: a list of nodes, each in its pinned `acquire` future, so waiting still allocates nothing, behind a `std::sync::Mutex` with `std` and a spinlock without. A return takes the first node off the list and its waker with it under the lock, marks it notified and wakes it after releasing the lock; a waiter clones a new waker outside the lock, installing it under the lock, and drops the one it replaces after releasing it, so the lock is never held across executor code, and the spinlock's sections are a few instructions again. A notified waiter dropped before seeing its notification passes it on, as `event-listener`'s did, which is only a spurious wake for the next if it took a slot in the same poll; one polled through another waker keeps its place, swapping in a clone of that waker made outside the lock, so a panicking waker clone or drop leaves the list intact. Tests reproduce the three hangs the step's PR review found, a waker that returns a slot, completes the woken `acquire`, or drops another pending `acquire`, with and without `std`: on `main` each hangs, and here each completes. Counted locally with `perf stat`, a return, with or without a waiter counted, and a lease cycle cost what they did, or less: an exhausted `acquire` woken by a return took 561 instructions against 862, and a return while a waiter is counted 135 against 179; `acquire` with a slot free took 131 against 129, and base-scheduler's `HeapBufferPool::acquire` 155 against 152, from register allocation in the poll's prologue, since no waiter, lock or atomic code runs on that path, the futures' sizes unchanged at 96 and 232 bytes. The user accepted that cost the same day, with the waiting paths about a third cheaper, to be timed in step 3's end-to-end proxy runs, which acquire pooled slots. The interrupt contract stands: leases are still dropped in task context only, since a return still wakes a waiter, running its waker.

### Step 2's `text-mixed` and small unkept session times are code layout

Decided by the user on 2026-12-25, on step 2's hana rounds ([first](https://github.com/base-rs/base-buffer/blob/main/design/results/step2-hana-20261225/readme.md), [follow-up](https://github.com/base-rs/base-buffer/blob/main/design/results/step2-followup-20261225/readme.md)). The WebSocket session's `text-mixed` cases, 16 B to 1 MiB, ran 7 to 10% slower on the branch in one build kind: the default build in the first round, the aligned build in the follow-up. Their instructions are main's within 0.01%, and the front-end counters place the difference in the decoded-uop cache: per 1 KiB message, main's aligned build delivered 1052 uops from the legacy decoder with 288 cycles of switching penalty in 3562 cycles, while the branch's aligned build and both default builds, main's included, delivered about 1420 with about 481 cycles of penalty in about 3900. So the cost is where the validation loop lands, not work step 2 adds, and is accepted. The small unkept sessions, `binary` and `text` at 16 and 125 B, ran 7 to 9% slower on the branch in the follow-up's default build only, with main's instructions (`binary/16`: +0.01 a message); that is recorded as likely the same, inferred from the instruction counts, not yet from counters.

### Step 2's small kept session times are code layout

Decided by the user on 2026-12-26, on step 2's [diagnostic round](https://github.com/base-rs/base-buffer/blob/main/design/results/step2-diagnostics-20261226/readme.md). With the block's header stepped to in units ([search](https://github.com/base-rs/base-buffer/blob/main/design/results/step2-block-20261226/readme.md)), the kept sessions count main's instructions, on hana's compiler too: `binary-kept/16` 373.04 a message against main's 373.02, where the branch before the fix counted 377.04. In the default build, `binary-kept/16`, `text-kept/16` and `text-kept/125` still ran 3 to 6% slower than main, and the branch before the fix as slow in that round, though within 1% of main in the follow-up with the same code. The front-end counters place it in code layout, as with `text-mixed` above: per `binary-kept/16` message the fixed branch delivered 182 uops from the decoded-uop cache against main's 200, 164 from the legacy decoder against 149, and missed the cache 6.3 times against 2.9. So it is accepted, and the block fix stays; in the aligned build all four cases were within −1.2 to −0.2% of main.

### Step 2's 1 KiB fan-out in the aligned build is not reproduced

Decided by the user on 2026-12-26, on the same round. Fan-out's 1 KiB sends to 16 and 256 recipients, which the follow-up timed 1.7 to 3.5% slower on the branch in the aligned build, counted 2 fewer instructions a send and −1.1 to +1.9 cycles against main's 153 to 214: −0.7 to +0.9%. 4 KiB aliasing rose in some (`assembled/1024/16` 20.4 to 26.0, `shared/1024/256` 16.4 to 24.9 a send) without moving the cycles. It is accepted as not reproduced, with these counters.

### Open: step 2's `adopted` fan-out in the default build

Recorded by the user's decision on 2026-12-26 as an open miss, not accepted, to revisit with higher-level, real-world workloads; step 2 released with it open, and step 3 carries it, bounded and timed each round ([below](#step-3s-targets)). In the [diagnostic round](https://github.com/base-rs/base-buffer/blob/main/design/results/step2-diagnostics-20261226/readme.md), fan-out's `adopted` sends of 16 KiB and 1 MiB to 16 and 256 recipients took 4.2 to 5.3 cycles a send more on the branch than main's 124.6 to 129.9, +3.3 to +4.2%, while counting 2 instructions a send fewer. The difference is in stores draining: store-buffer-full stalls rose from 2.3 to 5.0 a send to 6.3 to 16.0, and memory-bound stall cycles by 3.9 to 5.8, while L1 and L2 misses, 4 KiB aliasing, store-forward blocks and machine clears stayed as main's. `shared` and `assembled` at the same sizes showed the same rise in store-buffer stalls with cycles within −0.5 to +1.8 a send. Whether the branch performs more stores or the same stores land worse was not measured.

### No inline bytes in segment types

Segments are `IoBuf` and must keep their bytes where they are when the handle moves. A type holding small bytes inline, if ever wanted, is separate and copied into stable storage before owned I/O.

### HTTP/1's cost a slice is profiled

Each extra slice through base-http1's writer costs about 50 instructions, counted locally, which may account for two segments' residual there with chunked framing; the cause was not isolated. HTTP/1 chunks, HTTP/2 frames and TLS records add slices under the model, so the writer's vectored path, `batch_slices`, `send_vectored` and `IoSlice::advance_slices`, is profiled against an agreed target before the model's framing lands.

### Pools hand out `OwnedBuffer`

Decided by the user on 2026-12-26: "That seems reasonable to me." `SlotPool::try_acquire` and `acquire`, and base-scheduler's pools, return an `OwnedBuffer` whose window is the whole slot, built directly at acquire rather than converted from a lease. `BufferLease`, `SharedLease` and `ReceiveBuffer` were to become internal; once pools return `OwnedBuffer` nothing in the crate uses them, so they are removed. A lease's `split_to`, `is_unique` and `reclaim` are `OwnedBuffer`'s `split_to`, `SharedBuffer::try_unique` and the stream buffer's own reclaiming. This reverses the 2026-12-25 [names](#names-of-the-moved-types) that kept `BufferLease` and `ReceiveBuffer`. The interface then has one owned buffer and one shared buffer, at a cost against the lease it replaces. Counted locally with `perf stat`, in instructions per iteration of a release build, step 3 against this change:

- Acquiring a slot, writing it and dropping it: 118 for step 3's lease, 200 for step 3's lease converted into an `OwnedBuffer` as its callers did, and 155 here.
- Acquiring, freezing, cloning and dropping both handles: 179 for step 3's `SharedLease`, 328 through its `OwnedBuffer`, and 263 here.
- The handle: 40 bytes as a lease, 64 as an `OwnedBuffer`.

A free slot's reader count stays 1, the count of the holder an acquire makes, so neither acquiring a slot nor returning it from its one holder writes the count; that saved 6 of these instructions.

Decided by the user on 2026-12-26, for base-scheduler: "(a) seems reasonable to me". Pools, stream readers and packet payloads use `OwnedBuffer` directly, and their associated buffer types go. The capability traits say `Buffer = OwnedBuffer` or lose the constraint, io_uring's provided buffer becomes an `OwnedBuffer`, and fake schedulers drop `type Buffer`.

The counts above are those of 2026-12-26; the next decision brought them down.

### Sharing a pool slot no slower than step 3's lease

Decided by the user on 2026-12-27: "the simplification is held until sharing a pool slot is no slower than step 3's lease path." The targets, counted locally with the same probe against step 3:

- A slot shared from an `OwnedBuffer` into a `SharedBuffer`, cloned, and both dropped, at most step 3's `SharedLease` frozen, cloned and both dropped: 179.
- A heap block's clone at most step 3's, and a heap block shared, cloned and both dropped no worse than step 3's.
- The owned reads of base-scheduler's `HeapBufferPool`, direct and through the pool trait, and acquiring and dropping a slot, re-checked against step 3's lease and reported.

Internal representations were allowed, as long as the interface stays as decided, with one owned and one shared type. Every target is met. Counted as above, step 3 and the change before this decision against it now:

| Path, instructions per iteration | Step 3 | Before | Now |
| --- | --- | --- | --- |
| A slot shared, cloned and both dropped | 179 | 263 | 177 |
| A heap block's clone | 34 | 34 | 31 |
| A heap block's clone dropped | 64 | 64 | 63 |
| A heap block shared, cloned and both dropped | 279 | 279 | 272 |
| A static buffer's clone dropped | 54 | 54 | 42 |
| A slot acquired, written and dropped | 118 | 155 | 124 |
| `HeapBufferPool::try_acquire`, read and dropped | 126 | 155 | 123 |
| The same through the pool trait | 154 | 172 | 149 |
| The same, shared, cloned and both dropped | 183 | 246 | 166 |

What it took:

- **A pool's slot has a variant of its own.** `Owner::Pool` holds the slab, a pointer to the slot's reader count and the slot's index, three words as the table's variant, so the handles keep their sizes. Cloning and dropping reach the count from the tag alone, with no table call, no comparison of the table and no bounds check. The slot's other operations are direct calls too. This reverses, for the pool's slots, 2026-12-23's [storage kinds](#storage-kinds-as-an-enum-in-the-handle-with-a-provider-table), under which pool, registered, provided and device storage shared one variant behind the table. The table and its variant stay for other providers, none of which exists yet. A stream buffer's storage is only ever a heap block, a vector it adopted, a vector a provider gave, a pool's slot, or none, never another provider's slot, so its matches leave the table's variant out.
- **Both handles drop their own owner.** `OwnedBuffer` and `SharedBuffer` hold the owner in a `ManuallyDrop`. Their drops return a pool's slot inline, do nothing for static bytes, and drop every other owner out of line, by value, so the handle's fields are read in place rather than first copied to the stack. Before, every drop went through the owner's drop glue, out of line, with the 48-byte handle copied first.
- **The clone tests for a pool's slot first, then a heap block**, each inline. Static bytes, vectors and foreign owners follow through the match. Another provider's slot is cloned out of line, so the paths before it save no registers for its table call. `Pool` is the owner's first variant after `Static`, because the compiler orders the tests by tag.
- **The lone holder writes nothing to the count.** The holder that sees the count at 1 returns the slot with no read-modify-write and no store, so returning slots does not write the cache line of counts it shares with neighbouring slots. One that decrements it to 0 after all, by a race with another holder's drop, stores 1 back before it returns the slot. That branch is a function of its own, inlined, which a unit test reaches without a race, so the coverage does not depend on one in the cross-thread tests. Folding the store into the lone holder's branch instead counted 2 instructions more and wrote the line on every return.

What is left, and why:

- **Cloning and dropping a pool's slot alone:** 34 against the lease's 32 to clone, and 54 against 47 to clone and drop. The clone saves one register for another provider's slot, whose out-of-line clone returns through the caller's return slot. The drop tests for static bytes and reads the count before its decrement, so that a holder alone returns its slot without an atomic read-modify-write, which a lease never needed. Acquiring a slot, sharing it and dropping it costs 136 against the lease's 145, which pays for both.
- **Acquiring, writing and dropping a slot:** 124 against the lease's 118, since an `OwnedBuffer` of a slot may have been split, or shared and the share dropped. Its drop tests for static bytes and reads the reader count, where a lease's knew itself alone.

Revised the same day by the [fan-out record](#fan-out-no-slower-than-main): the pool's variant holds the reader count first, every counted kind is cloned and dropped by the same inline count, out-of-line drops take the owner's words in registers rather than the owner by value, and the kinds are tested by the tag's bits rather than in order.

### Fan-out no slower than main

Set by the user on 2026-12-27, before the releases: the fan-out of a shared payload of 16 KiB or more, `shared`, `adopted` and `assembled`, to 16 or 256 recipients, at most main's 285 instructions a recipient, and `shared` of 2,049 bytes or more to one recipient at most main's 346; the targets of [sharing a pool slot](#sharing-a-pool-slot-no-slower-than-step-3s-lease) held, and no rise elsewhere in the [counts table](buffers.md#measurements). As before, a simpler interface must not cost performance, so the implementation changes, not the interface: one owned and one shared type.

Every target is met. Counted locally with `perf stat -e instructions:u`, in base-http's WebSocket fan-out benchmark built against each, instructions a recipient:

| Fan-out | Main | Before | Now |
| --- | --- | --- | --- |
| `shared`, 16 KiB to 16 | 285 | 326 | 281 |
| `adopted` and `assembled`, 16 KiB to 16 | 285 | 326 | 281 |
| `shared`, `adopted` and `assembled`, 16 KiB to 256 | 281 | 322 | 277 |
| `shared`, 2,049 bytes to 1 | 346 | 390 | 341 |
| `built`, 16 KiB to 16 | 290 | 315 | 281 |
| `shared`, 16 bytes to 1 | 304 | 309 | 301 |
| `shared`, 1 KiB to 1 | 368 | 373 | 365 |

And the targets of sharing a pool slot, with the same probes as there:

| Path, instructions per iteration | Target | Before | Now |
| --- | --- | --- | --- |
| A slot shared, cloned and both dropped | 177 | 177 | 172 |
| A heap block's clone | 31 | 31 | 29 |
| A heap block's clone dropped | 63 | 63 | 51 |
| A heap block shared, cloned and both dropped | 272 | 272 | 260 |
| A static buffer's clone dropped | 42 | 42 | 38 |
| `HeapBufferPool::try_acquire`, read and dropped | 123 | 123 | 123 |
| The same through the pool trait | 149 | 149 | 148 |
| The same, shared, cloned and both dropped | 166 | 166 | 165 |

A vector's clone dropped went from 70 to 51, and a 16 KiB vector or block given to a list and sent from 221 and 215 to 208. No row of the counts table rose.

What it took:

- **Every counted kind holds a pointer to its count first.** A heap block, a vector given as data or adopted, another provider's slot and a pool's slot each hold, as their first word after the tag, a pointer to a 32-bit count, so cloning and dropping count any of them with the same load and the same atomic, inline, whatever the kind. The pool's slot holds its reader count first, then the slab and the index. Counts are limited to 2³¹, one limit for every kind, so that the test is of the sign of the count before the increment.
- **A vector is counted as a block is.** A vector given as data or adopted is held in an allocation of its own, its count first, rather than behind an `Arc<Vec<u8>>`, so cloning and dropping it are a block's. This reverses the vector owners behind an `Arc`. `From<Arc<Vec<u8>>>` keeps the caller's `Arc` without a copy, as an owner of its own, counted by the `Arc`.
- **Another provider's slot is counted by the handles,** in a count the provider keeps for each slot and sets to 1 as it hands it out, as Linux's `ubuf_info` and DPDK's external buffers are. The table loses `retain` and `is_unique`; its other functions take the provider's state and the slot's count, which tells the slot; `release` is called once, by the last holder, with the count at 1 or 0, since a holder the count shows alone writes nothing; the provider sets it to 1 again as it hands the slot out. This reverses 2026-12-23's table of `retain` and `release`.
- **Kinds are told apart by the tag's bits.** The tag is a whole word with chosen values: static bytes are 0 and every counted kind's is odd, so static bytes are one test of the tag against zero and the counted kinds one test of a bit. Tags in ranges let the compiler merge every test into one switch, ordered as it chose, which cost one path or another 1 to 3 instructions in every order tried.
- **A clone is inline, with no call.** It counts a counted kind, an `Arc`'s owner by an inline clone it forgets, and nothing for static bytes, then copies the owner's words. Any call on the path, or a copy returned through the caller's return slot, put the clone on the stack in the fan-out, 10 to 15 instructions more.
- **A drop's last holder calls out of line with the owner's words in registers.** The shared handle tests for static bytes, which lists' headers often are, then a pool's slot; the owned buffer tests for a pool's slot first; both then test the counted kinds, and drop the rest. A slot is returned inline. A block, a vector or another provider's slot is freed out of line, and the owners behind an `Arc` are dropped out of line too, in a cold function. Both take the owner as its four words in registers, so the handle stays in registers: passing the owner by value kept a buffer returned from `try_acquire` on the stack, 14 instructions more through the pool trait, and passing it by reference cost the list paths up to 12.
- **Drops the compiler did not inline are inline.** The list's first segment and a restored loan are dropped by inline functions where the drop glue had become a call.

The lone holder still writes nothing to the count, as [before](#sharing-a-pool-slot-no-slower-than-step-3s-lease).

### A framed segment goes into a list directly

Decided by the user on 2026-12-26: "W1 is okay". `From<OwnedBuffer> for SharedBuffer` is added, and `BufferList::push` and `give` take anything that converts into a `SharedBuffer`, so a segment framed in place is pushed without a `share()`. Keeping owned entries in the list, or adopting a framed segment as the own storage, is decided later on evidence: the first if TLS in place lands, the second if WebSocket sessions mostly send one framed unit per write.

### HTTP/2 headers held in the list's own data

Decided by the user on 2026-12-26: "Yes, sure". A frame header whose length is known only after its payload is written is held as 9 bytes of the output list's own data and filled in once the length is known, as the `h2` crate does. `BufferList` gains `hold(size) -> Held` and `held_mut(Held) -> &mut [u8]`. `Held` is `Copy`, a position counted from the list's first own byte and a size, so the list counts the own bytes it removes from its front, and `held_mut` panics when the held bytes are no longer its own data. A header held for a payload that never came is removed with `BufferList::truncate`, so there is no `release`. Headroom is used only where a payload's segment already has room. Counted as above, a frame of a 4 KiB shared payload held, given and filled took 333 instructions, and of a copied 100-byte payload 293, against 451 and 604 for base-http-h2's stand-in, which staged the payload in a second list.

Superseded on 2026-12-27 by [writing each frame's header first](#no-held-headers-http2-writes-each-frames-header-first): `hold`, `held_mut` and `Held` are removed. The `h2` crate in fact writes each header once it knows the frame's size, as the evaluation found.

### No held headers: HTTP/2 writes each frame's header first

Decided by the user on 2026-12-27, on an evaluation of HTTP/2's DATA write path, when asked whether to remove held headers: "If you think so, I'm fine with it." `BufferList::hold`, `held_mut` and `Held` are removed before 0.5.0. They were never released; 0.4.1 does not have them. HTTP/2 is to write each DATA frame's header once the frame's size is known, then its payload, and never hold a header. Its one caller, base-http-h2's connection at `6df9f5a7`, holds each frame's header in its output list (`crates/http2/src/output.rs`), so it no longer builds against base-buffer until it is ported. The port needs no new interface: it can write the header for the smaller of the staged data and the frame's limit, then move the staged data with its private `move_front`. This supersedes the [held headers](#http2-headers-held-in-the-lists-own-data) of 2026-12-26, the simplification's third decision, and with them the list's count of the own bytes removed from its front, which placed held bytes.

Why:

- **Implementations that send payloads without copying them know a frame's size before its header.** Envoy, through oghttp2's `OnReadyToSendDataForStream`, which returns a length and whether the stream ends, then `SendDataFrame` with the header and that length; nghttp2's copy-free path, `NGHTTP2_DATA_FLAG_NO_COPY`, whose read callback returns a length before `send_data_callback` is given the header; and the `h2` crate, which writes the header into its write buffer once it has split the payload at the frame's limit, and chains the payload after it. None of them fills a header in afterwards.
- **Held headers suit implementations that copy every payload into one flat buffer.** nghttp2's default path reads the payload into one frame buffer for the session and packs the header into 10 bytes of headroom in front of it; h2o reserves 9 bytes in its shared write buffer and fills them after the payload; Go's `x/net` fills a placeholder in its framer's buffer. Each copies the payload at least once.
- **Base's list already has both kinds' strengths.** Headers are own data next to the previous frame's bytes, shared payloads are iovecs of their own, and many frames go in one `writev`, with no allocation a frame, where Envoy allocates at least one, for the header, and no `writev` a frame, where `h2` makes one for each large frame, since it chains only one DATA frame a flush. Knowing the size first was the missing piece.
- **Nothing else holds bytes.** No other Base crate calls `hold`: HTTP/1 does not, and neither does WebSocket.
- **Reading in place after a held header was slower for bodies that lend.** With held bytes kept writable after a lending read, as the `simplify-held` branch made them, a whole frame of a body that gives a chunk and then lends cost 1,351 instructions read in place, and allocated once a frame, against 1,038 staged in the stream's own list and moved after a header written first.

The evaluation, at `/tmp/opencode/h2-data/report.md`, counted whole frames through base-http-h2's `Connection` with `perf stat -e instructions:u`, writing every 16 frames as the driver does, instructions a frame:

| Body | Size | Today, staged, header held | Size first, read in place | Staged, moved after the header | Size first, one stream lookup |
| --- | --- | --- | --- | --- | --- |
| Appending | 256 B | 863 | 701 | 822 | 382 |
| Appending | 4 KiB and 16 KiB | 971 | 818 | 863 | 500 |
| Giving, then lending | 256 B | 919 | 749 | 880 | 429 |
| Giving, then lending | 4 KiB and 16 KiB | 1,123 | 1,272, or 1,162 with a settle that shares in place | 1,038 | 953, or 843 with a settle that shares in place |
| Reading into the own room | 4 KiB | 1,918, an allocation | 896 | 1,828, an allocation | 575 |
| Reading into the own room | 16 KiB | 2,895, 0.94 allocations | 1,472 | 2,799, 0.94 allocations | 1,151 |

A body that lends is staged and moved; read in place, it costs 1,272 and an allocation a frame, or 1,162 and none with a settle that shares in place, which is not adopted here. Looking the stream up once a frame rather than four times saves about 320 instructions, more than any buffer option. End to end against h2load, the server pinned to one core on aiko, medians of three runs, 13-byte responses went from 794,000 requests a second and 15,727 instructions a request to 821,000 and 15,136 with both paths and one lookup, and 64 KiB responses from 120,300 and 27,785 to 121,600 and 26,098. hyper 1.12 with `h2` 0.4.21 served 538,000 and 98,600 requests a second, for 13 bytes and 64 KiB; nghttpd 1.71 1,441,000 and 163,100, a gap its profiles place in the driver's machinery rather than in DATA framing.

The write path itself, a body that says what it has ready, a connection that writes the header and then reads exactly that, and `BufferList::append_from` to move staged data after a header, are base-http's and base-buffer's interface changes, each to be decided on its own.

Counted with this crate's probes against `simplify`'s `9bea0cd`, no row of the [counts table](buffers.md#measurements) rose. An HTTP/2 frame with its header written first, then the payload given, and sent, costs 262 instructions for 4 KiB and 226 for 100 bytes, against 317 and 276 held and filled; written first on `9bea0cd`, it costs 264 and 227, so writing first saves 53 and 49, and the counter's removal 2 and 1. Without the counter the list is 248 bytes, and every path that removes own data from its front stores one word fewer: a header and a shared payload pushed and sent cost 256 instructions against 258, a small piece given 193 against 194, own data alone 165 against 166, a header and a shared payload pushed and cleared out of line 122 against 126, and a 16 KiB vector or block given and sent 204 against 208. In base-http's WebSocket fan-out, at its `ea47a0ae` with base-scheduler's `0d257d3`, built against each, instructions a recipient; at base-http's `813001a7`, before they were rebased, the counts are the same:

| Fan-out | `9bea0cd` | Now |
| --- | --- | --- |
| `shared`, 16 KiB to 16 | 281.06 | 276.94 |
| `adopted` and `assembled`, 16 KiB to 16 | 280.69 | 276.56 |
| `shared`, `adopted` and `assembled`, 16 KiB to 256 | 277.3 | 273.3 |
| `shared`, 2,049 bytes to 1 | 341 | 335 |
| `built`, 16 KiB to 16 | 280.69 | 276.56 |
| `shared`, 16 bytes to 1 | 301 | 295 |
| `shared`, 1 KiB to 1 | 365 | 359 |

The targets of [sharing a pool slot](#sharing-a-pool-slot-no-slower-than-step-3s-lease) and of the [fan-out](#fan-out-no-slower-than-main) still hold: the counts table's rows for the pool and the handles are unchanged, and the fan-out fell. base-scheduler's `HeapBufferPool` rows were not counted again, since nothing they run changed.

The branch `simplify-held`, which kept held bytes writable after `own_mut` moved them, at its `d5caa6d`, is not shipped, and stays as it is. Its settle, which takes the own data it moves as one piece and walks only the queue's back, is a candidate for a later change of its own, internal and not breaking: `own_mut` on a list keeping messages queued cost 843 instructions a message at 256 queued, against 5,377, and 843 against 19,201 at 1,024. WebSocket writers that keep messages queued gain from it whether or not held bytes exist.

### Loans: `lend(limit)`, `restore`, `lend_to` and `restore_from`

Decided by the user on 2026-12-26: "Sure". `lend(limit)` replaces `lend_up_to` and the `lend` without a limit. `restore`, `lend_to` and `restore_from` stay, and `take_loan` and `From<OwnedBuffer> for StreamBuffer` are removed. The WebSocket session already lends with `lend_to`, `restore_from` and `clear` alone, 3,110 fallback runs in its suite, all restored in place. This partly reverses 2026-12-18's "minimal pair" in the [buffers design](buffers.md#a-buffer-over-a-loan), `From<StreamBufferLoan> for StreamBuffer` and `take_loan`; the conversion may return if tunnels need a stream buffer over an arbitrary `OwnedBuffer`.

### `share(bytes)`

Decided by the user on 2026-12-26: "Okay". `StreamBuffer::share` takes the bytes alone and drops `before`, since no WebSocket session path needs `before` above 0.

### The list's segments and front

Decided by the user on 2026-12-26, revised the same day after checking Rust's precedent: "Yes". `segments()` stays, as `str::chars` and `bytes` do, since `len()` counts bytes, and so does `front() -> Option<&[u8]>`, as `VecDeque::front`. `iter()`, `data()` and `count()` are removed: `segments().len()` is exact. `data_mut()` becomes `make_contiguous()`, as `VecDeque::make_contiguous`, because `BufferList::data` meant the front segment while `data_mut`, `StreamBuffer::data` and `OwnedBuffer::data` mean all the data. `IntoIterator for &BufferList` stays. This reverses the 2026-12-24 [names](#the-lists-own-methods-cover-every-segment), and base-http's calls of `data()` and `data_mut()` change.

### `advance` and `truncate`

Decided by the user on 2026-12-26: "Sure". `advance(n)` and `truncate(length)` on `StreamBuffer`, `OwnedBuffer`, `SharedBuffer` and `BufferList`. `consume` and `trim` are removed, since the standard library's `trim` means whitespace; `prepend` and `append` stay. Approved by the user the same day: `truncate` does nothing when `length` is not shorter than the data, as `Vec::truncate` does, on all four types, so `OwnedBuffer::truncate` no longer panics there.

### Storage classes and the lower layer internal

Decided by the user on 2026-12-26: "Yes, that's fine, or feel free to fold them in, if they can improve performance." `Class`, `OwnedBuffer::class`, `SharedBuffer::class`, `SharedBuffer::as_mut_slice` and `Layer::below` are internal or removed, and `SharedBuffer::try_unique` covers `as_mut_slice`. `BufferPoolOptions::validate` stays public, matching base-http's and base-pool's options types. `Class` returns, without a breaking change, when step 4 lets providers declare a class.

### Names: `payload_size_limit`, `with_room`, `buffer_count` and `reservation`

Decided by the user on 2026-12-26:

- "Okay, payload_size_limit": `Reserve::unit` and `Layer::new`'s `unit` become `payload_size_limit`. Also considered: `payload` and `payload_limit`.
- "sure": `OwnedBuffer::with_room(headroom, tailroom)`, with `with_capacity` unchanged.
- "Yes, buffer_count seems acceptable to me": `SlotPool::capacity()` and base-scheduler's `BufferPool::capacity()` become `buffer_count()`. `SlotPool` and `BufferPool` keep their names, and `BufferPoolOptions { buffer_count, buffer_size, alignment }` stays, as every pool's shared configuration.
- "a makes sense to me": `Provider::reserve()` becomes `reservation()`, returning `Reserve` renamed `Reservation { headroom, tailroom, payload_size_limit }`, as `metadata()` returns `Metadata`, with `NONE` and `above` moving with it. `StreamBuffer::reserve(room)` keeps `Vec`'s meaning. The documentation's first line says a reservation describes room and holds no claim.

### Step 3's targets

Decided by the user on 2026-12-26, before the step's implementation except where an entry says otherwise, on a draft of its targets read from base-buffer 0.4.0 (`5aa292d`), base-scheduler 0.8 and base-http 0.6 (`81d270d6`). The draft's target 8 predates the [waker fix](#wakers-run-outside-the-waiters-list), merged as `0dc618f` the same day, and is corrected here for it. Where the user agreed a target of the draft, its thresholds are the draft's, restated here.

- **The gate is end to end, beside the in-process analysis.** Step 3 passes when, against main, base-http's end-to-end benchmarks are within noise and use no more user instructions a request: hello, every backend, `base-native`, `base-iouring` and `base-tokio` with `hyper-tokio` as the control, with connections scoped and spawned (`http-closed` and `http-closed-placement` under base-benchmark); the client benchmark, HTTP and HTTPS at 1 and 32 connections; and the client benchmark's proxy mode in the ten cases of its 2026-12-15 record, with heap and with pooled storage. Within noise, as the draft defined it: for the client and the proxy, the five samples' ranges overlap main's, the rule of 2026-12-22; for hello, the median difference lies within the layout replica's range of main, with the rounds worse reported. Instructions, counted by `perf stat` on the server, client or proxy, are no more than main's beyond main's own spread, three repeats of main for hello; the proxy's pooled instructions also equal its heap's, as on 2026-12-15. In the user's words, "end to end benchmarks are a good gate but they shouldn't replace detailed analysis": every round also runs the in-process analysis, the WebSocket session, fan-out and bodies benchmarks, instruction counts and the storage's placements, reported with the gate's results rather than only on a miss. A miss in the analysis, such as instructions above main's in a session case, does not hold the step: it is reported with its numbers and its likely cause, and the user decides each one, as in steps 1 and 2. This follows from the same decision of 2026-12-26, which made the end-to-end benchmarks the gate and the analysis what is reported beside it, in place of the draft's proposal that its targets 13 to 15, the session, fan-out and bodies, gate the step.
- **The baseline is current main, measured fresh.** base-http's main, on base-buffer 0.4, measured on hana in rounds alternating with the branch, in the aligned and default builds, under the full procedure of steps 1 and 2 ([above](#measurements-of-the-design)); no earlier record serves as the baseline. Decided by the user on 2026-12-26, once base-buffer 0.4.1, the [waker fix](#wakers-run-outside-the-waiters-list), was released, and amended the same day: the gate compares the step's branch with base-http's main resolved to base-buffer 0.4.1, which its requirement of 0.4 admits, and to base-scheduler 0.8.1, so that both sides build the same scheduler: the branch's base-scheduler, rebased onto 0.8.1 (`1befba0`), carries the five Native and selector changes made since 0.8.0, which 0.8.0 lacks and which would otherwise be timed as step 3's. The waker fix is compared apart, as main on base-buffer 0.4.1 against main on 0.4.0, both on base-scheduler 0.8.0, the newest that 0.4.0 admits, in the proxy's pooled cases only, the cases that take pooled slots. It is timed only if timing could resolve it. It could not: the fix adds 2 or 3 instructions to a free slot's `acquire` and changes a return's path only while a waiter waits, and the proxy takes its slots without waiting, through `SlotPool::try_acquire`, which the fix leaves as it was, so even at an `acquire` for each 16 KiB slot, 1 to 130 a request, it would add at most about 400 instructions to the 2026-12-15 proxy's 53,000 to 226,000 a request, 0.2%, while that record's proxy CPU ranged 1.4% to 9.9% within a set of five runs, case by case, and its pooled 1 MiB upload ran 290,000 user cycles a request in one set and 260,000 in another. So in place of the fix record's promised end-to-end timing, which could not resolve a change that size, the pair's user instructions a request are counted, with their spread. Counted on 2026-12-26 on aiko, a Zen 5 host, rather than hana, since instructions do not depend on the host's timing ([results](results/step3-waker-count-20261226/readme.md)): at concurrency 1, where repeats agree to within 1 to 713 instructions apart from the host's outliers, the pooled proxy moves by −102 to +225 instructions a request, −0.02% to +0.11%, and at concurrency 32, where repeats spread by 5 to 10,074, every case's ranges overlap but hello's, 23 more, as at concurrency 1. Neither the upload's +225 nor hello's +23 is pool work: no request runs pool code differently, only each connection's pool being built and dropped differently, once, so both are how the two builds' code is generated.
- **Headroom is interface only in this step.** base-buffer builds `Reserve { headroom, tailroom, unit }` with `Reserve::NONE` and `above`, the provider's declared room, `Provider::reserve` and `Provider::allocate(n) -> Option<OwnedBuffer>`, `OwnedBuffer` with `prepend` and `append`, `StreamBuffer` over an `OwnedBuffer`, and the storage kinds. base-scheduler's stream writers gain `reserve`, a provided method returning `Reserve::NONE`. base-http moves onto the rebuilt types and keeps its framing as it is. WebSocket sessions are the first to frame in headroom, measured on the echo benchmark they bring.
- **Owned I/O hands over the whole list.** A `BufferList` handed to an owned operation is itself the owner of its own data's ranges, with no count a range; `fill_io_slices` and `buffer(index)` become linear, walking the list once. Handing over segments one at a time, counted, waits for base-kernel's TCP in step 5, which releases acknowledged segments singly.
- **Pooled completion reads are decided in step 4, by measurement,** on the io_uring WebSocket echo with a pooled input, which needs WebSocket sessions: restoring in place, restoring by copy when data precedes the loan, or lending only from an empty buffer. Step 3's signatures, `lend() -> OwnedBuffer` and `restore(OwnedBuffer, n)`, must allow each. Step 3 itself restores in place and changes earlier data in place, keeping pooled loans copy-free, as the user decided on 2026-12-26, so restoring in place is the expected answer, which step 4 confirms or overturns.
- **Page-aligned blocks are planned work, after this step.** In the user's words, "page aligned blocks are a good idea in general": a policy of the heap provider in a later step, with its costs, larger aligned allocations, resident memory, and taking the page size at run time, measured when it is built, rather than waiting for a miss to justify it. They change no interface.
- **The `adopted` miss stays open, bounded.** Step 2's [open miss](#open-step-2s-adopted-fan-out-in-the-default-build) is carried through step 3, which must not widen it: as the draft bounded it, instructions a send no more than main's, with store-buffer-full stalls reported beside cycles, timed with the analysis each round and reported per case. In time, decided by the user on 2026-12-26: the miss is widened only if, in any of its four cases, the default build's 16 KiB and 1 MiB sends to 16 and 256 recipients, the branch's cycles a send above main's exceed step 2's gap for that case, with all five rounds' samples above it; step 2's gaps, from the diagnostic round's backend counters, are 5.27 cycles a send at 16 KiB to 16, 4.16 at 16 KiB to 256, 5.31 at 1 MiB to 16 and 4.56 at 1 MiB to 256. Store-buffer-full stalls are reported beside the cycles. The miss itself is decided on a broadcast over TCP, once sessions exist.
- **Interface and correctness targets,** the draft's first nine:
  1. A test in base-http stacks the reserves of a server's WebSocket frame (2–10 bytes), a client's (6–14) and an HTTP/2 frame (9), each over TLS (5 before, 17 after), over a transport declaring 12 bytes before and 126 after, and checks that `allocate(n)` yields one segment every layer frames in place with `prepend` and `append`, adding no list segment; a second runs `prepend` without room, which returns `None`, and checks the fallback segment is sent in order ([above](#prepend-without-room-returns-none)).
  2. `OwnedBuffer` is stable storage: `IoBufMut` with no inline bytes, kept out by compile-fail tests; `split_to` gives disjoint windows; `share` neither copies nor allocates, checked by an allocation-counting test; `SharedBuffer::try_unique` gives an `OwnedBuffer` back only to the last holder; Miri under both models covers handles moved during an owned operation and dropped after the backend retires it.
  3. `StreamBuffer` keeps its interface but for its loan, an `OwnedBuffer`; its and `BufferList`'s tests pass with only that change, and the seeded model check gains loans, splits and shares. `ReceiveBuffer`'s `truncate` and `freeze` become `OwnedBuffer::trim` and `share`, as the [names](#mapping-from-todays-types) plan. *Missed, accepted by the user on 2026-12-26:* four of main's tests change what they check beyond the loan's type, and a fifth what it sees, each following a decision taken for the step; the rest change only mechanically.
     - `a_slot_is_written_only_within_its_lease` becomes `a_pooled_buffer_changes_its_data_in_place_around_a_loan`, since step 3 keeps pooled loans copy-free, as the user decided on 2026-12-26 ([above](#order)). On main, changing the data while a slot's room was lent moved it out of the slot, and data restored in place before the lease's range was moved out of it by the next `data_mut`. On the branch, the data before a loan is changed in place while lent, the loan is restored in place, and the next `data_mut` changes it all in place, in the same slot, as nothing was shared from it.
     - `a_lease_compacts_its_data_within_its_range` becomes `a_slot_compacts_its_data_after_what_it_shared`, and takes a 2-slot pool instead of 1, by the [scarcity rule](#the-scarcity-rule): a pool with no slot free copies a kept piece rather than sharing it, so a 1-slot pool would no longer share the piece the test compacts after. The behaviour is main's: the data moves within the same slot to the end of the shared piece; the name follows it, the branch's slots holding no lease's range.
     - `small_parts_of_pool_slots_are_copied`, in `tests/buffer_list.rs`, takes a 2-slot pool instead of 1, by the same rule, so that the rest of the slot is shared, as on main, while the 10-byte part is copied; it checks both slots come back free after.
     - `fenced_data_is_shared_from_a_shared_borrow_and_never_written_again` lets a pool's slot be fenced while its pool has a slot free, by the same rule, as the user agreed. On main, a slot was never fenced, whatever the floor said: in a 1-slot pool, `take_front(R)` shared the slot, and the piece was not shared again from a shared borrow. On the branch, in a 2-slot pool, a slot is neither fenced nor shared while the other slot is held, `take_front(SHARE_FLOOR)` copying, and once that slot is free, `fence` succeeds and `share` shares from the slot; main's check that the piece is not shared again is gone. Loans are still never fenced.
     - `pooled_loans_take_the_lease_and_give_it_back` keeps its assertions, but the 12-byte piece it takes after the loan is restored in place, which main shared through the slot from before the lease's range, is copied on the branch, by the size rule, as any small piece is, as the user accepted; an assertion that the piece shares nothing of the slot is added.
     - Mechanically: about 30 lines of assertions on internal state are rewritten for the new representation, about 14 on the storage's state or its pool and about 16 reading `base`, such as `Storage::Lent` becoming `Owner::Slot` with `lent` nonzero, `base` becoming `base()` and `pool` becoming `provider`, checking the same states; one assertion on the `Debug` output changes from `length: 0` to `data: []`; and the seeded model check draws from 13 choices instead of 11, for loans, splits and shares, so main's seeds no longer replay the same sequences.
  4. Storage kinds: heap blocks matched inline, other storage behind the provider's table of `retain`, `release`, `capacity` and `class`; `data`, `as_slice` and deref compile to the same instructions as main's, compared in the assembly, the "`void*` + size" bound; `SharedBuffer` no larger than on main, 64 bytes, and `BufferList` at most 256.
  5. The scarcity rule, tested with a provider counting its slots: heap storage shared by today's size rule; pooled storage shared while the pool has a free slot, copied when it has none, and returned to its pool by the last holder, the slot count coming back to full; a scarce provider's segments copied whenever kept beyond the call, its ring refilled. The 16 × 64-byte channel test still keeps at most 1,936 bytes on the heap, and with a pool at most one slot a shared piece, within the pool's count.
  6. `Message<'a>`, `Bytes<'a>` and `Text<'a>` stay `Copy` with no destructor, at 32, 24 and 24 bytes, by size assertions base-http adds.
  7. No allocation where none happens today: hello a request, `tests/allocations.rs` once warm for heap and pooled lists, fan-out a connection, a pooled share; the session's allocations a message as main's.
  8. base-buffer builds and lints without default features for `x86_64-unknown-none`, and no `cfg(feature = "std")` adds a branch to a hot path of the `std` build, checked by target 4's assembly comparison. A provider's `release` runs in task context only; since the waker fix a waker may re-enter the pool within `wake`, and the fix's re-entry tests pass with pooled storage released through the provider's table.
  9. 100% region coverage in base-buffer and in base-scheduler's and base-http's changed crates, with and without features; Miri under both models, with seeds 1 to 3; Clippy and rustdoc with warnings denied; base-http's WebSocket fuzz targets.

Breaking changes are allowed, as [decided](#breaking-changes-that-improve-the-design-or-performance) on 2026-12-24, and are curated for base-buffer 0.5, base-scheduler 0.9 and base-http 0.7.

### Step 3's rounds on hana

Step 3 was measured on hana in three rounds, under the [targets](#step-3s-targets), main being base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1, in the default and aligned builds, alternating, with falcon and jellyfin stopped. Every case of each round is in [`results/step3-rounds-20261227`](results/step3-rounds-20261227/readme.md).

- **Round 1,** 2026-12-26 22:47 to 2026-12-27 05:37, step 3 (base-buffer `5e4826b`, base-scheduler `8672c76`, base-http `230dbb61`), not what would be released. hello was within noise in every variant and placement, in both build kinds, and the proxy's ranges overlapped main's in all 40 comparisons. The client had 4 of 80 paths apart and worse, −1.8% to +5.6%, each with fewer instructions and not in the other build kind. Instructions a request: the client and the proxy fewer but for one noisy proxy case at concurrency 32; hello +5 to +13 on the Base backends and +44 to +46 on `base-tokio`. The `adopted` bound widened in all four cases, +20 to +28 cycles a send and +23 instructions, the fan-out's drop cost that the [fan-out record](#fan-out-no-slower-than-main) removed. Counted locally, hello's rises are how the code is split into codegen units: with one codegen unit, no case of the gate set is above main's spread.
- **Round 2,** 2026-12-27 05:40 to 10:36, the simplification (base-buffer `9bea0cd`, base-scheduler `0d257d3`, base-http `ea47a0ae`): a miss. hello was within noise in 18 of 18 comparisons and the proxy in 40 of 40, and the `adopted` bound was not widened: 19 of 20 rounds took fewer cycles a send than main, with 4 fewer instructions in all four cases. The client had one path apart and worse, aligned, TCP, 32 connections, `base-open`, CPU a response +2.1% (8.68 to 8.86 µs), counting 543 fewer instructions; it had missed in round 1's aligned build too, by +5.6%. Instructions a request were above main's spread in hello, in the default build +16.2 on `base-native`, +15.0 and +15.4 spawned, +0.9 on `base-tokio`, and +19.1 and +19.0 on the hyper controls, and in the aligned build +15 to +19 on the `base-native` family and +1.0 on the controls; and in the aligned proxy's heap 1 MiB response at concurrency 1, +27,761, bimodal: 218,159, 255,144 and 255,343, where 10 local repeats are all about 9,000 under main.
- **The method from round 3.** Decided by the user on 2026-12-27, on round 2's miss: "Let's try (a)". Instruction counts a request use builds with `codegen-units = 1`, for main and the candidate alike; timings stay on the normal release builds. Step 3 releases only if every instruction case is at or below main's spread and the re-timed client path, `base-open`, aligned, TCP, 32 connections, overlaps main. Why: the hyper controls, which run none of Base's per-request code, rose by 19 in round 2's default build, so the default build's counts shift with how the whole binary is split into units, not with the work done a request. With one codegen unit the shift goes: counted locally, round 2 is fewer than main on every hello backend, and no case of the gate set is above main's spread.
- **Round 3,** 2026-12-27 10:48 to 12:22, base-buffer `f5e1946`, which removes `hold`, with round 2's base-scheduler and base-http. The client path overlaps main in all four ranges and is equal or better in every median: default +9.6% responses a second and −6.3% CPU a response, aligned +0.4% and −0.9%. Instructions with one codegen unit: 48 of 48 cases at or below main's spread in the default build, and 47 of 48 in the aligned build. The miss is the client's `hello/32/base-connection/False/False`, aligned: 8,874.0 against main's highest, 8,852.9, 21.1 above it and +89.5 (+1.0%) against main's median. Both builds land at two levels, about 8,400 to 8,530 or 8,780 to 8,930, main with 8,512.1 and 8,521.7, then 8,784.5, 8,790.5 and 8,852.9, the candidate with 8,408.6, then 8,787.9, 8,874.0, 8,876.4 and 8,926.9. In the same round's default build with one codegen unit the case is 38.2 under main. In the earlier rounds, counted on hana in the normal builds, it was under main in round 1's default build (−160.9) and in round 2's default and aligned builds (−187.6 and −22.3), and above main's median but within its spread in round 1's aligned build (+100.6).
- **Round 3's miss accepted.** Decided by the user on 2026-12-27: "Let go for (b)", accepting the miss as noise between two levels, which both builds show, and releasing.

**Fan-out's small sends are heap placement, not code.** Round 1 put step 3's small fan-out slowdowns down to the drop cost, and round 2 recorded them as undiagnosed and "not heap placement". Both are corrected. Diagnosed locally on 2026-12-27, Zen 5, `copy/125/1`: main 10.9 ns a send, round 2's build 15.0, with the same instructions (293 and 292) and the same stores, and with IPC 5.2 against 3.7 and store-queue stall cycles 1.0 against 31.8 a send. A frame written across a 4 KiB page boundary splits the copy's stores across pages. Allocating a set number of bytes before the connections moves the buffer's data. At the 15 page offsets where a frame doesn't cross a page, round 2's build takes 10.8–10.9 ns, as main does. At 0xfc0, where it does, main takes 18.8 ns and round 2's build 18.5. The bisection's first slow commit, `945ed39`, changes the sizes allocated before that buffer and moves its data 0x110 bytes later, onto the page end. Round 1's placement study used `FANOUT_SHIFT`, which, as measured under a debugger, leaves the connection buffer's data at the same page offset for every shift from 16 to 3600 bytes, so its eight placements were one placement for this cost. `copy/16384/1` is placement-bound the same way: main 65 or 95 ns and step 3 65 to 122 ns, by offset. Page-aligned blocks, with or without a rotating 64-byte offset, bring the small sends to main's time and cost copy/65536/16 32–46%, so no allocation change is made. hana's 2–13% at 256 recipients doesn't reproduce on the Zen 5 host and is to be checked on hana with the same sweep after the releases ([the diagnosis](results/step3-rounds-20261227/fanout-placement/readme.md)).

## Scope

The buffer types and their providers across base-buffer, base-scheduler's pools, leases and owned-I/O traits, base-http's body traits and its protocols' framing, including the WebSocket decoder and encoder, and base-kernel's TCP stack and network drivers. The [buffers design](buffers.md) describes base-buffer's current implementation, and base-http's body frames design its bodies; each step of the [order](#order) revises them to match what it implemented, until they describe this design.

## Validation

How a reviewer assesses each step against this design:

- **Stable storage.** Inspect that `OwnedBuffer`, `SharedBuffer` and `BufferList` implement `IoBufMut`, `IoBuf` and `IoBufSequence` with no inline bytes; compile-fail tests keep inline arrays out, as base-scheduler's `IoBufSequence` doctest does; Miri with both aliasing models covers moving handles during owned operations and dropping them after a backend retires.
- **Dependencies.** base-buffer builds with `--no-default-features` for a `no_std` target; `base-kernel-net`, `base-kernel-system` and `base-kernel-gvnic` depend on it and on nothing of base-scheduler's; the protocol crates name no driver or scheduler storage type.
- **Copies counted.** Allocation and copy counters per layer, in base-http's WebSocket session benchmark and in base-kernel: a fan-out send allocates nothing per connection and copies at most a header; at each base-kernel stage, owned and borrowed writes and reads copy in-kernel as many times as that stage states.
- **Room declared.** A test stacks reserves for HTTP/1 chunked over TLS over base-kernel's TCP and checks that a protocol's `allocate(n)` yields a segment every layer frames in place, with no list segment added.
- **Scarcity.** A test keeps received messages from a scarce provider and checks that they are copied and the ring refills; one from heap storage, that it is shared.
- **Borrowed views.** `Message<'a>`, `Bytes<'a>` and `Text<'a>` stay `Copy` with no destructor and no larger than today, 32, 24 and 24 bytes, checked by size assertions, which base-http does not have yet; borrowed reads measured on hana stay within noise of the step's agreed baseline.
- **Measurements on hana,** for each step, against the baseline and targets agreed with the user before it began, under the procedure [above](#measurements-of-the-design).
