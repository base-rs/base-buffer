# Step 2 follow-up on hana, 2026-12-25

Main (base-buffer 0.3.0, base-scheduler `cfa7cf3`, base-http `ceba6e31`) against the bottom-crate branch at `02bfc39`, with `StreamBuffer::release` left to the compiler to inline, on hana (Xeon E3-1240 v6), default and aligned (`-C llvm-args=-x86-branches-within-32B-boundaries`) builds, falcon and jellyfin stopped. `run.sh` ran it and `run.log` is its log:

1. fan-out, every mode, size and recipient count, and the WebSocket sessions, kept, `text-mixed` and unkept, five rounds, alternating which build runs first, on CPU 3;
2. fan-out's small sends and the kept sessions with their storage at eight places in the heap, three rounds, both build kinds; the session benchmark's `SESSION_SHIFT`, added to both trees for this round only, is `session-shift.diff`;
3. `text-mixed` under `perf stat`, cycles and instructions with three front-end events a group, two groups, three repeats;
4. `files`' noisy cases, fifteen rounds, on CPUs 2 and 3.

`tables.py` reads `results/` into `tables.md`: main's median and the branch's median per-round ratio to main with its range, positive slower; per placement, the ratio of medians over rounds; the front-end counters per message.
