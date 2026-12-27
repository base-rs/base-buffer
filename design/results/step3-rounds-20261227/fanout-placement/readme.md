# Fan-out's small sends: the cause, 2026-12-27

Local host (Zen 5, CPU 5, under the benchmark lock). Scratch builds only, no branch changed.

## Cause: the frame crosses a page, and where it lands is heap placement

`copy/125/1` copies each 125-byte frame into the connection's stream buffer at the same address every send. When those bytes cross a 4 KiB page boundary, every send splits stores across pages: the store queue backs up (store-queue stall 1 → 32 cycles a send) and IPC falls from 5.2 to 3.7, with the same instructions. This matches every counter in `fc-copy125-1.md` and `fc-flush.md`.

Moving the heap with `FANOUT_PREALLOC` (bytes allocated before the connections; `place-copy125.txt`, `place-pa-copy125.txt`), ns a send, minimum of 3:

| data's page offset | crosses a page | main | round 2 |
| --- | --- | --- | --- |
| 0xe90 (main's default) | no | 10.8 | — |
| 0x50 – 0xf50, 15 offsets | no | 10.8 – 11.1 | 10.8 – 10.9 |
| 0xf90 (round 2's default in that build) | yes | — | 14.9 |
| 0xfc0 | yes | **18.8** | **18.5** |

Main is exactly as slow as round 2 when its data lands at 0xfc0, and round 2 is as fast as main everywhere else. The code isn't slower. `945ed39` changes the sizes of the objects allocated before the connection's buffer (storage behind one owner), which moves that buffer's data 0x110 bytes later in the benchmark's heap, onto the page end. That's why the bisection pinned it to that commit, and why moving the stack, `FANOUT_SHIFT` or the block header didn't help.

`copy/16384/1` is the same kind of effect (`place-copy16384-1.txt`): main is 65 ns at most offsets and 95 ns at 0x40; round 2 is 122, 97, 91 or 65 ns depending on placement. Its +44% on this host is placement too.

## Fixes tried

| experiment | small sends | large copies | verdict |
| --- | --- | --- | --- |
| `tail` written by its own store (`exp-stlf.txt`) | no change (14.95 vs 14.81) | — | rejected; the store-forwarding hypothesis is wrong |
| blocks of a page or more page-aligned (`exp-page-aligned.diff`) | copy/125/1 −26%, copy/125/16 −20% against round 2 | copy/65536/16 +32 to +46%, copy/16384/* +2 to +5%, copy/2049/16 +7% | rejected: aligned blocks alias each other in the cache |
| page-aligned plus a rotating 64-byte colour (`exp-coloured.diff`, `coloured.md`) | same gains, within 0.4% of main | copy/65536/16 +46%, copy/16384/256 +4.5% | rejected for the same reason; it also fails `tests/failed_growth.rs`, whose allocator refuses only `realloc` |

No allocation change is better overall: each trades the small-send case for large copies.

## Recommendation

- **Not a base-buffer regression, and not a reason to hold 0.5.0.** No code fix is proposed; the measured alternatives cost more elsewhere.
- **Make the benchmark placement-aware:** run each fan-out case at several heap offsets (`FANOUT_PREALLOC`, e.g. 0, 128, 256, 1024, 2048) and report the median over placements, or report placement-sensitive cases as such. Otherwise any change to allocation sizes moves these cases by up to 70%, either way.
- **hana's 256-recipient slowdowns (2–13%)** don't reproduce here. They are probably the same effect on Intel, but that's unverified: confirming it needs the same offset sweep on hana, after round 3, under the hana protocol.
