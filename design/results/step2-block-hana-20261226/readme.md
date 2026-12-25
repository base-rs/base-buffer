# Step 2's block fix on hana, 2026-12-26

Main (base-buffer 0.3.0, base-scheduler `cfa7cf3`, base-http `ceba6e31`) against the bottom-crate branch at `b1e99af`, with the block's header stepped to in units, on hana (Xeon E3-1240 v6), default and aligned (`-C llvm-args=-x86-branches-within-32B-boundaries`) builds, falcon and jellyfin stopped. `run.sh` ran it and `run.log` is its log:

1. the kept sessions, the small unkept ones and the fan-out cases slower with fewer instructions in the follow-up, five rounds, alternating which build runs first, each case in its own process, on CPU 3;
2. the kept sessions with their storage at eight places in the heap, three rounds, both build kinds, through `session-shift.diff`, applied to both trees for the round only;
3. those fan-out cases, in the build kind each was slower in, and `binary/16` by default, under `perf stat`, cycles and instructions with three front-end events a group, two groups, three repeats.

`tables.py` reads `results/` into `tables.md`.
