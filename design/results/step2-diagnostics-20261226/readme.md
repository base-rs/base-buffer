# Step 2 diagnostics on hana, 2026-12-26

Main (base-buffer 0.3.0, base-scheduler `cfa7cf3`, base-http `ceba6e31`), the bottom-crate branch before the block fix (`prefix`, base-buffer `111474c`) and after it (`fixed`, `ff22da1`), built on hana (Xeon E3-1240 v6, rustc 1.99.1), default and aligned (`-C llvm-args=-x86-branches-within-32B-boundaries`) builds, falcon and jellyfin stopped, each case in its own process on CPU 3. `run.sh` ran it and `run.log` is its log:

1. the small kept sessions, `binary-kept` and `text-kept` at 16 and 125 B, timed in five rounds, the builds' order rotating, both build kinds (`results/session/`);
2. the same cases by default under `perf stat`, cycles and instructions with the two front-end groups, three repeats (`results/frontend/`);
3. fan-out's cases slower in the follow-up, main against `fixed`, in the build kind each was slower in, under four back-end groups, three repeats (`results/backend/`).

`tables.py` reads `results/` into `tables.md`: the session times as each version's median per-round ratio to main with its range, and the counters per message or send, medians of three repeats, with cycles and instructions pooled over the groups.
