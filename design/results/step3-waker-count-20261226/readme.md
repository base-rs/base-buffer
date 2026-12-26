# The waker fix's instructions in the pooled proxy, 2026-12-26

base-http main (`fe5244c9`) on base-buffer 0.4.0 (`main040`) against the same tree on 0.4.1 (`main041`, local commit `ccffb388`, lock files only), both on base-scheduler 0.8.0, the newest 0.4.0 admits, counted locally on aiko (Zen 5, rustc 1.100.1, default build) in place of timing them on hana, as the user decided on 2026-12-26: the fix adds 2 or 3 instructions to a free slot's `acquire`, and the proxy, taking its slots through `SlotPool::try_acquire`, which the fix leaves as it was, never calls `acquire`, so whatever the fix changes in it is far below what the proxy's timing resolves ([the record](../../buffer-model.md#step-3s-targets)).

`count.py` runs the client benchmark's server and client from `main040` for both, and the proxy of each build with `PROXY_POOL=1` (`STORAGE=heap` unsets it) under `perf stat -e instructions:u,cycles:u`, the proxy on CPU 2, the client on 1 and the server on 3 and 7, a 1 s warmup and 3 s, and divides the proxy's whole-life user instructions by the requests its `STATS` line reports, warmup included. Builds alternate which runs first. `results/round1.jsonl` is five repeats of the ten pooled cases, written as `counts-default.jsonl` by `count.py` before it took `STORAGE`, so its rows have no `storage` field; `results/response-1048576-1-*.jsonl`, written as `counts-default.jsonl` and `counts-default-heap.jsonl`, are ten more of the 1 MiB response at concurrency 1, pooled and heap, after three of round 1's five `main041` runs there came out 17,000 to 41,000 instructions a request higher. `profile.py` sampled such runs with `perf record`: the extra instructions were in polling, `event_listener` registration (base-scheduler's `Cancellation`, base-buffer 0.4.1 no longer uses it), `FuturesUnordered` wakers and libc, not in the pool; the heap control, which never acquires a slot, showed the same outliers on 0.4.0 (238,726 and 280,141), so they are the host's, and medians are reported.

| Case | Runs | 0.4.0 median (range) | 0.4.1 median (range) | 0.4.1 − 0.4.0 |
|---|---|---|---|---|
| hello / 1 | 5 + 5 | 32,180 (32,180–32,180) | 32,203 (32,203–32,203) | +23 (+0.07%) |
| hello / 32 | 5 + 5 | 23,794 (23,786–23,800) | 23,817 (23,815–23,820) | +23 (+0.10%) |
| response-1048576 / 1 | 15 + 15 | 221,763 (221,754–226,884) | 221,788 (221,778–262,794) | +25 (+0.01%) |
| response-1048576 / 32 | 5 + 5 | 215,035 (213,529–215,947) | 213,924 (213,761–214,131) | -1,110 (-0.52%) |
| upload-1048576 / 1 | 5 + 5 | 207,484 (207,463–207,510) | 207,708 (207,684–208,396) | +225 (+0.11%) |
| upload-1048576 / 32 | 5 + 5 | 211,870 (204,941–215,016) | 213,271 (210,404–214,458) | +1,401 (+0.66%) |
| upload-chunked-1048576 / 1 | 5 + 5 | 450,802 (450,381–450,838) | 450,700 (450,677–450,763) | -102 (-0.02%) |
| upload-chunked-1048576 / 32 | 5 + 5 | 460,659 (456,406–460,729) | 459,292 (456,296–460,396) | -1,367 (-0.30%) |
| both-65536 / 1 | 5 + 5 | 60,675 (60,578–60,717) | 60,686 (60,648–60,717) | +12 (+0.02%) |
| both-65536 / 32 | 5 + 5 | 49,701 (49,681–49,727) | 49,739 (49,716–49,794) | +38 (+0.08%) |
| response-1048576 / 1, heap | 10 + 10 | 221,593 (221,587–280,141) | 221,610 (221,601–222,229) | +18 (+0.01%) |

`tables.py` makes `table.md` from `results/`.

- **At concurrency 1,** where repeats agree to within 1 to 713 instructions, apart from the host's outliers in the 1 MiB response, the pooled proxy moves by −102 to +225 instructions a request, −0.02% to +0.11%.
- **At concurrency 32,** repeats spread by 5 to 10,074 instructions, and every case's ranges overlap but hello's, +23, as at concurrency 1.
- **None of it is pool work.** No request runs pool code differently: slots come from `try_acquire`, unchanged, and a return's new path runs only while a waiter waits, which nothing here does; only building and dropping each connection's pool differ, `Waiters::new()` in place of an `Event`, spread over all of a connection's requests. The 1 MiB upload's +225, hello's +23, which pools no body, and the heap control's +18, which takes no slot at all, are how the two builds' code is generated.
