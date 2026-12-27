# Round 2 on hana: step 3 with the simplification, against main, 2026-12-27 05:40 to 10:36

*Corrected on 2026-12-27 in [the record](../../buffer-model.md#step-3s-rounds-on-hana): fan-out's small-send slowdowns are heap placement, not code. This round's placement study moved the heap with `FANOUT_SHIFT`, which leaves the connection buffer's data where it was, so its placements were one placement for that cost ([fanout-placement](fanout-placement/readme.md)).*

What would be released: base-buffer `9bea0cd`, base-scheduler `0d257d3` (`simplify-rebased`), base-http `ea47a0ae` (`simplify-rebased`). Main: base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1. Default and aligned builds; falcon and jellyfin were stopped while measuring and active after. In the tables below, the harness's column "step 3" is this round's candidate. The analysis scope is fan-out (all cases, with the `adopted` counters) and bodies' pooled `channel`, so the `session` and `fanout-shift` directories are empty by design. The heap placements table is empty for the same reason.

Note: base-buffer 0.5.0 will be the `hold`-removal commit after `9bea0cd`. Nothing measured here calls `hold`; a local count against `9bea0cd` will confirm that.

## Gate verdict: miss

| gate item | result |
| --- | --- |
| hello, every backend, scoped and spawned, both build kinds | within noise: 18 of 18 inside the layout replica's range |
| client benchmark | 1 of 80 apart and worse: aligned, TCP, 32 connections, `base-open`, CPU a response +2.1% (8.68 → 8.86 µs; responses/s −4.4%, overlapping). The same path missed in round 1 aligned (+5.6%). It counts 543 fewer instructions on these commits (diagnosis.md, section 3). Default: nothing worse, 3 apart and better |
| proxy, heap and pooled | within noise: 40 of 40 overlap or better (6 apart and better) |
| instructions a request | **more than main's spread** in hello (below) and in one proxy case (below); the client is fewer on every path |
| `adopted` bound | not widened: 19 of 20 rounds take fewer cycles a send than main, all four cases 4 fewer instructions a send |

Instruction misses (median, beyond main's range; full tables below):

| build kind | case | main | round 2 | difference | one codegen unit (local, diagnosis.md section 4) |
| --- | --- | --- | --- | --- | --- |
| default | hello base-native | 6,137.4 | 6,153.6 | +16.2 | −5.9 |
| default | hello base-native-spawned | 6,309.7 | 6,324.7 | +15.0 | −6.1 |
| default | hello base-native-spawned-2 | 6,386.5 | 6,401.9 | +15.4 | −37.2 |
| default | hello base-tokio | 6,746.8 | 6,747.7 | +0.9 | −16.4 |
| default | hello hyper-tokio / hyper-task-tokio (controls) | 5,921.7 / 5,925.6 | 5,940.8 / 5,944.6 | +19.1 / +19.0 | −0.2 / +0.2 |
| aligned | hello base-native | 6,247.0 | 6,263.0 | +16.0 | – |
| aligned | hello base-native-spawned | 6,424.0 | 6,439.1 | +15.1 | – |
| aligned | hello base-native-spawned-2 | 6,497.0 | 6,515.9 | +18.9 | – |
| aligned | hello hyper-tokio / hyper-task-tokio (controls) | 6,059.3 / 6,063.2 | 6,060.3 / 6,064.2 | +1.0 / +1.0 | – |
| aligned | proxy heap, 1 MiB response, concurrency 1 | 227,383 | 255,145 | +27,761 | – |

Likely causes:

- **hello: how the code is split into codegen units, not extra work.**
  - **Locally:** with `codegen-units = 1`, round 2 counts fewer than main on every hello backend. Two default-profile builds whose only scheduler difference is #190 differ by 54 a request, through inlining (diagnosis.md, sections 1 and 4).
  - **On hana:** the hyper controls rise by 19 in the default build. They don't run Base's per-request code, which points to code placement in the shared binary.
  - **Host differences:** hana's figures differ from the local ones (base-native +16 here, +27 locally; base-tokio +0.9 here, +11 locally). That fits an artifact of partitioning and layout that the two hosts' toolchains split differently.
- **The proxy case: a bimodal count, not a rise.**
  - **On hana:** round 2's repeats were 218,159, 255,144 and 255,343. The two high ones served the fewest requests (7,957 and 7,865, against 8,259). Main's three were 227,382–227,386.
  - **Locally,** the same aligned binaries over 10 repeats: main 225.8k–227.9k, round 2 217.0k–218.5k, so round 2 is about 9k fewer in every repeat.
  - **The same mode elsewhere:** the 1 MiB heap upload shows it locally in both builds (diagnosis.md, section 4).

By the agreed rule, any miss means no release; the numbers wait for the user.

## In process (report only)

- **The `adopted` bound:** not widened. Store-buffer-full stalls a send rose at 16 KiB (8.30 → 10.39 and 9.21 → 14.95) and fell at 1 MiB (18.47 → 9.41 and 20.77 → 12.38).
- **Fan-out:** 30 cases are apart and slower in both build kinds, every one with equal or fewer instructions.
  - **Which cases:** mostly sizes of 1 KiB and less at 256 recipients, +2% to +13%. `copy/125/1` is +37% / +50%, and 16-byte sends to 16 recipients are +3% to +13%.
  - **Not heap placement:** round 1's placement study put step 3 4–32% slower in these same cases at all eight placements.
  - **Not the drop cost:** these cases didn't change with `9bea0cd`. Round 1's report put all of fan-out's slowdowns down to the drop cost, and for these small sizes that was wrong.
  - **Cause:** not diagnosed. Instructions are flat while time rises, so the cost is in cycles, not in work.
- **Other fan-out cases:**
  - aligned has 12 copy cases at +1.9 to +2.0 instructions a send; default has none above main;
  - default: fan-out 66 overlap / 40 worse / 38 better, fanout-http1 73 / 13 / 4, chunked 81 / 7 / 2;
  - aligned: fan-out 47 / 31 / 66, fanout-http1 78 / 7 / 5, chunked 67 / 0 / 23.
- **Bodies' pooled `channel`:** 4 overlap and 1 apart and better, in both build kinds.

## hello (base-benchmark, recorded, 10 rounds, a layout replica of main)

| build kind | scenario | variant | wall_time: change [rounds], worse, replica's range | cpu_time_per_operation: change [rounds], worse, replica's range | user_cpu_time_per_operation: change [rounds], worse, replica's range | gate |
| --- | --- | --- | --- | --- | --- | --- |
| default | http-closed | base-native | +0.02% [-6.33%, +8.12%], 5/10, within ±3.28% | -0.26% [-4.97%, +9.18%], 3/10, within ±2.67% | -0.75% [-11.47%, +11.82%], 2/10, within ±7.36% | within noise |
| default | http-closed | base-iouring | -0.48% [-4.54%, +11.49%], 4/10, within ±8.36% | -0.12% [-4.21%, +12.72%], 5/10, within ±8.90% | -1.08% [-11.14%, +21.98%], 5/10, within ±16.14% | within noise |
| default | http-closed | base-tokio | +3.73% [-7.25%, +5.20%], 7/10, within ±8.99% | +3.57% [-6.93%, +6.05%], 7/10, within ±10.75% | +5.28% [-8.78%, +13.63%], 7/10, within ±15.53% | within noise |
| default | http-closed | hyper-tokio | +2.48% [-4.05%, +9.52%], 6/10, within ±10.04% | +1.90% [-3.33%, +8.30%], 6/10, within ±10.13% | +5.12% [-7.45%, +12.17%], 7/10, within ±19.34% | within noise |
| default | http-closed | base-native-background | -0.12% [-6.13%, +16.63%], 5/10, within ±13.98% | -0.27% [-6.11%, +17.68%], 4/10, within ±14.97% | +0.18% [-8.79%, +24.32%], 5/10, within ±18.72% | within noise |
| default | http-closed | hyper-task-tokio | +0.16% [-2.79%, +7.13%], 5/10, within ±14.61% | +0.26% [-3.14%, +7.90%], 5/10, within ±14.51% | -1.78% [-6.73%, +11.06%], 5/10, within ±24.07% | within noise |
| default | http-closed-placement | base-native | -1.13% [-5.61%, +2.17%], 2/10, within ±6.37% | -1.30% [-5.58%, +1.86%], 1/10, within ±6.38% | -1.88% [-4.81%, +4.78%], 1/10, within ±5.97% | within noise |
| default | http-closed-placement | base-native-spawned | -0.67% [-6.65%, +7.98%], 4/10, within ±7.93% | -1.06% [-6.96%, +4.61%], 3/10, within ±8.02% | -3.77% [-11.55%, +2.35%], 2/10, within ±13.50% | within noise |
| default | http-closed-placement | base-native-spawned-2 | -0.02% [-2.12%, +3.19%], 5/10, within ±2.22% | -0.79% [-2.65%, +3.60%], 4/10, within ±2.35% | +0.18% [-6.35%, +6.33%], 5/10, within ±5.35% | within noise |
| aligned | http-closed | base-native | +0.56% [-1.53%, +3.55%], 8/10, within ±3.11% | +0.43% [-1.98%, +3.88%], 6/10, within ±4.35% | +0.72% [-4.10%, +6.50%], 5/10, within ±7.08% | within noise |
| aligned | http-closed | base-iouring | -1.99% [-6.26%, +7.72%], 4/10, within ±5.68% | -1.29% [-7.08%, +9.86%], 4/10, within ±7.27% | -2.80% [-10.49%, +12.59%], 4/10, within ±8.30% | within noise |
| aligned | http-closed | base-tokio | -1.23% [-2.57%, +6.30%], 3/10, within ±6.53% | -0.62% [-2.49%, +5.92%], 3/10, within ±7.08% | -1.49% [-6.14%, +8.53%], 3/10, within ±11.36% | within noise |
| aligned | http-closed | hyper-tokio | +1.69% [-5.74%, +6.73%], 8/10, within ±6.12% | +2.39% [-4.39%, +7.78%], 8/10, within ±6.54% | +0.21% [-9.08%, +10.63%], 5/10, within ±10.46% | within noise |
| aligned | http-closed | base-native-background | -0.47% [-11.30%, +9.74%], 5/10, within ±10.88% | -0.45% [-12.02%, +10.81%], 5/10, within ±11.80% | +0.80% [-13.68%, +16.26%], 5/10, within ±15.06% | within noise |
| aligned | http-closed | hyper-task-tokio | -0.82% [-4.43%, +5.15%], 4/10, within ±5.29% | -0.44% [-4.63%, +6.71%], 5/10, within ±5.41% | -1.12% [-8.38%, +10.48%], 3/10, within ±11.14% | within noise |
| aligned | http-closed-placement | base-native | +0.34% [-3.15%, +2.73%], 6/10, within ±5.74% | +0.10% [-3.71%, +3.12%], 5/10, within ±5.95% | +0.60% [-9.90%, +3.61%], 5/10, within ±9.49% | within noise |
| aligned | http-closed-placement | base-native-spawned | +0.63% [-4.88%, +3.31%], 7/10, within ±6.08% | +1.24% [-4.03%, +2.82%], 7/10, within ±5.94% | +1.33% [-7.20%, +3.44%], 6/10, within ±10.66% | within noise |
| aligned | http-closed-placement | base-native-spawned-2 | +1.94% [-2.55%, +6.68%], 8/10, within ±2.51% | +2.14% [-3.43%, +8.67%], 8/10, within ±3.53% | +3.54% [-4.02%, +13.09%], 9/10, within ±6.18% | within noise |

## Instructions a request (perf stat, user)

### default

| workload | case | main | step 3 | difference | beyond main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,420.30 (6,420.20–6,420.30) | 6,388.30 (6,388.10–6,388.30) | -32.0 (-0.5%) | fewer |
| hello | base-native | 6,137.40 (6,137.40–6,137.70) | 6,153.60 (6,153.50–6,153.60) | +16.2 (+0.3%) | more |
| hello | base-native-background | 8,580.90 (8,197.20–8,649.10) | 8,478.10 (8,454.10–8,494.50) | -102.8 (-1.2%) | no |
| hello | base-native-spawned | 6,309.70 (6,309.70–6,309.80) | 6,324.70 (6,324.60–6,324.80) | +15.0 (+0.2%) | more |
| hello | base-native-spawned-2 | 6,386.50 (6,382.40–6,387.30) | 6,401.90 (6,397.40–6,411.80) | +15.4 (+0.2%) | more |
| hello | base-tokio | 6,746.80 (6,746.80–6,746.90) | 6,747.70 (6,747.70–6,747.70) | +0.9 (+0.0%) | more |
| hello | hyper-task-tokio | 5,925.60 (5,925.60–5,925.70) | 5,944.60 (5,944.60–5,944.60) | +19.0 (+0.3%) | more |
| hello | hyper-tokio | 5,921.70 (5,921.70–5,921.80) | 5,940.80 (5,940.70–5,940.80) | +19.1 (+0.3%) | more |
| client | hello/1/base-call-spawned/False/False | 22,757.10 (22,756.90–22,757.10) | 22,241.00 (22,240.80–22,241.00) | -516.1 (-2.3%) | fewer |
| client | hello/1/base-call-spawned/True/False | 31,055.70 (31,055.60–31,056.50) | 30,487.30 (30,487.30–30,487.70) | -568.4 (-1.8%) | fewer |
| client | hello/1/base-call/False/False | 22,732.10 (22,732.00–22,732.40) | 22,216.00 (22,216.00–22,216.00) | -516.1 (-2.3%) | fewer |
| client | hello/1/base-call/True/False | 31,038.80 (31,038.60–31,038.90) | 30,480.80 (30,480.20–30,480.90) | -558.0 (-1.8%) | fewer |
| client | hello/1/base-connection/False/False | 10,695.00 (10,694.90–10,695.10) | 10,634.00 (10,633.90–10,634.00) | -61.0 (-0.6%) | fewer |
| client | hello/1/base-connection/True/False | 18,940.70 (18,940.60–18,940.80) | 18,813.80 (18,813.80–18,814.10) | -126.9 (-0.7%) | fewer |
| client | hello/1/base-open-spawned/False/False | 22,579.10 (22,579.10–22,579.10) | 22,030.70 (22,030.70–22,031.40) | -548.4 (-2.4%) | fewer |
| client | hello/1/base-open-spawned/True/False | 30,924.00 (30,923.90–30,924.10) | 30,332.40 (30,332.20–30,332.80) | -591.6 (-1.9%) | fewer |
| client | hello/1/base-open/False/False | 22,539.90 (22,539.80–22,540.00) | 22,005.90 (22,005.80–22,006.10) | -534.0 (-2.4%) | fewer |
| client | hello/1/base-open/True/False | 30,906.80 (30,906.40–30,907.20) | 30,313.40 (30,313.10–30,313.60) | -593.4 (-1.9%) | fewer |
| client | hello/32/base-call-spawned/False/False | 19,428.30 (19,426.70–19,428.70) | 18,970.10 (18,968.10–18,970.20) | -458.2 (-2.4%) | fewer |
| client | hello/32/base-call-spawned/True/False | 27,904.60 (27,895.10–27,910.20) | 27,411.10 (27,409.30–27,413.50) | -493.5 (-1.8%) | fewer |
| client | hello/32/base-call/False/False | 19,424.30 (19,422.80–19,425.50) | 18,968.30 (18,967.90–18,968.90) | -456.0 (-2.3%) | fewer |
| client | hello/32/base-call/True/False | 27,908.50 (27,905.00–27,919.60) | 27,416.60 (27,412.80–27,421.20) | -491.9 (-1.8%) | fewer |
| client | hello/32/base-connection/False/False | 8,528.90 (8,515.40–8,556.60) | 8,341.30 (8,228.40–8,382.30) | -187.6 (-2.2%) | fewer |
| client | hello/32/base-connection/True/False | 16,391.40 (16,368.40–16,403.70) | 16,233.70 (16,233.20–16,241.60) | -157.7 (-1.0%) | fewer |
| client | hello/32/base-open-spawned/False/False | 19,222.30 (19,076.00–19,232.70) | 18,742.00 (18,741.70–18,742.80) | -480.3 (-2.5%) | fewer |
| client | hello/32/base-open-spawned/True/False | 27,847.80 (27,745.00–27,864.20) | 27,242.00 (27,231.50–27,358.70) | -605.8 (-2.2%) | fewer |
| client | hello/32/base-open/False/False | 19,228.50 (19,079.80–19,230.60) | 18,739.70 (18,739.60–18,740.20) | -488.8 (-2.5%) | fewer |
| client | hello/32/base-open/True/False | 27,720.60 (27,703.20–27,728.00) | 27,204.00 (27,194.70–27,205.00) | -516.6 (-1.9%) | fewer |
| proxy | both-65536/1/base-open/False/False | 62,301.90 (62,301.80–62,318.30) | 60,693.20 (60,692.10–60,694.20) | -1,608.7 (-2.6%) | fewer |
| proxy | both-65536/1/base-open/False/True | 61,573.10 (61,562.90–61,580.40) | 59,989.30 (59,985.30–59,992.80) | -1,583.8 (-2.6%) | fewer |
| proxy | both-65536/32/base-open/False/False | 51,117.60 (51,059.40–51,185.20) | 49,568.70 (49,553.60–49,577.10) | -1,548.9 (-3.0%) | fewer |
| proxy | both-65536/32/base-open/False/True | 50,610.70 (50,462.80–50,718.40) | 49,130.80 (49,099.10–49,452.30) | -1,479.9 (-2.9%) | fewer |
| proxy | hello/1/base-open/False/False | 34,158.40 (34,158.30–34,158.50) | 33,112.30 (33,112.30–33,112.30) | -1,046.1 (-3.1%) | fewer |
| proxy | hello/1/base-open/False/True | 34,360.40 (34,360.40–34,360.50) | 33,303.20 (33,303.10–33,303.60) | -1,057.2 (-3.1%) | fewer |
| proxy | hello/32/base-open/False/False | 25,427.00 (25,420.40–25,440.00) | 24,642.30 (24,641.00–24,646.40) | -784.7 (-3.1%) | fewer |
| proxy | hello/32/base-open/False/True | 25,621.10 (25,614.80–25,628.60) | 24,840.20 (24,838.40–24,851.00) | -780.9 (-3.0%) | fewer |
| proxy | response-1048576/1/base-open/False/False | 223,494.80 (223,487.30–223,495.30) | 214,552.20 (214,552.10–214,574.80) | -8,942.6 (-4.0%) | fewer |
| proxy | response-1048576/1/base-open/False/True | 223,700.00 (223,689.70–223,701.60) | 214,752.10 (214,738.00–214,759.30) | -8,947.9 (-4.0%) | fewer |
| proxy | response-1048576/32/base-open/False/False | 215,263.00 (215,078.80–215,302.60) | 206,840.70 (206,509.40–213,048.40) | -8,422.3 (-3.9%) | fewer |
| proxy | response-1048576/32/base-open/False/True | 215,366.80 (215,285.20–218,299.40) | 206,841.90 (206,658.50–208,929.90) | -8,524.9 (-4.0%) | fewer |
| proxy | upload-1048576/1/base-open/False/False | 232,501.30 (215,047.30–233,810.30) | 231,552.30 (231,450.10–231,589.80) | -949.0 (-0.4%) | no |
| proxy | upload-1048576/1/base-open/False/True | 214,037.80 (214,015.20–214,367.30) | 212,046.30 (211,691.00–212,203.20) | -1,991.5 (-0.9%) | fewer |
| proxy | upload-1048576/32/base-open/False/False | 235,283.50 (233,536.50–239,074.10) | 233,527.10 (232,029.00–236,659.70) | -1,756.4 (-0.7%) | fewer |
| proxy | upload-1048576/32/base-open/False/True | 215,801.50 (210,099.80–219,080.70) | 214,846.40 (212,624.20–215,855.50) | -955.1 (-0.4%) | no |
| proxy | upload-chunked-1048576/1/base-open/False/False | 452,379.80 (452,253.30–452,439.40) | 448,953.80 (448,898.80–449,138.40) | -3,426.0 (-0.8%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/True | 415,588.90 (414,794.60–415,696.80) | 412,411.80 (411,889.00–412,447.20) | -3,177.1 (-0.8%) | fewer |
| proxy | upload-chunked-1048576/32/base-open/False/False | 476,190.30 (468,692.80–478,828.40) | 471,228.50 (463,461.00–473,941.20) | -4,961.8 (-1.0%) | no |
| proxy | upload-chunked-1048576/32/base-open/False/True | 440,073.10 (439,222.70–449,080.20) | 436,528.80 (432,089.80–439,305.80) | -3,544.3 (-0.8%) | fewer |

Proxy, step 3's pooled against its heap instructions:

| case | heap | pooled | difference |
| --- | --- | --- | --- |
| both-65536/1/base-open/False | 60,693.20 (60,692.10–60,694.20) | 59,989.30 (59,985.30–59,992.80) | -703.9 |
| both-65536/32/base-open/False | 49,568.70 (49,553.60–49,577.10) | 49,130.80 (49,099.10–49,452.30) | -437.9 |
| hello/1/base-open/False | 33,112.30 (33,112.30–33,112.30) | 33,303.20 (33,303.10–33,303.60) | +190.9 |
| hello/32/base-open/False | 24,642.30 (24,641.00–24,646.40) | 24,840.20 (24,838.40–24,851.00) | +197.9 |
| response-1048576/1/base-open/False | 214,552.20 (214,552.10–214,574.80) | 214,752.10 (214,738.00–214,759.30) | +199.9 |
| response-1048576/32/base-open/False | 206,840.70 (206,509.40–213,048.40) | 206,841.90 (206,658.50–208,929.90) | +1.2 |
| upload-1048576/1/base-open/False | 231,552.30 (231,450.10–231,589.80) | 212,046.30 (211,691.00–212,203.20) | -19,506.0 |
| upload-1048576/32/base-open/False | 233,527.10 (232,029.00–236,659.70) | 214,846.40 (212,624.20–215,855.50) | -18,680.7 |
| upload-chunked-1048576/1/base-open/False | 448,953.80 (448,898.80–449,138.40) | 412,411.80 (411,889.00–412,447.20) | -36,542.0 |
| upload-chunked-1048576/32/base-open/False | 471,228.50 (463,461.00–473,941.20) | 436,528.80 (432,089.80–439,305.80) | -34,699.7 |

### aligned

| workload | case | main | step 3 | difference | beyond main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,538.90 (6,538.80–6,539.00) | 6,509.60 (6,509.60–6,509.60) | -29.3 (-0.4%) | fewer |
| hello | base-native | 6,247.00 (6,246.90–6,247.10) | 6,263.00 (6,263.00–6,263.00) | +16.0 (+0.3%) | more |
| hello | base-native-background | 8,756.10 (8,650.50–8,764.50) | 8,547.60 (8,454.90–8,628.30) | -208.5 (-2.4%) | fewer |
| hello | base-native-spawned | 6,424.00 (6,424.00–6,424.00) | 6,439.10 (6,439.00–6,439.10) | +15.1 (+0.2%) | more |
| hello | base-native-spawned-2 | 6,497.00 (6,491.40–6,501.90) | 6,515.90 (6,506.40–6,516.60) | +18.9 (+0.3%) | more |
| hello | base-tokio | 6,873.40 (6,873.40–6,873.50) | 6,868.20 (6,868.20–6,868.20) | -5.2 (-0.1%) | fewer |
| hello | hyper-task-tokio | 6,063.20 (6,063.20–6,063.20) | 6,064.20 (6,064.20–6,064.20) | +1.0 (+0.0%) | more |
| hello | hyper-tokio | 6,059.30 (6,059.30–6,059.30) | 6,060.30 (6,060.30–6,060.30) | +1.0 (+0.0%) | more |
| client | hello/1/base-call-spawned/False/False | 23,121.00 (23,120.90–23,121.10) | 22,598.10 (22,598.10–22,598.20) | -522.9 (-2.3%) | fewer |
| client | hello/1/base-call-spawned/True/False | 31,558.40 (31,558.40–31,559.00) | 30,990.60 (30,990.40–30,990.80) | -567.8 (-1.8%) | fewer |
| client | hello/1/base-call/False/False | 23,102.10 (23,101.80–23,102.30) | 22,577.10 (22,576.90–22,577.10) | -525.0 (-2.3%) | fewer |
| client | hello/1/base-call/True/False | 31,547.80 (31,547.50–31,547.90) | 30,988.00 (30,987.60–30,988.20) | -559.8 (-1.8%) | fewer |
| client | hello/1/base-connection/False/False | 10,912.70 (10,912.40–10,912.90) | 10,860.50 (10,860.40–10,860.50) | -52.2 (-0.5%) | fewer |
| client | hello/1/base-connection/True/False | 19,314.50 (19,314.30–19,315.10) | 19,174.30 (19,174.30–19,174.90) | -140.2 (-0.7%) | fewer |
| client | hello/1/base-open-spawned/False/False | 22,944.90 (22,944.80–22,945.30) | 22,384.10 (22,384.00–22,384.20) | -560.8 (-2.4%) | fewer |
| client | hello/1/base-open-spawned/True/False | 31,428.90 (31,428.20–31,429.00) | 30,831.80 (30,831.40–30,832.20) | -597.1 (-1.9%) | fewer |
| client | hello/1/base-open/False/False | 22,911.90 (22,911.80–22,912.00) | 22,363.10 (22,362.80–22,363.30) | -548.8 (-2.4%) | fewer |
| client | hello/1/base-open/True/False | 31,417.60 (31,417.20–31,417.80) | 30,816.90 (30,816.10–30,817.20) | -600.7 (-1.9%) | fewer |
| client | hello/32/base-call-spawned/False/False | 19,731.00 (19,726.70–19,732.50) | 19,263.60 (19,261.50–19,266.40) | -467.4 (-2.4%) | fewer |
| client | hello/32/base-call-spawned/True/False | 28,353.80 (28,342.80–28,361.70) | 27,856.60 (27,854.10–27,863.40) | -497.2 (-1.8%) | fewer |
| client | hello/32/base-call/False/False | 19,728.10 (19,726.30–19,733.30) | 19,264.40 (19,263.70–19,267.20) | -463.7 (-2.4%) | fewer |
| client | hello/32/base-call/True/False | 28,341.60 (28,324.40–28,394.90) | 27,869.50 (27,865.80–27,870.20) | -472.1 (-1.7%) | fewer |
| client | hello/32/base-connection/False/False | 8,506.70 (8,303.00–8,589.10) | 8,484.40 (8,133.10–8,643.30) | -22.3 (-0.3%) | no |
| client | hello/32/base-connection/True/False | 16,691.30 (16,674.40–16,767.20) | 16,538.80 (16,537.00–16,540.60) | -152.5 (-0.9%) | fewer |
| client | hello/32/base-open-spawned/False/False | 19,384.80 (19,381.20–19,386.60) | 19,012.80 (19,008.80–19,022.50) | -372.0 (-1.9%) | fewer |
| client | hello/32/base-open-spawned/True/False | 28,200.50 (28,168.60–28,220.80) | 27,694.70 (27,664.30–27,830.90) | -505.8 (-1.8%) | fewer |
| client | hello/32/base-open/False/False | 19,537.60 (19,536.40–19,538.50) | 19,034.70 (19,023.00–19,036.20) | -502.9 (-2.6%) | fewer |
| client | hello/32/base-open/True/False | 28,196.50 (28,186.60–28,198.00) | 27,704.00 (27,697.80–27,704.70) | -492.5 (-1.7%) | fewer |
| proxy | both-65536/1/base-open/False/False | 63,385.30 (63,384.60–63,386.20) | 61,737.20 (61,734.70–61,737.80) | -1,648.1 (-2.6%) | fewer |
| proxy | both-65536/1/base-open/False/True | 62,645.20 (62,632.70–62,673.10) | 61,030.90 (61,030.10–61,032.00) | -1,614.3 (-2.6%) | fewer |
| proxy | both-65536/32/base-open/False/False | 52,004.00 (51,969.20–52,307.10) | 50,454.40 (50,445.40–50,674.90) | -1,549.6 (-3.0%) | fewer |
| proxy | both-65536/32/base-open/False/True | 51,426.30 (51,351.90–51,529.20) | 49,973.20 (49,970.00–49,977.90) | -1,453.1 (-2.8%) | fewer |
| proxy | hello/1/base-open/False/False | 34,775.30 (34,747.70–34,775.50) | 33,694.30 (33,694.20–33,694.40) | -1,081.0 (-3.1%) | fewer |
| proxy | hello/1/base-open/False/True | 34,977.50 (34,977.20–34,977.60) | 33,886.30 (33,886.20–33,886.40) | -1,091.2 (-3.1%) | fewer |
| proxy | hello/32/base-open/False/False | 25,847.60 (25,839.20–25,856.90) | 25,046.40 (25,046.10–25,052.40) | -801.2 (-3.1%) | fewer |
| proxy | hello/32/base-open/False/True | 26,053.10 (26,048.00–26,053.90) | 25,252.10 (25,250.70–25,264.70) | -801.0 (-3.1%) | fewer |
| proxy | response-1048576/1/base-open/False/False | 227,383.30 (227,381.90–227,386.00) | 255,144.50 (218,158.80–255,343.40) | +27,761.2 (+12.2%) | more |
| proxy | response-1048576/1/base-open/False/True | 227,589.60 (227,586.70–245,853.40) | 218,352.60 (218,349.60–218,372.70) | -9,237.0 (-4.1%) | fewer |
| proxy | response-1048576/32/base-open/False/False | 218,855.10 (218,790.30–219,041.70) | 210,122.10 (210,043.10–213,767.80) | -8,733.0 (-4.0%) | fewer |
| proxy | response-1048576/32/base-open/False/True | 219,341.80 (219,228.40–225,755.10) | 210,255.40 (210,189.00–211,539.90) | -9,086.4 (-4.1%) | fewer |
| proxy | upload-1048576/1/base-open/False/False | 237,040.00 (219,270.80–238,017.30) | 217,198.50 (216,969.90–217,633.40) | -19,841.5 (-8.4%) | fewer |
| proxy | upload-1048576/1/base-open/False/True | 217,917.90 (217,873.20–217,995.00) | 215,970.50 (215,942.90–215,977.00) | -1,947.4 (-0.9%) | fewer |
| proxy | upload-1048576/32/base-open/False/False | 238,859.50 (232,703.40–239,480.20) | 235,401.60 (233,639.50–244,269.80) | -3,457.9 (-1.4%) | no |
| proxy | upload-1048576/32/base-open/False/True | 219,435.10 (218,691.20–219,584.80) | 217,805.00 (216,039.40–217,896.60) | -1,630.1 (-0.7%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/False | 460,091.40 (459,404.80–460,371.30) | 456,245.10 (456,154.50–456,411.70) | -3,846.3 (-0.8%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/True | 423,238.10 (423,005.60–423,409.60) | 419,880.40 (419,682.90–419,932.40) | -3,357.7 (-0.8%) | fewer |
| proxy | upload-chunked-1048576/32/base-open/False/False | 478,244.50 (478,123.50–481,445.20) | 474,011.10 (469,330.40–475,974.50) | -4,233.4 (-0.9%) | fewer |
| proxy | upload-chunked-1048576/32/base-open/False/True | 449,611.20 (444,514.80–456,413.20) | 443,465.90 (441,192.10–447,971.00) | -6,145.3 (-1.4%) | fewer |

Proxy, step 3's pooled against its heap instructions:

| case | heap | pooled | difference |
| --- | --- | --- | --- |
| both-65536/1/base-open/False | 61,737.20 (61,734.70–61,737.80) | 61,030.90 (61,030.10–61,032.00) | -706.3 |
| both-65536/32/base-open/False | 50,454.40 (50,445.40–50,674.90) | 49,973.20 (49,970.00–49,977.90) | -481.2 |
| hello/1/base-open/False | 33,694.30 (33,694.20–33,694.40) | 33,886.30 (33,886.20–33,886.40) | +192.0 |
| hello/32/base-open/False | 25,046.40 (25,046.10–25,052.40) | 25,252.10 (25,250.70–25,264.70) | +205.7 |
| response-1048576/1/base-open/False | 255,144.50 (218,158.80–255,343.40) | 218,352.60 (218,349.60–218,372.70) | -36,791.9 |
| response-1048576/32/base-open/False | 210,122.10 (210,043.10–213,767.80) | 210,255.40 (210,189.00–211,539.90) | +133.3 |
| upload-1048576/1/base-open/False | 217,198.50 (216,969.90–217,633.40) | 215,970.50 (215,942.90–215,977.00) | -1,228.0 |
| upload-1048576/32/base-open/False | 235,401.60 (233,639.50–244,269.80) | 217,805.00 (216,039.40–217,896.60) | -17,596.6 |
| upload-chunked-1048576/1/base-open/False | 456,245.10 (456,154.50–456,411.70) | 419,880.40 (419,682.90–419,932.40) | -36,364.7 |
| upload-chunked-1048576/32/base-open/False | 474,011.10 (469,330.40–475,974.50) | 443,465.90 (441,192.10–447,971.00) | -30,545.2 |

## Client benchmark (run.py, five invocations a build)

### default

| transport | connections | path | main responses/s | step 3 | | main CPU µs/response | step 3 | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tcp | 1 | base-call | 44,472.28 (44,223.07–45,020.35) | 44,726.29 (44,309.00–44,955.70) | +0.6%, overlap | 14.77 (14.65–15.00) | 14.50 (14.41–14.53) | -1.8%, apart, better |
| tcp | 1 | base-call-spawned | 44,967.67 (43,971.59–45,470.52) | 44,126.26 (43,393.52–45,113.37) | -1.9%, overlap | 14.57 (14.40–14.91) | 14.69 (14.41–15.40) | +0.8%, overlap |
| tcp | 1 | base-connection | 54,865.52 (54,346.25–55,623.38) | 54,215.85 (53,812.70–55,298.66) | -1.2%, overlap | 9.24 (9.16–9.47) | 9.22 (9.13–9.27) | -0.2%, overlap |
| tcp | 1 | base-open | 44,123.57 (43,376.56–45,017.85) | 45,002.83 (44,123.86–45,184.02) | +2.0%, overlap | 15.00 (14.87–15.24) | 14.78 (14.57–14.87) | -1.5%, overlap |
| tcp | 1 | base-open-spawned | 44,905.88 (43,665.78–46,210.71) | 45,289.14 (43,566.54–46,211.47) | +0.9%, overlap | 14.91 (14.73–15.42) | 14.69 (14.62–15.31) | -1.5%, overlap |
| tcp | 32 | base-call | 93,786.26 (90,667.29–96,752.23) | 94,494.55 (93,791.04–97,365.02) | +0.8%, overlap | 8.72 (8.58–8.97) | 8.67 (8.47–8.87) | -0.6%, overlap |
| tcp | 32 | base-call-spawned | 94,729.63 (88,287.40–96,016.56) | 94,380.92 (88,790.83–96,829.19) | -0.4%, overlap | 8.76 (8.60–9.18) | 8.75 (8.53–9.09) | -0.1%, overlap |
| tcp | 32 | base-connection | 179,238.54 (176,370.77–183,467.54) | 175,838.97 (169,925.66–180,366.30) | -1.9%, overlap | 4.26 (4.18–4.34) | 4.36 (4.26–4.50) | +2.4%, overlap |
| tcp | 32 | base-open | 93,414.88 (92,083.28–98,221.59) | 91,039.41 (90,292.68–97,918.60) | -2.5%, overlap | 8.67 (8.37–8.93) | 8.88 (8.49–9.03) | +2.5%, overlap |
| tcp | 32 | base-open-spawned | 92,156.00 (89,521.63–95,174.81) | 94,308.81 (92,828.75–97,959.19) | +2.3%, overlap | 8.75 (8.57–9.01) | 8.72 (8.49–8.77) | -0.4%, overlap |
| tls | 1 | base-call | 35,832.23 (35,213.80–36,454.15) | 35,857.44 (34,904.89–36,748.61) | +0.1%, overlap | 18.29 (17.98–18.72) | 18.20 (17.90–18.57) | -0.5%, overlap |
| tls | 1 | base-call-spawned | 35,737.38 (35,020.77–35,882.96) | 36,706.02 (35,390.80–37,255.71) | +2.7%, overlap | 18.65 (18.19–18.87) | 17.92 (17.90–18.10) | -3.9%, apart, better |
| tls | 1 | base-connection | 43,372.57 (42,325.18–43,758.77) | 42,536.78 (41,334.63–43,215.84) | -1.9%, overlap | 12.33 (12.23–12.59) | 12.51 (12.20–12.86) | +1.4%, overlap |
| tls | 1 | base-open | 35,833.34 (35,574.47–36,445.44) | 36,223.79 (35,708.41–36,449.67) | +1.1%, overlap | 18.74 (18.29–19.26) | 17.99 (17.78–18.21) | -4.0%, apart, better |
| tls | 1 | base-open-spawned | 36,095.79 (35,499.84–36,203.36) | 36,123.11 (35,931.75–36,428.83) | +0.1%, overlap | 18.59 (18.52–18.82) | 18.27 (17.92–18.68) | -1.7%, overlap |
| tls | 32 | base-call | 71,160.74 (70,115.85–73,988.61) | 75,571.13 (71,188.89–76,958.58) | +6.2%, overlap | 11.58 (11.36–11.87) | 11.19 (10.96–11.56) | -3.3%, overlap |
| tls | 32 | base-call-spawned | 71,649.19 (70,743.17–72,328.41) | 72,764.84 (72,311.31–74,480.64) | +1.6%, overlap | 11.68 (11.46–11.84) | 11.37 (11.05–11.48) | -2.7%, overlap |
| tls | 32 | base-connection | 122,028.50 (118,613.12–123,964.43) | 120,238.53 (117,793.26–122,030.90) | -1.5%, overlap | 6.63 (6.46–6.79) | 6.75 (6.67–6.85) | +1.7%, overlap |
| tls | 32 | base-open | 68,889.64 (66,677.79–71,609.33) | 70,381.94 (68,500.21–72,592.97) | +2.2%, overlap | 12.07 (11.65–12.69) | 11.75 (11.31–11.95) | -2.6%, overlap |
| tls | 32 | base-open-spawned | 68,774.14 (68,500.82–72,390.64) | 72,216.97 (70,805.01–73,897.08) | +5.0%, overlap | 12.01 (11.41–12.13) | 11.50 (11.20–11.68) | -4.2%, overlap |

### aligned

| transport | connections | path | main responses/s | step 3 | | main CPU µs/response | step 3 | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tcp | 1 | base-call | 44,406.70 (43,947.08–45,233.91) | 44,691.78 (44,068.96–46,105.46) | +0.6%, overlap | 14.68 (14.42–14.82) | 14.72 (14.22–14.90) | +0.3%, overlap |
| tcp | 1 | base-call-spawned | 44,890.37 (43,723.55–45,248.29) | 44,271.49 (44,028.22–45,196.03) | -1.4%, overlap | 14.65 (14.43–15.31) | 14.82 (14.34–15.20) | +1.2%, overlap |
| tcp | 1 | base-connection | 53,663.52 (53,364.55–54,850.96) | 53,701.99 (53,381.89–55,299.74) | +0.1%, overlap | 9.40 (9.31–9.53) | 9.32 (9.29–9.61) | -0.8%, overlap |
| tcp | 1 | base-open | 44,510.21 (44,244.74–45,042.16) | 44,546.86 (44,369.85–45,804.90) | +0.1%, overlap | 15.11 (14.75–15.35) | 14.73 (14.64–15.04) | -2.5%, overlap |
| tcp | 1 | base-open-spawned | 44,891.02 (43,706.86–45,330.21) | 44,632.62 (44,198.09–45,612.78) | -0.6%, overlap | 14.65 (14.51–14.96) | 14.96 (14.49–15.33) | +2.1%, overlap |
| tcp | 32 | base-call | 93,953.83 (91,600.73–97,152.20) | 94,583.15 (86,401.61–98,839.67) | +0.7%, overlap | 8.65 (8.53–8.79) | 8.63 (8.36–9.00) | -0.2%, overlap |
| tcp | 32 | base-call-spawned | 96,465.05 (89,157.86–97,851.69) | 95,077.82 (89,005.10–99,875.70) | -1.4%, overlap | 8.58 (8.44–8.89) | 8.51 (8.32–8.98) | -0.7%, overlap |
| tcp | 32 | base-connection | 172,504.93 (161,143.71–178,399.31) | 173,619.63 (168,249.79–174,150.68) | +0.6%, overlap | 4.45 (4.32–4.79) | 4.43 (4.37–4.50) | -0.4%, overlap |
| tcp | 32 | base-open | 94,652.21 (93,090.29–98,110.54) | 90,524.43 (87,982.74–94,128.85) | -4.4%, overlap | 8.68 (8.41–8.70) | 8.86 (8.72–9.02) | +2.1%, apart, worse |
| tcp | 32 | base-open-spawned | 92,706.69 (89,120.31–95,366.69) | 92,407.40 (89,098.51–96,477.57) | -0.3%, overlap | 8.67 (8.66–9.02) | 8.78 (8.65–8.86) | +1.3%, overlap |
| tls | 1 | base-call | 35,623.87 (35,353.92–36,189.31) | 35,654.85 (35,086.19–35,764.37) | +0.1%, overlap | 18.46 (18.03–18.69) | 18.34 (17.78–18.61) | -0.7%, overlap |
| tls | 1 | base-call-spawned | 35,805.72 (35,557.06–36,910.41) | 35,775.54 (34,668.79–35,993.14) | -0.1%, overlap | 18.38 (17.94–18.52) | 18.44 (18.20–18.63) | +0.3%, overlap |
| tls | 1 | base-connection | 42,689.31 (42,167.66–43,242.50) | 42,855.05 (42,045.81–43,045.68) | +0.4%, overlap | 12.62 (12.47–12.72) | 12.78 (12.68–12.87) | +1.2%, overlap |
| tls | 1 | base-open | 35,952.02 (35,097.24–36,868.93) | 35,899.65 (35,364.33–36,049.70) | -0.1%, overlap | 18.59 (18.51–18.69) | 18.48 (18.17–19.00) | -0.6%, overlap |
| tls | 1 | base-open-spawned | 35,965.58 (35,480.89–36,353.00) | 35,927.73 (35,129.45–36,081.50) | -0.1%, overlap | 18.68 (18.50–19.07) | 18.56 (18.14–18.77) | -0.7%, overlap |
| tls | 32 | base-call | 70,817.75 (69,524.26–71,423.45) | 68,925.12 (67,180.55–72,330.04) | -2.7%, overlap | 11.67 (11.64–12.11) | 11.98 (11.43–12.29) | +2.7%, overlap |
| tls | 32 | base-call-spawned | 69,728.21 (68,366.88–72,430.04) | 69,153.57 (67,348.70–70,813.56) | -0.8%, overlap | 11.80 (11.42–12.13) | 12.00 (11.72–12.45) | +1.7%, overlap |
| tls | 32 | base-connection | 118,800.46 (111,553.33–122,255.43) | 115,785.87 (112,391.00–120,244.94) | -2.5%, overlap | 6.80 (6.60–7.28) | 7.00 (6.77–7.27) | +2.9%, overlap |
| tls | 32 | base-open | 68,607.41 (66,925.41–70,611.33) | 68,619.06 (67,090.58–70,880.34) | +0.0%, overlap | 12.28 (11.79–12.47) | 12.15 (11.70–12.40) | -1.1%, overlap |
| tls | 32 | base-open-spawned | 68,603.50 (67,430.93–70,827.43) | 69,542.64 (68,779.75–70,751.91) | +1.4%, overlap | 12.03 (11.86–12.43) | 11.95 (11.68–12.06) | -0.7%, overlap |

## Proxy (run.py, proxy against before-proxy, five repeats)

### default

| storage | case | connections | main CPU µs/request | step 3 | difference | ranges |
| --- | --- | --- | --- | --- | --- | --- |
| heap | both-65536 | 1 | 82.81 (82.21–83.98) | 81.72 (81.15–83.23) | -1.3% | overlap |
| heap | both-65536 | 32 | 72.36 (71.76–73.42) | 70.96 (70.69–71.33) | -1.9% | apart, better |
| heap | hello | 1 | 26.55 (26.44–26.82) | 26.11 (25.63–27.57) | -1.7% | overlap |
| heap | hello | 32 | 14.09 (13.71–14.38) | 13.72 (13.52–14.43) | -2.7% | overlap |
| heap | response-1048576 | 1 | 387.94 (380.52–389.51) | 385.61 (379.89–395.04) | -0.6% | overlap |
| heap | response-1048576 | 32 | 422.31 (415.20–461.34) | 420.32 (415.72–424.04) | -0.5% | overlap |
| heap | upload-1048576 | 1 | 445.18 (439.77–452.79) | 448.06 (434.87–455.70) | +0.6% | overlap |
| heap | upload-1048576 | 32 | 478.60 (470.87–484.25) | 464.30 (461.29–488.82) | -3.0% | overlap |
| heap | upload-chunked-1048576 | 1 | 673.06 (663.53–695.41) | 665.51 (653.86–676.05) | -1.1% | overlap |
| heap | upload-chunked-1048576 | 32 | 692.91 (691.30–721.59) | 696.43 (688.82–702.03) | +0.5% | overlap |
| pooled | both-65536 | 1 | 81.99 (81.50–83.50) | 80.72 (79.69–81.45) | -1.5% | apart, better |
| pooled | both-65536 | 32 | 73.57 (73.13–75.27) | 71.92 (71.27–72.79) | -2.2% | apart, better |
| pooled | hello | 1 | 26.59 (26.42–27.44) | 26.32 (26.07–26.52) | -1.0% | overlap |
| pooled | hello | 32 | 14.16 (14.07–14.34) | 13.79 (13.61–14.28) | -2.6% | overlap |
| pooled | response-1048576 | 1 | 386.90 (385.36–389.69) | 381.95 (379.15–402.12) | -1.3% | overlap |
| pooled | response-1048576 | 32 | 423.72 (418.92–431.36) | 423.33 (414.51–429.91) | -0.1% | overlap |
| pooled | upload-1048576 | 1 | 440.68 (438.89–447.43) | 443.39 (433.16–451.14) | +0.6% | overlap |
| pooled | upload-1048576 | 32 | 475.80 (469.44–478.57) | 471.37 (460.74–476.37) | -0.9% | overlap |
| pooled | upload-chunked-1048576 | 1 | 669.71 (656.00–686.60) | 661.72 (656.47–666.39) | -1.2% | overlap |
| pooled | upload-chunked-1048576 | 32 | 694.19 (693.00–705.86) | 686.67 (678.64–691.65) | -1.1% | apart, better |

### aligned

| storage | case | connections | main CPU µs/request | step 3 | difference | ranges |
| --- | --- | --- | --- | --- | --- | --- |
| heap | both-65536 | 1 | 83.80 (81.36–84.47) | 82.02 (81.34–83.11) | -2.1% | overlap |
| heap | both-65536 | 32 | 73.03 (72.95–73.48) | 71.95 (71.11–72.63) | -1.5% | apart, better |
| heap | hello | 1 | 26.50 (26.44–26.71) | 26.51 (26.30–26.98) | +0.0% | overlap |
| heap | hello | 32 | 14.08 (13.84–14.13) | 14.34 (14.11–14.73) | +1.9% | overlap |
| heap | response-1048576 | 1 | 383.72 (379.58–387.29) | 388.11 (378.43–403.92) | +1.1% | overlap |
| heap | response-1048576 | 32 | 424.97 (420.79–428.48) | 420.40 (409.13–424.99) | -1.1% | overlap |
| heap | upload-1048576 | 1 | 443.74 (441.16–447.81) | 436.66 (429.73–447.62) | -1.6% | overlap |
| heap | upload-1048576 | 32 | 483.24 (477.32–493.30) | 478.95 (471.12–487.32) | -0.9% | overlap |
| heap | upload-chunked-1048576 | 1 | 670.43 (660.41–682.71) | 660.28 (656.46–675.75) | -1.5% | overlap |
| heap | upload-chunked-1048576 | 32 | 703.36 (696.30–716.80) | 699.71 (693.05–704.56) | -0.5% | overlap |
| pooled | both-65536 | 1 | 82.63 (81.62–83.51) | 81.71 (81.21–83.12) | -1.1% | overlap |
| pooled | both-65536 | 32 | 74.92 (72.99–75.42) | 72.23 (72.00–74.43) | -3.6% | overlap |
| pooled | hello | 1 | 26.70 (26.23–27.75) | 26.40 (25.93–27.05) | -1.1% | overlap |
| pooled | hello | 32 | 14.06 (13.74–14.63) | 14.20 (13.81–14.35) | +0.9% | overlap |
| pooled | response-1048576 | 1 | 390.44 (381.42–403.95) | 381.01 (380.03–387.28) | -2.4% | overlap |
| pooled | response-1048576 | 32 | 427.26 (422.88–428.89) | 424.32 (418.26–434.07) | -0.7% | overlap |
| pooled | upload-1048576 | 1 | 447.36 (442.79–459.21) | 438.14 (437.77–441.72) | -2.1% | apart, better |
| pooled | upload-1048576 | 32 | 473.75 (468.39–479.69) | 465.54 (463.94–472.07) | -1.7% | overlap |
| pooled | upload-chunked-1048576 | 1 | 662.05 (648.97–674.56) | 669.25 (656.56–683.63) | +1.1% | overlap |
| pooled | upload-chunked-1048576 | 32 | 690.82 (684.65–727.54) | 693.56 (691.57–700.22) | +0.4% | overlap |

## In process (five alternating rounds on CPU 3; instructions a unit counted once)

Cases apart and slower in both build kinds: 30: fanout adopted/1024/256, fanout adopted/125/256, fanout adopted/16/16, fanout adopted/16/256, fanout assembled/1024/256, fanout assembled/125/256, fanout assembled/16/256, fanout built/1024/256, fanout built/125/256, fanout built/16/256, fanout copy/1024/256, fanout copy/125/1, fanout copy/125/16, fanout copy/125/256, fanout copy/16/256, fanout copy/2049/256, fanout copy/2050/256, fanout direct/1024/1, fanout direct/1024/16, fanout direct/1024/256, fanout direct/125/256, fanout direct/16/256, fanout direct/2049/256, fanout direct/2050/256, fanout shared/125/256, fanout shared/16/16, fanout shared/16/256, fanout-http1 assembled/16384/256, fanout-http1 direct/2049/256, fanout-http1 shared/65536/256

### default: cases with more instructions a unit than main (0)


### aligned: cases with more instructions a unit than main (12)

| family | case | main | step 3 | difference |
| --- | --- | --- | --- | --- |
| fanout | copy/2049/256 | 445.13 | 447.12 | +1.99 (+0.45%) |
| fanout | copy/2050/256 | 445.13 | 447.12 | +1.99 (+0.45%) |
| fanout | copy/16384/256 | 256.31 | 258.30 | +1.99 (+0.78%) |
| fanout | copy/16/256 | 234.25 | 236.24 | +1.99 (+0.85%) |
| fanout | copy/125/256 | 245.25 | 247.24 | +1.99 (+0.81%) |
| fanout | copy/1024/256 | 349.13 | 351.12 | +1.99 (+0.57%) |
| fanout | copy/16384/16 | 260.00 | 261.88 | +1.88 (+0.72%) |
| fanout | copy/1024/16 | 352.94 | 354.82 | +1.88 (+0.53%) |
| fanout | copy/2049/16 | 448.95 | 450.82 | +1.87 (+0.42%) |
| fanout | copy/2050/16 | 448.95 | 450.82 | +1.87 (+0.42%) |
| fanout | copy/16/16 | 237.94 | 239.81 | +1.87 (+0.79%) |
| fanout | copy/125/16 | 248.94 | 250.81 | +1.87 (+0.75%) |

### default: every case

| family | case | main ns | step 3 ns | difference | ranges | main instructions | step 3 | difference |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| bodies-pooled | channel-1024/1024 | 16,469,958.05 (16,343,379.27–16,770,414.50) | 15,931,918.56 (15,681,914.33–16,599,300.67) | -3.3% | overlap | 107,992,195.46 | 106,326,260.41 | -1,665,935.05 |
| bodies-pooled | channel-16384/16384 | 4,167,662.45 (4,138,532.95–4,437,382.65) | 4,093,462.28 (4,022,459.25–4,157,895.95) | -1.8% | overlap | 10,994,933.73 | 10,235,682.50 | -759,251.23 |
| bodies-pooled | channel-4096/4096 | 7,484,607.88 (7,324,186.04–7,577,342.22) | 7,441,165.99 (7,341,000.91–7,768,120.37) | -0.6% | overlap | 43,787,241.52 | 43,525,654.82 | -261,586.70 |
| bodies-pooled | channel-64/64 | 187,993,023.67 (186,989,482.50–192,519,762.50) | 186,186,944.83 (183,220,574.67–187,618,144.50) | -1.0% | overlap | 1,399,352,775.00 | 1,381,963,756.67 | -17,389,018.33 |
| bodies-pooled | channel-8192/8192 | 5,067,406.68 (5,052,840.23–5,268,201.11) | 4,875,646.95 (4,824,934.16–5,008,086.16) | -3.8% | apart, better | 23,246,338.03 | 22,098,488.25 | -1,147,849.78 |
| fanout | adopted/1024/1 | 32.07 (31.99–32.53) | 32.90 (32.42–33.28) | +2.6% | overlap | 409.00 | 406.00 | -3.00 |
| fanout | adopted/1024/16 | 38.26 (37.98–40.23) | 38.49 (38.24–39.88) | +0.6% | overlap | 353.69 | 351.63 | -2.06 |
| fanout | adopted/1024/256 | 53.73 (52.89–54.01) | 54.98 (54.90–55.27) | +2.3% | apart, worse | 350.11 | 348.11 | -2.00 |
| fanout | adopted/1048576/1 | 36.59 (35.90–37.32) | 34.95 (34.54–35.44) | -4.5% | apart, better | 345.08 | 340.08 | -5.00 |
| fanout | adopted/1048576/16 | 32.18 (31.91–33.16) | 31.20 (30.93–31.92) | -3.0% | overlap | 289.77 | 285.70 | -4.07 |
| fanout | adopted/1048576/256 | 31.58 (31.34–33.41) | 31.30 (31.04–32.19) | -0.9% | overlap | 283.25 | 279.25 | -4.00 |
| fanout | adopted/125/1 | 27.12 (27.07–27.40) | 25.92 (25.84–26.47) | -4.4% | apart, better | 305.00 | 302.00 | -3.00 |
| fanout | adopted/125/16 | 23.70 (23.20–24.04) | 22.22 (22.01–22.94) | -6.2% | apart, better | 249.69 | 247.63 | -2.06 |
| fanout | adopted/125/256 | 23.80 (23.73–23.97) | 25.69 (25.22–25.84) | +7.9% | apart, worse | 246.23 | 244.23 | -2.00 |
| fanout | adopted/16/1 | 22.80 (22.74–22.98) | 25.03 (24.86–25.35) | +9.8% | apart, worse | 294.00 | 291.00 | -3.00 |
| fanout | adopted/16/16 | 18.39 (18.31–18.64) | 20.85 (20.69–20.91) | +13.4% | apart, worse | 238.69 | 236.63 | -2.06 |
| fanout | adopted/16/256 | 19.23 (19.19–19.56) | 21.68 (20.87–21.78) | +12.7% | apart, worse | 235.23 | 233.23 | -2.00 |
| fanout | adopted/16384/1 | 35.43 (35.07–36.51) | 34.08 (33.85–34.68) | -3.8% | apart, better | 338.06 | 333.06 | -5.00 |
| fanout | adopted/16384/16 | 31.40 (30.96–31.90) | 30.45 (30.23–30.59) | -3.0% | apart, better | 282.75 | 278.69 | -4.06 |
| fanout | adopted/16384/256 | 31.26 (31.03–31.94) | 30.88 (30.71–31.68) | -1.2% | overlap | 279.29 | 275.29 | -4.00 |
| fanout | adopted/2049/1 | 35.40 (35.13–36.19) | 34.37 (34.09–35.40) | -2.9% | overlap | 338.01 | 333.01 | -5.00 |
| fanout | adopted/2049/16 | 31.79 (31.43–31.87) | 30.51 (30.14–30.82) | -4.0% | apart, better | 282.70 | 278.63 | -4.07 |
| fanout | adopted/2049/256 | 31.24 (31.20–31.61) | 30.77 (30.48–30.90) | -1.5% | apart, better | 279.24 | 275.23 | -4.01 |
| fanout | adopted/2050/1 | 35.48 (35.27–36.17) | 34.09 (33.87–34.39) | -3.9% | apart, better | 338.01 | 333.01 | -5.00 |
| fanout | adopted/2050/16 | 31.58 (31.42–31.85) | 30.43 (30.36–30.63) | -3.6% | apart, better | 282.70 | 278.63 | -4.07 |
| fanout | adopted/2050/256 | 31.21 (31.01–31.81) | 30.88 (30.35–31.46) | -1.1% | overlap | 279.24 | 275.23 | -4.01 |
| fanout | adopted/65536/1 | 35.63 (35.46–35.84) | 34.64 (34.31–35.14) | -2.8% | apart, better | 341.25 | 336.26 | -4.99 |
| fanout | adopted/65536/16 | 31.57 (31.49–31.75) | 30.95 (30.70–31.77) | -2.0% | overlap | 285.94 | 281.88 | -4.06 |
| fanout | adopted/65536/256 | 31.38 (31.31–32.60) | 31.42 (31.19–31.76) | +0.1% | overlap | 282.49 | 278.48 | -4.01 |
| fanout | assembled/1024/1 | 32.20 (32.14–33.30) | 32.14 (32.08–32.77) | -0.2% | overlap | 409.00 | 406.00 | -3.00 |
| fanout | assembled/1024/16 | 38.02 (36.71–38.71) | 38.46 (38.00–39.50) | +1.2% | overlap | 353.69 | 351.63 | -2.06 |
| fanout | assembled/1024/256 | 53.16 (52.85–53.52) | 55.02 (54.75–55.34) | +3.5% | apart, worse | 350.11 | 348.11 | -2.00 |
| fanout | assembled/1048576/1 | 36.23 (35.80–36.78) | 34.58 (34.50–36.92) | -4.6% | overlap | 345.08 | 340.08 | -5.00 |
| fanout | assembled/1048576/16 | 32.54 (31.99–33.00) | 31.20 (31.15–31.25) | -4.1% | apart, better | 289.77 | 285.70 | -4.07 |
| fanout | assembled/1048576/256 | 32.16 (31.44–33.00) | 31.51 (31.30–31.72) | -2.0% | overlap | 283.25 | 279.25 | -4.00 |
| fanout | assembled/125/1 | 23.89 (23.60–25.30) | 25.95 (25.76–26.56) | +8.6% | apart, worse | 305.00 | 302.00 | -3.00 |
| fanout | assembled/125/16 | 22.20 (22.09–23.14) | 22.34 (21.91–22.91) | +0.6% | overlap | 249.69 | 247.63 | -2.06 |
| fanout | assembled/125/256 | 23.78 (23.69–24.13) | 25.29 (25.11–25.92) | +6.3% | apart, worse | 246.23 | 244.23 | -2.00 |
| fanout | assembled/16/1 | 22.95 (22.62–23.53) | 25.12 (24.91–25.93) | +9.5% | apart, worse | 294.00 | 291.00 | -3.00 |
| fanout | assembled/16/16 | 18.37 (18.33–18.44) | 20.80 (20.72–21.48) | +13.2% | apart, worse | 238.69 | 236.63 | -2.06 |
| fanout | assembled/16/256 | 19.21 (18.97–19.47) | 21.37 (21.05–21.70) | +11.2% | apart, worse | 235.23 | 233.23 | -2.00 |
| fanout | assembled/16384/1 | 35.40 (35.12–35.60) | 34.25 (33.83–34.40) | -3.2% | apart, better | 338.06 | 333.06 | -5.00 |
| fanout | assembled/16384/16 | 31.29 (31.04–31.49) | 30.38 (30.19–30.95) | -2.9% | apart, better | 282.75 | 278.69 | -4.06 |
| fanout | assembled/16384/256 | 31.49 (31.25–32.01) | 31.10 (30.63–31.93) | -1.2% | overlap | 279.29 | 275.29 | -4.00 |
| fanout | assembled/2049/1 | 35.40 (35.07–36.19) | 34.12 (33.97–34.80) | -3.6% | apart, better | 338.01 | 333.01 | -5.00 |
| fanout | assembled/2049/16 | 31.58 (31.35–33.15) | 30.28 (30.25–30.52) | -4.1% | apart, better | 282.70 | 278.63 | -4.07 |
| fanout | assembled/2049/256 | 31.71 (31.18–31.91) | 31.36 (31.01–31.79) | -1.1% | overlap | 279.24 | 275.23 | -4.01 |
| fanout | assembled/2050/1 | 35.60 (35.14–35.77) | 33.95 (33.84–34.56) | -4.6% | apart, better | 338.01 | 333.01 | -5.00 |
| fanout | assembled/2050/16 | 32.04 (31.38–32.44) | 30.39 (30.14–30.60) | -5.1% | apart, better | 282.70 | 278.63 | -4.07 |
| fanout | assembled/2050/256 | 31.47 (31.15–31.62) | 30.83 (30.62–31.32) | -2.0% | overlap | 279.24 | 275.23 | -4.01 |
| fanout | assembled/65536/1 | 35.79 (35.46–36.55) | 34.83 (34.37–35.30) | -2.7% | apart, better | 341.25 | 336.25 | -5.00 |
| fanout | assembled/65536/16 | 32.16 (31.66–34.29) | 31.27 (30.98–31.61) | -2.8% | apart, better | 285.94 | 281.88 | -4.06 |
| fanout | assembled/65536/256 | 31.52 (31.38–31.76) | 31.74 (31.16–32.12) | +0.7% | overlap | 282.49 | 278.48 | -4.01 |
| fanout | built/1024/1 | 32.34 (32.15–33.12) | 32.42 (32.35–32.77) | +0.2% | overlap | 409.00 | 406.00 | -3.00 |
| fanout | built/1024/16 | 38.28 (38.14–40.81) | 39.02 (38.66–39.38) | +1.9% | overlap | 353.69 | 351.63 | -2.06 |
| fanout | built/1024/256 | 53.87 (53.01–54.68) | 55.10 (54.83–55.91) | +2.3% | apart, worse | 350.11 | 348.11 | -2.00 |
| fanout | built/1048576/1 | 35.85 (35.81–36.34) | 34.90 (34.55–35.62) | -2.6% | apart, better | 350.08 | 340.08 | -10.00 |
| fanout | built/1048576/16 | 32.05 (31.99–34.92) | 31.40 (31.08–31.86) | -2.0% | apart, better | 294.77 | 285.70 | -9.07 |
| fanout | built/1048576/256 | 31.89 (31.72–32.06) | 31.55 (31.44–31.69) | -1.1% | apart, better | 288.25 | 279.25 | -9.00 |
| fanout | built/125/1 | 23.49 (23.36–23.78) | 25.84 (25.81–26.00) | +10.0% | apart, worse | 305.00 | 302.00 | -3.00 |
| fanout | built/125/16 | 23.61 (23.24–24.23) | 23.14 (22.17–24.26) | -2.0% | overlap | 249.69 | 247.63 | -2.06 |
| fanout | built/125/256 | 23.89 (23.78–24.80) | 25.31 (25.06–25.44) | +5.9% | apart, worse | 246.23 | 244.23 | -2.00 |
| fanout | built/16/1 | 22.85 (22.66–23.30) | 25.05 (24.96–25.49) | +9.6% | apart, worse | 294.00 | 291.00 | -3.00 |
| fanout | built/16/16 | 18.42 (18.35–18.78) | 20.65 (20.62–21.01) | +12.1% | apart, worse | 238.69 | 236.63 | -2.06 |
| fanout | built/16/256 | 19.28 (19.15–19.72) | 21.15 (21.04–21.67) | +9.7% | apart, worse | 235.23 | 233.23 | -2.00 |
| fanout | built/16384/1 | 35.44 (35.12–36.50) | 34.02 (33.80–34.65) | -4.0% | apart, better | 343.06 | 333.06 | -10.00 |
| fanout | built/16384/16 | 31.40 (31.02–31.69) | 30.55 (30.51–31.35) | -2.7% | overlap | 287.75 | 278.69 | -9.06 |
| fanout | built/16384/256 | 31.16 (31.11–31.59) | 31.03 (30.85–31.45) | -0.4% | overlap | 284.29 | 275.29 | -9.00 |
| fanout | built/2049/1 | 35.35 (35.14–35.77) | 34.14 (33.96–34.47) | -3.4% | apart, better | 343.01 | 333.01 | -10.00 |
| fanout | built/2049/16 | 31.46 (31.19–31.95) | 30.17 (30.14–31.27) | -4.1% | overlap | 287.70 | 278.63 | -9.07 |
| fanout | built/2049/256 | 31.32 (31.05–31.42) | 31.04 (30.51–31.59) | -0.9% | overlap | 284.24 | 275.23 | -9.01 |
| fanout | built/2050/1 | 35.11 (35.03–35.73) | 34.05 (33.92–35.76) | -3.0% | overlap | 343.01 | 333.01 | -10.00 |
| fanout | built/2050/16 | 31.33 (31.18–32.03) | 30.44 (30.05–30.82) | -2.8% | apart, better | 287.70 | 278.63 | -9.07 |
| fanout | built/2050/256 | 31.46 (31.29–32.39) | 31.12 (30.97–32.04) | -1.1% | overlap | 284.24 | 275.23 | -9.01 |
| fanout | built/65536/1 | 35.99 (35.84–37.20) | 34.53 (34.39–34.64) | -4.1% | apart, better | 346.25 | 336.25 | -10.00 |
| fanout | built/65536/16 | 31.68 (31.52–32.50) | 30.93 (30.65–31.63) | -2.4% | overlap | 290.94 | 281.88 | -9.06 |
| fanout | built/65536/256 | 31.92 (31.28–32.18) | 31.52 (30.95–31.84) | -1.3% | overlap | 287.49 | 278.48 | -9.01 |
| fanout | copy/1024/1 | 32.79 (32.42–33.16) | 32.62 (32.52–32.75) | -0.5% | overlap | 406.00 | 405.00 | -1.00 |
| fanout | copy/1024/16 | 38.62 (37.85–41.20) | 39.86 (38.78–42.13) | +3.2% | overlap | 347.88 | 347.82 | -0.06 |
| fanout | copy/1024/256 | 53.69 (53.15–54.21) | 54.96 (54.61–55.42) | +2.4% | apart, worse | 344.12 | 344.12 | +0.00 |
| fanout | copy/1048576/1 | 421,924.44 (420,495.88–423,905.15) | 422,854.27 (419,718.71–425,561.99) | +0.2% | overlap | 1,197.36 | 1,116.25 | -81.11 |
| fanout | copy/1048576/16 | 422,593.16 (420,624.80–425,399.24) | 424,743.72 (420,763.74–426,472.58) | +0.5% | overlap | 1,138.10 | 1,058.99 | -79.11 |
| fanout | copy/1048576/256 | 426,890.74 (424,502.65–434,937.76) | 428,343.97 (424,642.62–430,662.29) | +0.3% | overlap | 1,131.32 | 1,052.43 | -78.89 |
| fanout | copy/125/1 | 24.39 (24.15–24.51) | 33.29 (33.23–35.69) | +36.5% | apart, worse | 302.00 | 301.00 | -1.00 |
| fanout | copy/125/16 | 20.91 (20.64–21.14) | 24.23 (23.56–25.36) | +15.9% | apart, worse | 243.88 | 243.81 | -0.07 |
| fanout | copy/125/256 | 24.09 (23.89–24.47) | 25.45 (25.17–26.28) | +5.6% | apart, worse | 240.24 | 240.24 | +0.00 |
| fanout | copy/16/1 | 23.07 (22.86–23.29) | 23.91 (23.81–24.60) | +3.6% | apart, worse | 291.00 | 290.00 | -1.00 |
| fanout | copy/16/16 | 19.12 (19.00–19.38) | 20.42 (20.10–20.51) | +6.8% | apart, worse | 232.88 | 232.81 | -0.07 |
| fanout | copy/16/256 | 19.53 (19.01–19.90) | 21.94 (21.25–22.43) | +12.3% | apart, worse | 229.24 | 229.24 | +0.00 |
| fanout | copy/16384/1 | 306.93 (301.62–316.15) | 290.77 (287.91–302.68) | -5.3% | overlap | 313.06 | 312.06 | -1.00 |
| fanout | copy/16384/16 | 364.03 (359.41–370.50) | 351.94 (347.88–360.45) | -3.3% | overlap | 254.94 | 254.88 | -0.06 |
| fanout | copy/16384/256 | 386.78 (383.08–392.54) | 384.68 (383.48–392.12) | -0.5% | overlap | 251.31 | 251.30 | -0.01 |
| fanout | copy/2049/1 | 40.65 (40.22–40.83) | 40.48 (40.43–42.01) | -0.4% | overlap | 502.01 | 501.01 | -1.00 |
| fanout | copy/2049/16 | 58.50 (57.81–59.03) | 58.76 (57.64–59.09) | +0.4% | overlap | 443.88 | 443.82 | -0.06 |
| fanout | copy/2049/256 | 82.26 (81.74–83.02) | 84.34 (83.30–85.56) | +2.5% | apart, worse | 440.13 | 440.12 | -0.01 |
| fanout | copy/2050/1 | 40.72 (40.35–41.52) | 40.44 (40.23–40.81) | -0.7% | overlap | 502.01 | 501.01 | -1.00 |
| fanout | copy/2050/16 | 57.99 (57.37–58.58) | 58.55 (57.72–59.53) | +1.0% | overlap | 443.88 | 443.82 | -0.06 |
| fanout | copy/2050/256 | 81.89 (81.38–82.97) | 83.76 (83.44–84.14) | +2.3% | apart, worse | 440.13 | 440.12 | -0.01 |
| fanout | copy/65536/1 | 1,556.20 (1,526.20–1,692.72) | 1,508.51 (1,480.26–1,542.88) | -3.1% | overlap | 954.26 | 874.25 | -80.01 |
| fanout | copy/65536/16 | 1,731.56 (1,718.67–1,776.11) | 1,800.85 (1,701.15–1,815.50) | +4.0% | overlap | 1,061.13 | 982.07 | -79.06 |
| fanout | copy/65536/256 | 2,860.58 (2,841.97–2,886.89) | 2,850.62 (2,849.61–2,874.40) | -0.3% | overlap | 1,217.00 | 1,138.25 | -78.75 |
| fanout | direct/1024/1 | 32.14 (32.06–32.43) | 32.83 (32.64–32.97) | +2.1% | apart, worse | 417.00 | 414.00 | -3.00 |
| fanout | direct/1024/16 | 37.80 (37.61–38.38) | 39.40 (38.98–39.73) | +4.2% | apart, worse | 356.07 | 354.00 | -2.07 |
| fanout | direct/1024/256 | 52.92 (52.49–53.12) | 54.59 (53.92–55.16) | +3.2% | apart, worse | 352.13 | 350.13 | -2.00 |
| fanout | direct/1048576/1 | 418,605.92 (414,877.70–422,306.84) | 418,861.72 (415,546.80–421,090.25) | +0.1% | overlap | 1,205.86 | 1,124.13 | -81.73 |
| fanout | direct/1048576/16 | 420,423.52 (417,378.66–424,611.84) | 420,603.58 (414,943.32–421,016.87) | +0.0% | overlap | 1,146.57 | 1,064.33 | -82.24 |
| fanout | direct/1048576/256 | 423,211.23 (422,279.20–426,690.60) | 426,326.94 (420,833.70–428,854.05) | +0.7% | overlap | 1,138.74 | 1,057.31 | -81.43 |
| fanout | direct/125/1 | 27.30 (27.16–27.82) | 25.66 (25.41–25.93) | -6.0% | apart, better | 313.00 | 310.00 | -3.00 |
| fanout | direct/125/16 | 23.57 (22.99–24.47) | 22.11 (21.82–23.24) | -6.2% | overlap | 252.06 | 250.00 | -2.06 |
| fanout | direct/125/256 | 23.94 (23.68–25.12) | 25.59 (25.38–25.76) | +6.9% | apart, worse | 248.25 | 246.25 | -2.00 |
| fanout | direct/16/1 | 21.95 (21.84–22.17) | 24.03 (23.97–24.14) | +9.5% | apart, worse | 302.00 | 299.00 | -3.00 |
| fanout | direct/16/16 | 17.66 (17.57–18.84) | 20.12 (20.05–20.50) | +13.9% | apart, worse | 241.06 | 239.00 | -2.06 |
| fanout | direct/16/256 | 19.29 (19.12–19.42) | 21.40 (21.07–21.97) | +10.9% | apart, worse | 237.25 | 235.25 | -2.00 |
| fanout | direct/16384/1 | 320.79 (312.05–325.74) | 310.96 (300.90–316.26) | -3.1% | overlap | 324.06 | 321.06 | -3.00 |
| fanout | direct/16384/16 | 378.86 (369.27–397.26) | 374.37 (367.70–378.87) | -1.2% | overlap | 263.13 | 261.06 | -2.07 |
| fanout | direct/16384/256 | 389.23 (384.30–404.24) | 387.87 (378.66–393.88) | -0.3% | overlap | 259.32 | 257.31 | -2.01 |
| fanout | direct/2049/1 | 41.05 (40.18–41.36) | 40.63 (40.08–41.40) | -1.0% | overlap | 513.01 | 510.01 | -3.00 |
| fanout | direct/2049/16 | 57.65 (56.60–63.63) | 58.61 (58.28–59.03) | +1.7% | overlap | 452.07 | 450.01 | -2.06 |
| fanout | direct/2049/256 | 82.29 (81.24–82.77) | 84.66 (84.14–86.52) | +2.9% | apart, worse | 448.14 | 446.13 | -2.01 |
| fanout | direct/2050/1 | 40.57 (40.34–42.26) | 40.63 (40.50–41.30) | +0.1% | overlap | 513.01 | 510.01 | -3.00 |
| fanout | direct/2050/16 | 58.34 (56.91–58.50) | 59.07 (58.05–59.50) | +1.3% | overlap | 452.07 | 450.01 | -2.06 |
| fanout | direct/2050/256 | 81.84 (81.65–82.70) | 84.71 (84.32–84.79) | +3.5% | apart, worse | 448.14 | 446.13 | -2.01 |
| fanout | direct/65536/1 | 1,568.51 (1,562.19–1,608.50) | 1,531.40 (1,518.82–1,549.26) | -2.4% | apart, better | 1,010.26 | 928.25 | -82.01 |
| fanout | direct/65536/16 | 1,749.29 (1,715.30–1,769.51) | 1,728.82 (1,719.78–1,754.03) | -1.2% | overlap | 1,068.32 | 987.26 | -81.06 |
| fanout | direct/65536/256 | 2,880.31 (2,862.68–2,894.26) | 2,888.46 (2,844.83–2,890.31) | +0.3% | overlap | 1,224.30 | 1,144.40 | -79.90 |
| fanout | shared/1024/1 | 32.19 (32.04–32.63) | 32.39 (32.36–35.41) | +0.6% | overlap | 415.00 | 412.00 | -3.00 |
| fanout | shared/1024/16 | 38.06 (37.44–40.90) | 38.87 (38.33–39.08) | +2.1% | overlap | 354.07 | 352.00 | -2.07 |
| fanout | shared/1024/256 | 53.30 (53.00–54.07) | 54.98 (54.59–55.75) | +3.2% | apart, worse | 350.13 | 348.13 | -2.00 |
| fanout | shared/1048576/1 | 35.84 (35.78–36.44) | 34.80 (34.73–35.19) | -2.9% | apart, better | 351.08 | 346.08 | -5.00 |
| fanout | shared/1048576/16 | 32.18 (31.97–33.33) | 31.06 (30.95–34.11) | -3.5% | overlap | 290.14 | 286.08 | -4.06 |
| fanout | shared/1048576/256 | 31.78 (31.44–37.48) | 31.58 (31.13–32.06) | -0.6% | overlap | 283.27 | 279.27 | -4.00 |
| fanout | shared/125/1 | 27.18 (27.05–27.33) | 26.49 (26.34–26.85) | -2.5% | apart, better | 311.00 | 308.00 | -3.00 |
| fanout | shared/125/16 | 23.82 (23.38–24.55) | 22.42 (22.15–23.20) | -5.9% | apart, better | 250.06 | 248.00 | -2.06 |
| fanout | shared/125/256 | 23.90 (23.59–24.29) | 25.85 (25.63–26.11) | +8.2% | apart, worse | 246.25 | 244.25 | -2.00 |
| fanout | shared/16/1 | 22.95 (22.71–23.23) | 25.39 (25.13–25.46) | +10.6% | apart, worse | 300.00 | 297.00 | -3.00 |
| fanout | shared/16/16 | 18.51 (18.38–18.98) | 20.91 (20.71–21.70) | +13.0% | apart, worse | 239.06 | 237.00 | -2.06 |
| fanout | shared/16/256 | 19.28 (18.94–19.67) | 21.33 (20.74–21.95) | +10.6% | apart, worse | 235.25 | 233.25 | -2.00 |
| fanout | shared/16384/1 | 35.68 (35.38–36.00) | 34.16 (33.99–34.78) | -4.3% | apart, better | 344.06 | 339.06 | -5.00 |
| fanout | shared/16384/16 | 31.16 (30.87–31.20) | 30.42 (30.31–30.86) | -2.4% | apart, better | 283.13 | 279.06 | -4.07 |
| fanout | shared/16384/256 | 31.29 (30.92–31.70) | 32.18 (30.89–34.22) | +2.8% | overlap | 279.32 | 275.31 | -4.01 |
| fanout | shared/2049/1 | 35.35 (35.03–36.36) | 34.47 (33.83–34.68) | -2.5% | apart, better | 344.01 | 339.01 | -5.00 |
| fanout | shared/2049/16 | 31.63 (31.52–32.22) | 30.22 (30.09–30.32) | -4.5% | apart, better | 283.07 | 279.01 | -4.06 |
| fanout | shared/2049/256 | 31.50 (31.28–31.66) | 31.22 (30.47–31.48) | -0.9% | overlap | 279.26 | 275.26 | -4.00 |
| fanout | shared/2050/1 | 35.16 (35.08–35.60) | 34.48 (33.86–35.22) | -1.9% | overlap | 344.01 | 339.01 | -5.00 |
| fanout | shared/2050/16 | 31.72 (31.50–33.10) | 30.35 (30.31–30.47) | -4.3% | apart, better | 283.07 | 279.01 | -4.06 |
| fanout | shared/2050/256 | 31.48 (31.10–31.68) | 30.82 (30.66–31.08) | -2.1% | apart, better | 279.26 | 275.26 | -4.00 |
| fanout | shared/65536/1 | 36.01 (35.54–36.23) | 34.70 (34.33–34.83) | -3.6% | apart, better | 347.25 | 342.26 | -4.99 |
| fanout | shared/65536/16 | 32.02 (31.44–34.45) | 30.99 (30.68–31.78) | -3.2% | overlap | 286.32 | 282.25 | -4.07 |
| fanout | shared/65536/256 | 31.46 (31.29–31.89) | 31.32 (30.86–34.50) | -0.4% | overlap | 282.51 | 278.50 | -4.01 |
| fanout-http1 | adopted/1048576/1 | 91.85 (90.42–93.56) | 91.07 (89.89–93.64) | -0.8% | overlap | – | – | – |
| fanout-http1 | adopted/1048576/16 | 86.63 (86.52–87.35) | 87.01 (86.42–88.79) | +0.4% | overlap | – | – | – |
| fanout-http1 | adopted/1048576/256 | 88.67 (86.85–90.63) | 90.91 (89.82–91.87) | +2.5% | overlap | – | – | – |
| fanout-http1 | adopted/16384/1 | 90.79 (90.18–91.81) | 89.44 (88.42–90.25) | -1.5% | overlap | – | – | – |
| fanout-http1 | adopted/16384/16 | 87.58 (85.68–88.74) | 87.03 (85.72–92.40) | -0.6% | overlap | – | – | – |
| fanout-http1 | adopted/16384/256 | 87.37 (86.49–90.79) | 89.75 (89.21–90.10) | +2.7% | overlap | – | – | – |
| fanout-http1 | adopted/2049/1 | 90.71 (90.29–91.57) | 91.48 (89.04–91.83) | +0.8% | overlap | – | – | – |
| fanout-http1 | adopted/2049/16 | 87.15 (86.13–88.07) | 86.27 (85.18–86.63) | -1.0% | overlap | – | – | – |
| fanout-http1 | adopted/2049/256 | 88.82 (86.72–89.41) | 89.08 (88.63–89.74) | +0.3% | overlap | – | – | – |
| fanout-http1 | adopted/2050/1 | 91.27 (89.95–93.42) | 91.07 (89.28–98.72) | -0.2% | overlap | – | – | – |
| fanout-http1 | adopted/2050/16 | 86.63 (85.79–87.22) | 87.15 (86.04–88.56) | +0.6% | overlap | – | – | – |
| fanout-http1 | adopted/2050/256 | 87.42 (86.55–87.80) | 89.49 (88.75–90.68) | +2.4% | apart, worse | – | – | – |
| fanout-http1 | adopted/65536/1 | 91.21 (90.00–91.90) | 90.59 (89.64–93.60) | -0.7% | overlap | – | – | – |
| fanout-http1 | adopted/65536/16 | 87.19 (85.99–91.70) | 87.59 (85.99–88.20) | +0.5% | overlap | – | – | – |
| fanout-http1 | adopted/65536/256 | 88.33 (86.99–91.88) | 90.61 (89.24–91.99) | +2.6% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/1 | 91.99 (90.60–92.51) | 90.17 (89.65–91.43) | -2.0% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/16 | 87.82 (86.39–90.80) | 87.17 (86.84–88.52) | -0.7% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/256 | 87.69 (87.12–88.27) | 90.23 (89.64–91.78) | +2.9% | apart, worse | – | – | – |
| fanout-http1 | assembled/16384/1 | 90.56 (89.86–91.58) | 89.68 (88.88–90.24) | -1.0% | overlap | – | – | – |
| fanout-http1 | assembled/16384/16 | 86.84 (86.03–89.01) | 86.51 (86.23–89.44) | -0.4% | overlap | – | – | – |
| fanout-http1 | assembled/16384/256 | 88.54 (86.33–89.28) | 89.54 (89.45–89.94) | +1.1% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/1 | 90.71 (89.88–91.82) | 89.39 (88.78–95.98) | -1.5% | overlap | – | – | – |
| fanout-http1 | assembled/2049/16 | 86.93 (85.89–88.44) | 86.60 (85.44–88.05) | -0.4% | overlap | – | – | – |
| fanout-http1 | assembled/2049/256 | 87.92 (87.23–89.56) | 89.95 (89.54–90.78) | +2.3% | overlap | – | – | – |
| fanout-http1 | assembled/2050/1 | 90.34 (89.87–90.85) | 89.56 (89.14–90.84) | -0.9% | overlap | – | – | – |
| fanout-http1 | assembled/2050/16 | 86.31 (86.01–88.13) | 86.53 (85.21–87.65) | +0.3% | overlap | – | – | – |
| fanout-http1 | assembled/2050/256 | 87.29 (86.84–87.87) | 89.81 (89.70–91.33) | +2.9% | apart, worse | – | – | – |
| fanout-http1 | assembled/65536/1 | 90.92 (90.53–93.58) | 90.33 (89.18–90.81) | -0.6% | overlap | – | – | – |
| fanout-http1 | assembled/65536/16 | 86.31 (85.78–86.80) | 87.68 (87.27–89.48) | +1.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/65536/256 | 88.23 (86.91–90.30) | 90.88 (90.06–95.77) | +3.0% | overlap | – | – | – |
| fanout-http1 | built/1048576/1 | 91.69 (90.65–96.46) | 91.15 (90.05–93.25) | -0.6% | overlap | – | – | – |
| fanout-http1 | built/1048576/16 | 86.85 (86.32–89.25) | 86.66 (85.98–87.71) | -0.2% | overlap | – | – | – |
| fanout-http1 | built/1048576/256 | 88.54 (87.21–89.55) | 91.19 (90.08–92.80) | +3.0% | apart, worse | – | – | – |
| fanout-http1 | built/16384/1 | 90.28 (89.87–90.70) | 90.88 (89.21–91.96) | +0.7% | overlap | – | – | – |
| fanout-http1 | built/16384/16 | 86.75 (85.94–87.98) | 86.69 (85.63–87.75) | -0.1% | overlap | – | – | – |
| fanout-http1 | built/16384/256 | 87.21 (86.05–87.71) | 90.10 (89.61–93.46) | +3.3% | apart, worse | – | – | – |
| fanout-http1 | built/2049/1 | 92.24 (89.69–95.27) | 89.96 (89.09–90.52) | -2.5% | overlap | – | – | – |
| fanout-http1 | built/2049/16 | 86.14 (86.08–86.53) | 85.97 (85.71–90.29) | -0.2% | overlap | – | – | – |
| fanout-http1 | built/2049/256 | 87.99 (86.55–93.01) | 90.72 (89.41–91.76) | +3.1% | overlap | – | – | – |
| fanout-http1 | built/2050/1 | 90.31 (89.92–91.56) | 89.58 (88.98–91.22) | -0.8% | overlap | – | – | – |
| fanout-http1 | built/2050/16 | 88.19 (86.12–89.37) | 85.90 (85.70–87.29) | -2.6% | overlap | – | – | – |
| fanout-http1 | built/2050/256 | 87.53 (86.64–88.39) | 89.57 (89.48–92.14) | +2.3% | apart, worse | – | – | – |
| fanout-http1 | built/65536/1 | 91.60 (90.19–92.17) | 89.59 (89.12–96.51) | -2.2% | overlap | – | – | – |
| fanout-http1 | built/65536/16 | 86.21 (85.69–87.94) | 86.61 (86.27–86.99) | +0.5% | overlap | – | – | – |
| fanout-http1 | built/65536/256 | 86.85 (86.34–88.25) | 91.28 (89.44–94.22) | +5.1% | apart, worse | – | – | – |
| fanout-http1 | copy/1048576/1 | 425,534.28 (421,073.51–428,990.39) | 422,534.60 (420,838.35–424,758.52) | -0.7% | overlap | – | – | – |
| fanout-http1 | copy/1048576/16 | 426,078.88 (421,829.91–428,680.24) | 422,970.84 (420,805.06–430,226.02) | -0.7% | overlap | – | – | – |
| fanout-http1 | copy/1048576/256 | 426,802.94 (423,954.67–433,764.15) | 427,084.37 (423,973.42–431,689.10) | +0.1% | overlap | – | – | – |
| fanout-http1 | copy/16384/1 | 315.05 (311.03–366.47) | 304.34 (301.64–306.99) | -3.4% | apart, better | – | – | – |
| fanout-http1 | copy/16384/16 | 411.65 (408.69–421.92) | 400.83 (394.68–409.15) | -2.6% | overlap | – | – | – |
| fanout-http1 | copy/16384/256 | 491.21 (483.10–504.29) | 488.80 (483.38–494.79) | -0.5% | overlap | – | – | – |
| fanout-http1 | copy/2049/1 | 100.82 (100.54–101.95) | 99.89 (99.64–103.44) | -0.9% | overlap | – | – | – |
| fanout-http1 | copy/2049/16 | 114.16 (112.51–117.03) | 116.74 (114.29–123.37) | +2.3% | overlap | – | – | – |
| fanout-http1 | copy/2049/256 | 139.81 (139.43–140.71) | 143.65 (142.80–146.39) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | copy/2050/1 | 101.59 (100.95–102.67) | 100.88 (99.68–102.64) | -0.7% | overlap | – | – | – |
| fanout-http1 | copy/2050/16 | 113.71 (112.48–116.93) | 116.91 (114.32–119.59) | +2.8% | overlap | – | – | – |
| fanout-http1 | copy/2050/256 | 140.20 (138.62–147.47) | 142.83 (142.23–148.59) | +1.9% | overlap | – | – | – |
| fanout-http1 | copy/65536/1 | 1,493.72 (1,491.73–1,514.88) | 1,545.98 (1,492.91–1,555.53) | +3.5% | overlap | – | – | – |
| fanout-http1 | copy/65536/16 | 1,785.17 (1,778.64–1,806.41) | 1,724.94 (1,719.39–1,766.27) | -3.4% | apart, better | – | – | – |
| fanout-http1 | copy/65536/256 | 2,956.05 (2,948.20–3,055.09) | 2,971.62 (2,959.51–3,049.72) | +0.5% | overlap | – | – | – |
| fanout-http1 | direct/1048576/1 | 417,194.76 (416,857.41–423,102.86) | 418,503.50 (416,065.09–421,805.92) | +0.3% | overlap | – | – | – |
| fanout-http1 | direct/1048576/16 | 419,802.80 (416,142.04–429,295.02) | 418,408.54 (416,729.37–426,743.02) | -0.3% | overlap | – | – | – |
| fanout-http1 | direct/1048576/256 | 424,348.12 (420,581.47–431,510.42) | 424,535.92 (420,761.25–427,814.03) | +0.0% | overlap | – | – | – |
| fanout-http1 | direct/16384/1 | 420.93 (413.98–425.13) | 420.59 (404.17–432.99) | -0.1% | overlap | – | – | – |
| fanout-http1 | direct/16384/16 | 470.48 (463.08–490.40) | 471.56 (464.95–485.27) | +0.2% | overlap | – | – | – |
| fanout-http1 | direct/16384/256 | 505.47 (487.97–511.40) | 497.63 (489.72–506.34) | -1.6% | overlap | – | – | – |
| fanout-http1 | direct/2049/1 | 100.39 (99.38–103.08) | 100.36 (99.23–103.03) | -0.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/16 | 114.00 (113.54–118.45) | 119.74 (115.72–120.15) | +5.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/256 | 139.55 (138.96–140.30) | 144.73 (143.42–146.32) | +3.7% | apart, worse | – | – | – |
| fanout-http1 | direct/2050/1 | 101.19 (99.34–102.25) | 101.66 (99.60–104.86) | +0.5% | overlap | – | – | – |
| fanout-http1 | direct/2050/16 | 115.67 (114.44–117.41) | 116.03 (114.22–120.96) | +0.3% | overlap | – | – | – |
| fanout-http1 | direct/2050/256 | 140.97 (140.01–143.73) | 144.56 (144.16–147.65) | +2.5% | apart, worse | – | – | – |
| fanout-http1 | direct/65536/1 | 1,686.03 (1,673.00–2,096.34) | 1,668.08 (1,610.19–1,680.63) | -1.1% | overlap | – | – | – |
| fanout-http1 | direct/65536/16 | 1,837.91 (1,825.62–1,890.36) | 1,807.48 (1,799.57–1,849.70) | -1.7% | overlap | – | – | – |
| fanout-http1 | direct/65536/256 | 2,995.88 (2,966.08–3,017.45) | 2,997.65 (2,947.26–3,025.78) | +0.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/1 | 91.41 (91.23–92.55) | 90.99 (90.01–91.81) | -0.5% | overlap | – | – | – |
| fanout-http1 | shared/1048576/16 | 87.71 (86.80–92.85) | 87.36 (86.22–88.62) | -0.4% | overlap | – | – | – |
| fanout-http1 | shared/1048576/256 | 88.04 (87.34–89.70) | 90.24 (89.02–90.70) | +2.5% | overlap | – | – | – |
| fanout-http1 | shared/16384/1 | 91.93 (90.63–94.11) | 89.33 (88.94–90.60) | -2.8% | apart, better | – | – | – |
| fanout-http1 | shared/16384/16 | 86.84 (86.33–92.87) | 86.95 (86.00–88.50) | +0.1% | overlap | – | – | – |
| fanout-http1 | shared/16384/256 | 87.28 (86.54–91.31) | 92.97 (88.62–95.52) | +6.5% | overlap | – | – | – |
| fanout-http1 | shared/2049/1 | 91.48 (90.65–92.02) | 89.46 (88.88–90.46) | -2.2% | apart, better | – | – | – |
| fanout-http1 | shared/2049/16 | 86.80 (86.19–87.84) | 86.36 (85.73–92.79) | -0.5% | overlap | – | – | – |
| fanout-http1 | shared/2049/256 | 87.25 (86.90–91.59) | 90.34 (89.00–92.79) | +3.5% | overlap | – | – | – |
| fanout-http1 | shared/2050/1 | 91.47 (90.48–92.90) | 90.46 (89.16–98.27) | -1.1% | overlap | – | – | – |
| fanout-http1 | shared/2050/16 | 86.94 (86.18–87.30) | 86.02 (85.68–86.46) | -1.1% | overlap | – | – | – |
| fanout-http1 | shared/2050/256 | 88.50 (86.90–89.86) | 89.64 (89.33–91.41) | +1.3% | overlap | – | – | – |
| fanout-http1 | shared/65536/1 | 92.22 (90.46–94.85) | 89.96 (89.15–92.32) | -2.5% | overlap | – | – | – |
| fanout-http1 | shared/65536/16 | 86.77 (86.08–87.38) | 86.81 (86.09–89.42) | +0.0% | overlap | – | – | – |
| fanout-http1 | shared/65536/256 | 87.80 (86.96–88.52) | 90.71 (89.01–90.77) | +3.3% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/1 | 99.00 (98.36–99.71) | 100.20 (99.39–101.69) | +1.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/1048576/16 | 94.06 (93.89–94.53) | 95.31 (93.74–96.14) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | adopted/1048576/256 | 94.93 (94.10–96.24) | 96.42 (96.23–97.67) | +1.6% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/1 | 97.69 (96.77–98.69) | 98.54 (97.68–100.94) | +0.9% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/16 | 93.01 (92.30–94.11) | 94.12 (92.73–95.72) | +1.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/256 | 93.22 (92.76–95.27) | 95.82 (94.34–96.42) | +2.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/1 | 97.86 (96.31–98.50) | 97.91 (97.79–98.99) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/16 | 93.53 (91.80–97.44) | 92.75 (92.02–93.40) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/256 | 92.43 (92.10–95.04) | 94.10 (93.93–102.16) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/1 | 96.74 (96.08–97.43) | 98.96 (97.15–99.29) | +2.3% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/16 | 93.18 (92.34–96.29) | 93.42 (92.22–95.67) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/256 | 93.46 (92.40–95.05) | 94.65 (94.21–95.32) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/1 | 97.93 (97.33–99.75) | 98.08 (97.94–100.49) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/16 | 94.85 (93.13–94.96) | 93.94 (93.77–94.82) | -1.0% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/256 | 94.15 (93.27–97.27) | 96.59 (94.71–97.66) | +2.6% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/1 | 98.53 (98.31–102.54) | 100.00 (98.86–102.29) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/16 | 94.95 (94.44–95.81) | 96.97 (94.70–97.98) | +2.1% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/256 | 95.60 (94.34–96.29) | 96.18 (96.02–97.77) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/1 | 96.89 (96.65–99.48) | 98.24 (97.50–98.81) | +1.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/16 | 93.24 (92.62–97.17) | 93.96 (92.98–95.78) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/256 | 94.11 (92.47–95.85) | 94.82 (94.10–96.64) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/1 | 96.90 (96.07–97.87) | 97.85 (96.99–99.44) | +1.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/16 | 93.18 (91.96–93.91) | 92.28 (92.03–93.04) | -1.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/256 | 93.40 (91.82–95.80) | 95.37 (94.77–100.25) | +2.1% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/1 | 96.76 (96.21–97.49) | 97.77 (97.19–101.29) | +1.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/16 | 92.74 (92.06–94.61) | 93.15 (92.64–96.67) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/256 | 92.71 (92.45–94.19) | 95.33 (94.20–98.11) | +2.8% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/65536/1 | 98.66 (97.36–99.36) | 99.04 (98.87–106.00) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/16 | 94.97 (93.50–98.72) | 94.57 (93.70–99.72) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/256 | 94.57 (93.74–96.85) | 96.23 (95.26–96.62) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/1 | 99.13 (98.32–99.61) | 100.25 (99.10–101.70) | +1.1% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/16 | 93.94 (93.64–98.38) | 94.86 (94.14–96.49) | +1.0% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/256 | 96.08 (94.43–100.28) | 97.30 (95.83–98.57) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/1 | 97.37 (96.63–98.18) | 99.01 (97.69–102.31) | +1.7% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/16 | 94.67 (93.36–95.58) | 94.28 (92.54–96.68) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/256 | 92.63 (92.60–95.59) | 95.77 (94.13–97.04) | +3.4% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/1 | 96.53 (96.13–97.35) | 98.20 (97.65–104.65) | +1.7% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2049/16 | 91.54 (91.40–94.63) | 93.19 (92.44–95.78) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/256 | 93.08 (92.89–93.86) | 94.62 (94.06–98.32) | +1.7% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2050/1 | 97.89 (95.86–98.70) | 98.15 (97.16–103.12) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/16 | 92.39 (91.71–93.08) | 92.79 (91.89–96.42) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/256 | 94.82 (91.54–100.12) | 95.44 (94.29–96.23) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/1 | 97.97 (97.00–99.50) | 98.49 (97.94–102.88) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/16 | 92.67 (92.49–93.07) | 92.87 (92.53–94.71) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/256 | 94.61 (93.26–95.87) | 97.35 (94.47–99.75) | +2.9% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/1 | 422,220.97 (420,486.21–426,150.96) | 421,604.89 (418,329.16–423,531.67) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/16 | 424,003.51 (421,397.49–426,401.79) | 426,243.69 (425,063.84–428,975.55) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/256 | 426,640.19 (424,055.72–435,847.87) | 428,072.08 (425,227.85–429,674.62) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/1 | 323.11 (320.09–337.94) | 308.38 (297.40–312.52) | -4.6% | apart, better | – | – | – |
| fanout-http1-chunked | copy/16384/16 | 434.78 (427.78–445.44) | 432.32 (422.09–436.88) | -0.6% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/256 | 491.04 (483.62–502.59) | 492.27 (483.53–499.89) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/1 | 102.08 (101.66–102.58) | 104.33 (102.32–107.07) | +2.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/16 | 114.28 (113.11–117.58) | 114.11 (113.18–115.92) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/256 | 140.30 (138.34–143.64) | 143.44 (142.51–145.69) | +2.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/1 | 102.83 (101.77–105.70) | 103.19 (102.19–104.96) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/16 | 115.89 (113.31–119.84) | 116.90 (113.08–118.51) | +0.9% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/256 | 138.30 (137.70–139.51) | 144.57 (142.94–144.92) | +4.5% | apart, worse | – | – | – |
| fanout-http1-chunked | copy/65536/1 | 1,489.16 (1,474.12–1,621.30) | 1,532.57 (1,498.41–1,563.52) | +2.9% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/16 | 1,828.46 (1,800.16–1,850.56) | 1,789.89 (1,780.10–1,791.24) | -2.1% | apart, better | – | – | – |
| fanout-http1-chunked | copy/65536/256 | 2,971.04 (2,944.20–3,054.58) | 2,989.58 (2,937.08–3,030.06) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/1 | 418,252.53 (415,844.29–424,485.01) | 417,520.26 (415,694.08–419,643.65) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/16 | 423,346.82 (418,282.14–424,675.26) | 417,971.47 (416,794.31–421,603.91) | -1.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/256 | 426,170.95 (420,142.88–427,564.44) | 422,970.79 (419,954.15–424,904.02) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/1 | 430.74 (405.87–433.98) | 426.65 (402.61–435.60) | -0.9% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/16 | 465.40 (461.78–469.43) | 466.59 (459.57–469.49) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/256 | 500.12 (494.55–508.73) | 493.19 (485.19–520.50) | -1.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/1 | 101.63 (100.93–105.50) | 103.41 (101.43–103.63) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/16 | 112.49 (109.54–113.56) | 116.85 (116.50–120.99) | +3.9% | apart, worse | – | – | – |
| fanout-http1-chunked | direct/2049/256 | 138.48 (137.82–144.89) | 145.61 (144.36–159.34) | +5.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/1 | 101.97 (100.88–106.34) | 103.36 (101.49–103.63) | +1.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/16 | 112.34 (109.55–113.32) | 117.02 (116.52–120.59) | +4.2% | apart, worse | – | – | – |
| fanout-http1-chunked | direct/2050/256 | 139.11 (138.46–140.37) | 146.70 (143.80–147.34) | +5.5% | apart, worse | – | – | – |
| fanout-http1-chunked | direct/65536/1 | 1,670.46 (1,622.02–1,725.39) | 1,649.83 (1,616.66–1,697.11) | -1.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/16 | 1,822.30 (1,811.85–1,843.28) | 1,833.95 (1,817.48–2,043.24) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/256 | 2,988.33 (2,954.95–3,004.62) | 2,998.76 (2,979.31–3,067.81) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/1 | 99.84 (98.54–102.33) | 100.89 (99.43–104.53) | +1.1% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/16 | 95.08 (94.04–95.69) | 94.61 (94.47–94.88) | -0.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/256 | 95.25 (93.90–97.92) | 97.04 (95.58–97.83) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/1 | 98.44 (97.77–99.51) | 100.39 (98.36–102.95) | +2.0% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/16 | 93.51 (93.29–93.90) | 94.01 (93.27–94.45) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/256 | 94.46 (93.12–97.31) | 94.58 (94.41–96.89) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/1 | 98.55 (96.74–99.91) | 98.71 (97.96–99.88) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/16 | 92.85 (92.57–95.57) | 93.42 (91.92–94.74) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/256 | 93.09 (92.36–99.11) | 94.77 (94.03–96.80) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/1 | 97.60 (96.73–101.22) | 98.33 (97.99–99.28) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/16 | 92.88 (92.47–94.32) | 93.17 (92.00–96.88) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/256 | 93.05 (92.30–95.76) | 95.17 (94.10–97.36) | +2.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/1 | 99.39 (98.18–99.93) | 99.31 (98.33–105.27) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/16 | 93.78 (93.00–94.55) | 94.15 (92.75–95.21) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/256 | 94.44 (93.33–98.75) | 96.21 (95.06–96.88) | +1.9% | overlap | – | – | – |

### aligned: every case

| family | case | main ns | step 3 ns | difference | ranges | main instructions | step 3 | difference |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| bodies-pooled | channel-1024/1024 | 16,434,926.52 (16,316,531.79–16,742,707.90) | 16,258,467.74 (15,942,257.27–16,435,276.52) | -1.1% | overlap | 110,265,123.69 | 108,714,489.05 | -1,550,634.64 |
| bodies-pooled | channel-16384/16384 | 4,183,335.82 (4,136,667.60–4,213,161.19) | 4,100,573.42 (4,033,925.75–4,526,321.63) | -2.0% | overlap | 11,232,997.97 | 10,508,116.18 | -724,881.79 |
| bodies-pooled | channel-4096/4096 | 7,428,043.99 (7,426,454.63–7,654,134.62) | 7,418,997.47 (7,385,509.03–7,545,778.24) | -0.1% | overlap | 44,472,358.40 | 44,215,895.56 | -256,462.84 |
| bodies-pooled | channel-64/64 | 192,852,083.67 (191,613,817.50–194,060,821.00) | 190,312,125.50 (188,733,939.33–191,570,960.83) | -1.3% | apart, better | 1,435,200,815.67 | 1,420,040,873.00 | -15,159,942.67 |
| bodies-pooled | channel-8192/8192 | 5,131,336.64 (5,075,005.30–5,163,771.89) | 4,975,278.39 (4,942,239.51–5,192,893.74) | -3.0% | overlap | 23,636,548.49 | 22,530,709.65 | -1,105,838.84 |
| fanout | adopted/1024/1 | 32.47 (32.15–32.65) | 32.48 (32.44–33.26) | +0.0% | overlap | 416.00 | 414.00 | -2.00 |
| fanout | adopted/1024/16 | 38.05 (37.87–38.63) | 39.79 (39.40–40.30) | +4.6% | apart, worse | 359.75 | 359.63 | -0.12 |
| fanout | adopted/1024/256 | 54.07 (53.81–54.52) | 55.40 (54.55–55.92) | +2.5% | apart, worse | 356.11 | 356.11 | +0.00 |
| fanout | adopted/1048576/1 | 37.54 (37.14–37.93) | 34.97 (34.82–35.74) | -6.8% | apart, better | 356.09 | 350.09 | -6.00 |
| fanout | adopted/1048576/16 | 33.79 (33.13–34.41) | 31.61 (31.22–32.34) | -6.5% | apart, better | 299.84 | 295.72 | -4.12 |
| fanout | adopted/1048576/256 | 32.91 (32.65–33.31) | 31.80 (31.54–32.41) | -3.4% | apart, better | 293.26 | 289.25 | -4.01 |
| fanout | adopted/125/1 | 27.57 (27.39–27.73) | 22.09 (21.87–22.68) | -19.9% | apart, better | 312.00 | 310.00 | -2.00 |
| fanout | adopted/125/16 | 23.26 (22.76–24.19) | 22.67 (22.03–23.10) | -2.5% | overlap | 255.75 | 255.63 | -0.12 |
| fanout | adopted/125/256 | 24.43 (23.68–25.30) | 25.70 (25.38–26.91) | +5.2% | apart, worse | 252.23 | 252.23 | +0.00 |
| fanout | adopted/16/1 | 21.92 (21.89–22.13) | 21.67 (21.38–21.84) | -1.1% | apart, better | 301.00 | 299.00 | -2.00 |
| fanout | adopted/16/16 | 17.87 (17.69–18.30) | 18.51 (18.41–18.81) | +3.6% | apart, worse | 244.75 | 244.63 | -0.12 |
| fanout | adopted/16/256 | 19.30 (18.86–19.74) | 21.78 (21.43–21.89) | +12.8% | apart, worse | 241.23 | 241.23 | +0.00 |
| fanout | adopted/16384/1 | 36.42 (35.95–37.02) | 34.55 (34.11–34.69) | -5.1% | apart, better | 348.06 | 342.06 | -6.00 |
| fanout | adopted/16384/16 | 32.67 (32.08–33.03) | 30.60 (30.44–31.43) | -6.3% | apart, better | 291.81 | 287.69 | -4.12 |
| fanout | adopted/16384/256 | 32.28 (31.98–32.73) | 31.46 (30.93–31.55) | -2.5% | apart, better | 288.30 | 284.29 | -4.01 |
| fanout | adopted/2049/1 | 35.98 (35.76–36.04) | 34.56 (34.04–35.17) | -3.9% | apart, better | 348.01 | 342.01 | -6.00 |
| fanout | adopted/2049/16 | 32.51 (32.44–33.99) | 30.61 (30.40–31.31) | -5.8% | apart, better | 291.76 | 287.63 | -4.13 |
| fanout | adopted/2049/256 | 32.58 (32.19–33.77) | 31.49 (30.80–31.97) | -3.3% | apart, better | 288.24 | 284.23 | -4.01 |
| fanout | adopted/2050/1 | 36.07 (35.80–37.09) | 34.11 (33.97–34.36) | -5.4% | apart, better | 348.01 | 342.01 | -6.00 |
| fanout | adopted/2050/16 | 32.62 (32.34–33.38) | 30.70 (30.38–31.03) | -5.9% | apart, better | 291.76 | 287.63 | -4.13 |
| fanout | adopted/2050/256 | 32.37 (31.95–32.82) | 31.42 (30.89–31.54) | -2.9% | apart, better | 288.24 | 284.23 | -4.01 |
| fanout | adopted/65536/1 | 36.82 (36.57–37.26) | 34.74 (34.47–35.35) | -5.6% | apart, better | 352.26 | 346.26 | -6.00 |
| fanout | adopted/65536/16 | 32.67 (32.47–33.61) | 31.11 (30.95–31.36) | -4.8% | apart, better | 296.01 | 291.88 | -4.13 |
| fanout | adopted/65536/256 | 32.89 (32.50–33.14) | 31.48 (31.34–32.32) | -4.3% | apart, better | 292.49 | 288.48 | -4.01 |
| fanout | assembled/1024/1 | 32.51 (32.22–32.61) | 32.39 (32.28–32.72) | -0.4% | overlap | 416.00 | 414.00 | -2.00 |
| fanout | assembled/1024/16 | 38.90 (37.37–40.08) | 39.63 (38.76–40.19) | +1.9% | overlap | 359.75 | 359.63 | -0.12 |
| fanout | assembled/1024/256 | 53.04 (52.99–53.62) | 54.89 (54.67–55.79) | +3.5% | apart, worse | 356.11 | 356.11 | +0.00 |
| fanout | assembled/1048576/1 | 37.26 (36.98–37.48) | 35.16 (34.79–35.95) | -5.6% | apart, better | 356.09 | 350.09 | -6.00 |
| fanout | assembled/1048576/16 | 33.53 (33.20–33.91) | 31.39 (31.28–31.53) | -6.4% | apart, better | 299.84 | 295.72 | -4.12 |
| fanout | assembled/1048576/256 | 32.75 (32.59–33.25) | 31.91 (31.23–32.49) | -2.6% | apart, better | 293.26 | 289.25 | -4.01 |
| fanout | assembled/125/1 | 22.58 (22.37–23.75) | 22.19 (22.13–22.69) | -1.7% | overlap | 312.00 | 310.00 | -2.00 |
| fanout | assembled/125/16 | 22.33 (22.05–22.82) | 22.81 (22.38–23.22) | +2.1% | overlap | 255.75 | 255.63 | -0.12 |
| fanout | assembled/125/256 | 23.62 (23.46–23.94) | 25.77 (25.34–26.32) | +9.1% | apart, worse | 252.23 | 252.23 | +0.00 |
| fanout | assembled/16/1 | 22.11 (22.06–22.59) | 21.53 (21.47–21.75) | -2.6% | apart, better | 301.00 | 299.00 | -2.00 |
| fanout | assembled/16/16 | 18.18 (17.83–18.92) | 18.51 (18.37–18.65) | +1.8% | overlap | 244.75 | 244.63 | -0.12 |
| fanout | assembled/16/256 | 19.38 (19.33–19.93) | 21.64 (21.40–21.90) | +11.7% | apart, worse | 241.23 | 241.23 | +0.00 |
| fanout | assembled/16384/1 | 36.15 (35.83–37.06) | 34.28 (34.03–34.97) | -5.2% | apart, better | 348.06 | 342.06 | -6.00 |
| fanout | assembled/16384/16 | 32.49 (32.00–32.82) | 30.63 (30.47–30.89) | -5.7% | apart, better | 291.81 | 287.69 | -4.12 |
| fanout | assembled/16384/256 | 32.45 (32.06–33.80) | 31.35 (30.96–31.78) | -3.4% | apart, better | 288.30 | 284.29 | -4.01 |
| fanout | assembled/2049/1 | 35.97 (35.72–36.99) | 34.35 (34.14–34.55) | -4.5% | apart, better | 348.01 | 342.01 | -6.00 |
| fanout | assembled/2049/16 | 32.61 (32.41–34.09) | 30.80 (30.40–31.17) | -5.6% | apart, better | 291.76 | 287.63 | -4.13 |
| fanout | assembled/2049/256 | 32.47 (31.84–33.52) | 31.29 (30.82–31.85) | -3.6% | overlap | 288.24 | 284.23 | -4.01 |
| fanout | assembled/2050/1 | 36.45 (36.20–37.03) | 34.30 (34.15–34.45) | -5.9% | apart, better | 348.01 | 342.01 | -6.00 |
| fanout | assembled/2050/16 | 32.40 (32.33–32.79) | 30.83 (30.41–31.58) | -4.8% | apart, better | 291.76 | 287.63 | -4.13 |
| fanout | assembled/2050/256 | 32.28 (31.98–32.48) | 31.18 (30.86–32.03) | -3.4% | overlap | 288.24 | 284.23 | -4.01 |
| fanout | assembled/65536/1 | 36.80 (36.45–37.55) | 35.08 (34.54–35.62) | -4.7% | apart, better | 352.26 | 346.26 | -6.00 |
| fanout | assembled/65536/16 | 32.82 (32.44–32.98) | 31.51 (30.94–31.72) | -4.0% | apart, better | 296.01 | 291.88 | -4.13 |
| fanout | assembled/65536/256 | 33.13 (32.61–35.03) | 31.72 (31.11–32.12) | -4.3% | apart, better | 292.49 | 288.48 | -4.01 |
| fanout | built/1024/1 | 32.43 (31.97–33.59) | 32.71 (32.29–32.87) | +0.9% | overlap | 416.00 | 414.00 | -2.00 |
| fanout | built/1024/16 | 38.28 (38.13–38.77) | 39.84 (39.10–40.22) | +4.1% | apart, worse | 359.75 | 359.63 | -0.12 |
| fanout | built/1024/256 | 53.88 (53.40–54.29) | 55.21 (54.53–55.66) | +2.5% | apart, worse | 356.11 | 356.11 | +0.00 |
| fanout | built/1048576/1 | 37.69 (37.53–37.98) | 35.07 (34.81–35.42) | -7.0% | apart, better | 362.09 | 350.09 | -12.00 |
| fanout | built/1048576/16 | 33.84 (33.70–34.20) | 31.59 (31.41–31.78) | -6.6% | apart, better | 305.84 | 295.72 | -10.12 |
| fanout | built/1048576/256 | 33.53 (33.34–34.00) | 31.76 (31.34–31.93) | -5.3% | apart, better | 299.26 | 289.25 | -10.01 |
| fanout | built/125/1 | 22.58 (22.39–22.84) | 21.95 (21.83–22.13) | -2.8% | apart, better | 312.00 | 310.00 | -2.00 |
| fanout | built/125/16 | 23.89 (23.76–24.55) | 23.44 (22.69–23.82) | -1.9% | overlap | 255.75 | 255.63 | -0.12 |
| fanout | built/125/256 | 24.04 (23.92–24.51) | 25.52 (25.23–25.76) | +6.2% | apart, worse | 252.23 | 252.23 | +0.00 |
| fanout | built/16/1 | 21.92 (21.88–22.43) | 21.45 (21.36–21.76) | -2.1% | apart, better | 301.00 | 299.00 | -2.00 |
| fanout | built/16/16 | 18.31 (17.80–18.46) | 17.93 (17.76–18.33) | -2.1% | overlap | 244.75 | 244.63 | -0.12 |
| fanout | built/16/256 | 19.54 (19.37–19.93) | 21.57 (21.37–21.91) | +10.4% | apart, worse | 241.23 | 241.23 | +0.00 |
| fanout | built/16384/1 | 36.31 (36.15–36.67) | 34.18 (34.03–34.63) | -5.9% | apart, better | 354.06 | 342.06 | -12.00 |
| fanout | built/16384/16 | 32.55 (32.50–33.57) | 30.89 (30.51–31.24) | -5.1% | apart, better | 297.81 | 287.69 | -10.12 |
| fanout | built/16384/256 | 32.39 (32.26–32.53) | 31.14 (30.58–31.65) | -3.9% | apart, better | 294.30 | 284.29 | -10.01 |
| fanout | built/2049/1 | 36.54 (36.32–37.86) | 34.09 (33.96–34.31) | -6.7% | apart, better | 354.01 | 342.01 | -12.00 |
| fanout | built/2049/16 | 33.31 (32.99–33.52) | 30.95 (30.39–31.22) | -7.1% | apart, better | 297.76 | 287.63 | -10.13 |
| fanout | built/2049/256 | 32.38 (32.27–32.53) | 31.19 (30.80–31.29) | -3.7% | apart, better | 294.24 | 284.23 | -10.01 |
| fanout | built/2050/1 | 36.36 (36.18–36.77) | 34.39 (34.26–35.04) | -5.4% | apart, better | 354.01 | 342.01 | -12.00 |
| fanout | built/2050/16 | 33.11 (33.02–33.29) | 30.53 (30.33–30.65) | -7.8% | apart, better | 297.76 | 287.63 | -10.13 |
| fanout | built/2050/256 | 32.70 (32.26–33.34) | 31.37 (31.02–34.01) | -4.1% | overlap | 294.24 | 284.23 | -10.01 |
| fanout | built/65536/1 | 37.74 (37.26–38.80) | 34.69 (34.56–35.60) | -8.1% | apart, better | 358.26 | 346.26 | -12.00 |
| fanout | built/65536/16 | 33.04 (32.93–33.65) | 31.29 (31.00–31.32) | -5.3% | apart, better | 302.01 | 291.88 | -10.13 |
| fanout | built/65536/256 | 33.15 (33.06–33.70) | 31.46 (31.02–32.25) | -5.1% | apart, better | 298.49 | 288.48 | -10.01 |
| fanout | copy/1024/1 | 33.09 (32.74–33.53) | 32.84 (32.69–33.18) | -0.8% | overlap | 412.00 | 412.00 | +0.00 |
| fanout | copy/1024/16 | 39.14 (38.72–39.59) | 39.64 (39.46–40.17) | +1.3% | overlap | 352.94 | 354.82 | +1.88 |
| fanout | copy/1024/256 | 53.53 (53.33–54.18) | 55.23 (54.97–55.55) | +3.2% | apart, worse | 349.13 | 351.12 | +1.99 |
| fanout | copy/1048576/1 | 423,529.52 (422,487.37–428,583.24) | 421,258.39 (419,689.09–427,909.60) | -0.5% | overlap | 1,213.09 | 1,129.49 | -83.60 |
| fanout | copy/1048576/16 | 422,866.98 (419,982.78–426,973.66) | 424,008.34 (421,390.07–426,444.43) | +0.3% | overlap | 1,155.49 | 1,073.27 | -82.22 |
| fanout | copy/1048576/256 | 425,530.41 (424,728.56–431,618.51) | 428,694.20 (424,729.58–429,269.86) | +0.7% | overlap | 1,147.98 | 1,066.85 | -81.13 |
| fanout | copy/125/1 | 22.47 (22.41–22.81) | 33.69 (33.55–33.83) | +49.9% | apart, worse | 308.00 | 308.00 | +0.00 |
| fanout | copy/125/16 | 21.22 (20.30–21.98) | 24.17 (23.49–27.39) | +13.9% | apart, worse | 248.94 | 250.81 | +1.87 |
| fanout | copy/125/256 | 23.77 (23.70–24.59) | 26.20 (25.54–26.33) | +10.2% | apart, worse | 245.25 | 247.24 | +1.99 |
| fanout | copy/16/1 | 22.39 (21.88–22.97) | 21.36 (21.10–21.80) | -4.6% | apart, better | 297.00 | 297.00 | +0.00 |
| fanout | copy/16/16 | 17.77 (17.57–18.21) | 17.69 (17.44–18.59) | -0.5% | overlap | 237.94 | 239.81 | +1.87 |
| fanout | copy/16/256 | 19.28 (19.14–19.32) | 21.49 (21.35–21.77) | +11.5% | apart, worse | 234.25 | 236.24 | +1.99 |
| fanout | copy/16384/1 | 309.72 (301.14–317.43) | 290.68 (286.20–295.38) | -6.1% | apart, better | 319.06 | 319.06 | +0.00 |
| fanout | copy/16384/16 | 362.35 (359.96–368.09) | 350.33 (346.89–355.09) | -3.3% | apart, better | 260.00 | 261.88 | +1.88 |
| fanout | copy/16384/256 | 386.59 (378.86–389.36) | 382.86 (380.10–393.82) | -1.0% | overlap | 256.31 | 258.30 | +1.99 |
| fanout | copy/2049/1 | 40.53 (40.34–41.81) | 40.72 (40.20–40.96) | +0.5% | overlap | 508.01 | 508.01 | +0.00 |
| fanout | copy/2049/16 | 58.47 (58.09–59.30) | 58.98 (57.93–61.88) | +0.9% | overlap | 448.95 | 450.82 | +1.87 |
| fanout | copy/2049/256 | 81.75 (81.32–82.58) | 84.49 (83.71–85.69) | +3.4% | apart, worse | 445.13 | 447.12 | +1.99 |
| fanout | copy/2050/1 | 40.92 (40.68–41.16) | 40.47 (40.22–40.77) | -1.1% | overlap | 508.01 | 508.01 | +0.00 |
| fanout | copy/2050/16 | 58.25 (57.24–58.57) | 59.23 (53.82–59.67) | +1.7% | overlap | 448.95 | 450.82 | +1.87 |
| fanout | copy/2050/256 | 82.24 (81.83–83.15) | 84.24 (83.55–84.73) | +2.4% | apart, worse | 445.13 | 447.12 | +1.99 |
| fanout | copy/65536/1 | 1,550.43 (1,531.07–1,579.01) | 1,498.21 (1,490.94–1,549.67) | -3.4% | overlap | 972.26 | 888.26 | -84.00 |
| fanout | copy/65536/16 | 1,756.57 (1,711.99–1,810.15) | 1,731.80 (1,709.42–1,738.28) | -1.4% | overlap | 1,078.19 | 996.07 | -82.12 |
| fanout | copy/65536/256 | 2,874.18 (2,857.37–2,890.35) | 2,872.83 (2,854.73–2,943.93) | -0.0% | overlap | 1,234.01 | 1,151.89 | -82.12 |
| fanout | direct/1024/1 | 32.23 (31.98–32.37) | 32.97 (32.64–33.57) | +2.3% | apart, worse | 424.00 | 422.00 | -2.00 |
| fanout | direct/1024/16 | 38.39 (38.17–38.62) | 39.63 (39.17–40.27) | +3.2% | apart, worse | 361.19 | 361.07 | -0.12 |
| fanout | direct/1024/256 | 53.23 (52.95–53.98) | 54.90 (54.02–55.30) | +3.1% | apart, worse | 357.14 | 357.13 | -0.01 |
| fanout | direct/1048576/1 | 416,452.93 (415,880.58–420,642.61) | 419,453.20 (416,357.47–423,899.62) | +0.7% | overlap | 1,225.06 | 1,140.14 | -84.92 |
| fanout | direct/1048576/16 | 421,729.47 (417,032.38–423,042.68) | 421,756.46 (419,038.83–421,952.89) | +0.0% | overlap | 1,161.77 | 1,078.48 | -83.29 |
| fanout | direct/1048576/256 | 427,941.43 (421,961.65–432,669.18) | 422,749.90 (421,305.33–427,266.27) | -1.2% | overlap | 1,155.07 | 1,072.38 | -82.69 |
| fanout | direct/125/1 | 27.62 (27.33–29.56) | 22.40 (22.22–22.48) | -18.9% | apart, better | 320.00 | 318.00 | -2.00 |
| fanout | direct/125/16 | 23.53 (23.45–25.06) | 23.02 (22.41–23.53) | -2.2% | overlap | 257.19 | 257.06 | -0.13 |
| fanout | direct/125/256 | 24.07 (23.98–24.47) | 25.76 (25.31–26.01) | +7.0% | apart, worse | 253.26 | 253.25 | -0.01 |
| fanout | direct/16/1 | 21.88 (21.83–23.09) | 21.46 (21.43–21.85) | -1.9% | overlap | 309.00 | 307.00 | -2.00 |
| fanout | direct/16/16 | 18.16 (18.03–18.46) | 19.17 (18.39–19.52) | +5.6% | overlap | 246.19 | 246.06 | -0.13 |
| fanout | direct/16/256 | 19.98 (19.58–20.10) | 21.62 (21.35–22.45) | +8.2% | apart, worse | 242.26 | 242.25 | -0.01 |
| fanout | direct/16384/1 | 316.55 (314.96–320.25) | 311.56 (308.71–316.44) | -1.6% | overlap | 331.07 | 329.07 | -2.00 |
| fanout | direct/16384/16 | 371.51 (368.50–374.29) | 373.22 (371.27–379.26) | +0.5% | overlap | 268.25 | 268.13 | -0.12 |
| fanout | direct/16384/256 | 390.54 (384.18–393.80) | 386.93 (379.01–392.48) | -0.9% | overlap | 264.33 | 264.32 | -0.01 |
| fanout | direct/2049/1 | 40.58 (40.48–42.21) | 40.35 (39.93–40.73) | -0.6% | overlap | 520.01 | 518.01 | -2.00 |
| fanout | direct/2049/16 | 57.45 (56.54–57.60) | 58.84 (57.79–64.42) | +2.4% | apart, worse | 457.20 | 457.07 | -0.13 |
| fanout | direct/2049/256 | 81.49 (81.22–82.24) | 85.39 (84.29–86.25) | +4.8% | apart, worse | 453.14 | 453.14 | +0.00 |
| fanout | direct/2050/1 | 40.92 (40.50–41.11) | 40.19 (39.99–40.63) | -1.8% | overlap | 520.01 | 518.01 | -2.00 |
| fanout | direct/2050/16 | 57.76 (56.62–58.31) | 59.01 (58.12–59.27) | +2.2% | overlap | 457.20 | 457.07 | -0.13 |
| fanout | direct/2050/256 | 81.86 (81.48–82.32) | 84.81 (84.24–85.21) | +3.6% | apart, worse | 453.14 | 453.14 | +0.00 |
| fanout | direct/65536/1 | 1,546.78 (1,528.51–1,600.50) | 1,580.06 (1,524.84–2,040.83) | +2.2% | overlap | 1,029.26 | 944.26 | -85.00 |
| fanout | direct/65536/16 | 1,729.98 (1,721.84–1,749.81) | 1,720.06 (1,711.08–1,744.21) | -0.6% | overlap | 1,085.45 | 1,002.32 | -83.13 |
| fanout | direct/65536/256 | 2,890.84 (2,859.15–2,977.99) | 2,890.43 (2,851.93–2,892.19) | -0.0% | overlap | 1,241.59 | 1,159.33 | -82.26 |
| fanout | shared/1024/1 | 32.16 (32.04–32.72) | 32.48 (32.29–32.63) | +1.0% | overlap | 423.00 | 421.00 | -2.00 |
| fanout | shared/1024/16 | 38.57 (38.47–38.71) | 39.75 (39.06–40.23) | +3.1% | apart, worse | 360.19 | 360.07 | -0.12 |
| fanout | shared/1024/256 | 53.67 (53.03–54.90) | 55.15 (54.81–56.67) | +2.8% | overlap | 356.14 | 356.13 | -0.01 |
| fanout | shared/1048576/1 | 37.26 (36.92–37.48) | 35.21 (34.83–35.35) | -5.5% | apart, better | 363.09 | 357.09 | -6.00 |
| fanout | shared/1048576/16 | 33.40 (33.14–34.03) | 31.41 (31.26–32.06) | -6.0% | apart, better | 300.28 | 296.16 | -4.12 |
| fanout | shared/1048576/256 | 32.92 (32.79–33.68) | 31.85 (31.15–32.10) | -3.3% | apart, better | 293.29 | 289.28 | -4.01 |
| fanout | shared/125/1 | 27.56 (27.43–28.27) | 21.99 (21.86–22.14) | -20.2% | apart, better | 319.00 | 317.00 | -2.00 |
| fanout | shared/125/16 | 23.46 (22.91–24.25) | 22.49 (22.40–23.65) | -4.1% | overlap | 256.19 | 256.06 | -0.13 |
| fanout | shared/125/256 | 23.75 (23.71–24.06) | 25.48 (25.32–26.22) | +7.3% | apart, worse | 252.26 | 252.25 | -0.01 |
| fanout | shared/16/1 | 22.03 (21.86–22.10) | 21.90 (21.32–22.48) | -0.6% | overlap | 308.00 | 306.00 | -2.00 |
| fanout | shared/16/16 | 17.81 (17.75–17.99) | 18.42 (18.35–18.64) | +3.4% | apart, worse | 245.19 | 245.06 | -0.13 |
| fanout | shared/16/256 | 19.28 (19.19–19.92) | 21.63 (21.33–21.84) | +12.2% | apart, worse | 241.26 | 241.25 | -0.01 |
| fanout | shared/16384/1 | 36.12 (35.97–36.40) | 34.53 (34.20–34.95) | -4.4% | apart, better | 355.06 | 349.06 | -6.00 |
| fanout | shared/16384/16 | 32.02 (31.89–32.31) | 30.64 (30.48–30.91) | -4.3% | apart, better | 292.25 | 288.13 | -4.12 |
| fanout | shared/16384/256 | 32.16 (31.91–32.36) | 31.32 (30.85–31.88) | -2.6% | apart, better | 288.33 | 284.32 | -4.01 |
| fanout | shared/2049/1 | 36.24 (35.99–37.39) | 34.24 (34.09–34.89) | -5.5% | apart, better | 355.01 | 349.01 | -6.00 |
| fanout | shared/2049/16 | 32.37 (32.34–32.92) | 30.51 (30.39–30.66) | -5.7% | apart, better | 292.20 | 288.07 | -4.13 |
| fanout | shared/2049/256 | 32.06 (31.87–33.63) | 31.57 (30.90–31.93) | -1.5% | overlap | 288.27 | 284.26 | -4.01 |
| fanout | shared/2050/1 | 35.96 (35.70–36.27) | 34.62 (34.09–34.73) | -3.7% | apart, better | 355.01 | 349.01 | -6.00 |
| fanout | shared/2050/16 | 32.51 (32.39–33.27) | 30.50 (30.39–30.62) | -6.2% | apart, better | 292.20 | 288.07 | -4.13 |
| fanout | shared/2050/256 | 32.16 (31.95–32.79) | 31.15 (30.61–31.46) | -3.1% | apart, better | 288.27 | 284.26 | -4.01 |
| fanout | shared/65536/1 | 36.77 (36.53–37.54) | 34.63 (34.46–34.69) | -5.8% | apart, better | 359.26 | 353.26 | -6.00 |
| fanout | shared/65536/16 | 33.24 (32.57–33.66) | 31.17 (30.92–31.97) | -6.2% | apart, better | 296.44 | 292.32 | -4.12 |
| fanout | shared/65536/256 | 32.83 (32.53–33.12) | 31.88 (31.73–31.96) | -2.9% | apart, better | 292.52 | 288.51 | -4.01 |
| fanout-http1 | adopted/1048576/1 | 90.94 (90.50–96.31) | 91.17 (90.38–91.55) | +0.3% | overlap | – | – | – |
| fanout-http1 | adopted/1048576/16 | 87.48 (87.14–90.57) | 87.86 (87.05–89.11) | +0.4% | overlap | – | – | – |
| fanout-http1 | adopted/1048576/256 | 88.54 (88.21–90.72) | 91.24 (90.19–91.49) | +3.0% | overlap | – | – | – |
| fanout-http1 | adopted/16384/1 | 90.30 (89.59–91.65) | 89.64 (89.39–95.05) | -0.7% | overlap | – | – | – |
| fanout-http1 | adopted/16384/16 | 86.85 (85.82–92.54) | 87.08 (86.83–88.37) | +0.3% | overlap | – | – | – |
| fanout-http1 | adopted/16384/256 | 88.02 (87.83–89.66) | 90.39 (89.64–92.16) | +2.7% | overlap | – | – | – |
| fanout-http1 | adopted/2049/1 | 90.66 (89.52–92.13) | 89.92 (89.20–91.92) | -0.8% | overlap | – | – | – |
| fanout-http1 | adopted/2049/16 | 86.89 (85.56–87.72) | 86.61 (86.27–86.91) | -0.3% | overlap | – | – | – |
| fanout-http1 | adopted/2049/256 | 88.45 (87.09–91.76) | 90.40 (88.85–90.96) | +2.2% | overlap | – | – | – |
| fanout-http1 | adopted/2050/1 | 89.83 (89.72–90.64) | 91.76 (89.08–96.69) | +2.1% | overlap | – | – | – |
| fanout-http1 | adopted/2050/16 | 86.51 (85.82–86.87) | 88.32 (85.91–90.10) | +2.1% | overlap | – | – | – |
| fanout-http1 | adopted/2050/256 | 88.99 (88.19–105.69) | 90.68 (89.55–91.58) | +1.9% | overlap | – | – | – |
| fanout-http1 | adopted/65536/1 | 91.32 (89.86–103.25) | 90.43 (89.75–93.26) | -1.0% | overlap | – | – | – |
| fanout-http1 | adopted/65536/16 | 87.24 (85.99–92.89) | 87.69 (86.47–87.75) | +0.5% | overlap | – | – | – |
| fanout-http1 | adopted/65536/256 | 88.37 (87.90–88.97) | 90.70 (90.01–92.25) | +2.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/1048576/1 | 90.93 (90.51–93.04) | 91.16 (90.25–94.40) | +0.3% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/16 | 87.25 (86.86–87.42) | 88.70 (87.21–90.31) | +1.7% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/256 | 88.59 (87.68–90.90) | 91.31 (90.28–94.64) | +3.1% | overlap | – | – | – |
| fanout-http1 | assembled/16384/1 | 90.76 (90.14–102.74) | 90.19 (89.65–92.85) | -0.6% | overlap | – | – | – |
| fanout-http1 | assembled/16384/16 | 85.51 (85.30–95.39) | 87.73 (86.10–88.92) | +2.6% | overlap | – | – | – |
| fanout-http1 | assembled/16384/256 | 87.70 (87.48–88.51) | 90.05 (89.81–91.29) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/1 | 90.20 (89.47–94.04) | 92.01 (89.63–97.49) | +2.0% | overlap | – | – | – |
| fanout-http1 | assembled/2049/16 | 86.75 (85.50–88.34) | 86.44 (85.90–88.60) | -0.4% | overlap | – | – | – |
| fanout-http1 | assembled/2049/256 | 88.71 (87.13–89.67) | 91.85 (89.27–95.76) | +3.5% | overlap | – | – | – |
| fanout-http1 | assembled/2050/1 | 90.06 (89.51–92.51) | 89.81 (89.45–91.16) | -0.3% | overlap | – | – | – |
| fanout-http1 | assembled/2050/16 | 86.34 (86.16–86.82) | 87.23 (85.93–87.72) | +1.0% | overlap | – | – | – |
| fanout-http1 | assembled/2050/256 | 88.17 (87.70–89.70) | 91.35 (89.30–92.72) | +3.6% | overlap | – | – | – |
| fanout-http1 | assembled/65536/1 | 90.96 (89.89–101.33) | 90.56 (89.83–93.64) | -0.4% | overlap | – | – | – |
| fanout-http1 | assembled/65536/16 | 86.85 (86.38–94.59) | 87.50 (87.08–88.25) | +0.7% | overlap | – | – | – |
| fanout-http1 | assembled/65536/256 | 89.18 (87.81–97.59) | 90.25 (90.13–91.59) | +1.2% | overlap | – | – | – |
| fanout-http1 | built/1048576/1 | 93.49 (92.58–95.74) | 91.55 (90.94–92.02) | -2.1% | apart, better | – | – | – |
| fanout-http1 | built/1048576/16 | 90.68 (89.68–93.83) | 87.31 (86.68–87.51) | -3.7% | apart, better | – | – | – |
| fanout-http1 | built/1048576/256 | 90.29 (89.89–93.64) | 90.63 (89.75–91.00) | +0.4% | overlap | – | – | – |
| fanout-http1 | built/16384/1 | 91.64 (90.71–93.36) | 90.11 (89.33–91.11) | -1.7% | overlap | – | – | – |
| fanout-http1 | built/16384/16 | 88.37 (86.90–89.23) | 87.18 (86.46–88.72) | -1.3% | overlap | – | – | – |
| fanout-http1 | built/16384/256 | 89.17 (88.82–89.80) | 90.38 (88.88–91.77) | +1.4% | overlap | – | – | – |
| fanout-http1 | built/2049/1 | 93.09 (90.79–93.84) | 89.67 (89.23–91.59) | -3.7% | overlap | – | – | – |
| fanout-http1 | built/2049/16 | 87.56 (87.10–90.82) | 86.57 (86.32–87.19) | -1.1% | overlap | – | – | – |
| fanout-http1 | built/2049/256 | 89.36 (89.14–90.29) | 90.81 (89.68–92.31) | +1.6% | overlap | – | – | – |
| fanout-http1 | built/2050/1 | 91.79 (90.72–91.99) | 89.70 (89.23–92.95) | -2.3% | overlap | – | – | – |
| fanout-http1 | built/2050/16 | 87.42 (86.86–89.62) | 87.15 (86.01–87.65) | -0.3% | overlap | – | – | – |
| fanout-http1 | built/2050/256 | 89.88 (88.46–91.14) | 90.23 (89.44–90.50) | +0.4% | overlap | – | – | – |
| fanout-http1 | built/65536/1 | 92.78 (91.57–94.11) | 90.19 (89.75–91.30) | -2.8% | apart, better | – | – | – |
| fanout-http1 | built/65536/16 | 88.86 (87.90–92.39) | 87.93 (86.80–88.52) | -1.0% | overlap | – | – | – |
| fanout-http1 | built/65536/256 | 90.26 (89.70–91.22) | 89.87 (89.55–91.36) | -0.4% | overlap | – | – | – |
| fanout-http1 | copy/1048576/1 | 423,330.96 (421,702.09–425,980.40) | 422,948.24 (421,424.38–424,046.28) | -0.1% | overlap | – | – | – |
| fanout-http1 | copy/1048576/16 | 425,907.88 (421,054.64–427,618.85) | 426,293.35 (422,414.19–434,918.53) | +0.1% | overlap | – | – | – |
| fanout-http1 | copy/1048576/256 | 428,700.89 (425,644.55–436,172.98) | 428,591.65 (424,891.06–429,437.29) | -0.0% | overlap | – | – | – |
| fanout-http1 | copy/16384/1 | 322.95 (311.11–329.42) | 305.41 (303.57–308.28) | -5.4% | apart, better | – | – | – |
| fanout-http1 | copy/16384/16 | 414.71 (401.67–428.13) | 398.50 (390.51–406.08) | -3.9% | overlap | – | – | – |
| fanout-http1 | copy/16384/256 | 491.55 (484.39–502.66) | 490.82 (488.13–499.35) | -0.1% | overlap | – | – | – |
| fanout-http1 | copy/2049/1 | 99.71 (99.29–122.76) | 99.97 (98.60–102.51) | +0.3% | overlap | – | – | – |
| fanout-http1 | copy/2049/16 | 111.02 (110.00–115.79) | 113.70 (112.58–115.13) | +2.4% | overlap | – | – | – |
| fanout-http1 | copy/2049/256 | 142.50 (140.78–150.45) | 144.99 (144.92–147.07) | +1.7% | overlap | – | – | – |
| fanout-http1 | copy/2050/1 | 98.71 (98.37–101.55) | 98.62 (97.82–100.62) | -0.1% | overlap | – | – | – |
| fanout-http1 | copy/2050/16 | 111.30 (110.87–112.52) | 113.15 (112.36–115.91) | +1.7% | overlap | – | – | – |
| fanout-http1 | copy/2050/256 | 141.25 (141.02–141.50) | 145.79 (144.76–146.84) | +3.2% | apart, worse | – | – | – |
| fanout-http1 | copy/65536/1 | 1,529.05 (1,494.72–1,696.15) | 1,531.18 (1,523.98–1,587.99) | +0.1% | overlap | – | – | – |
| fanout-http1 | copy/65536/16 | 1,777.60 (1,766.77–1,800.55) | 1,763.19 (1,721.96–1,764.94) | -0.8% | apart, better | – | – | – |
| fanout-http1 | copy/65536/256 | 2,978.38 (2,968.39–3,049.01) | 2,958.25 (2,934.93–3,041.52) | -0.7% | overlap | – | – | – |
| fanout-http1 | direct/1048576/1 | 417,811.10 (416,081.21–423,901.65) | 418,060.34 (417,435.42–420,703.99) | +0.1% | overlap | – | – | – |
| fanout-http1 | direct/1048576/16 | 420,095.11 (418,040.61–425,923.31) | 419,345.08 (418,440.10–420,962.62) | -0.2% | overlap | – | – | – |
| fanout-http1 | direct/1048576/256 | 425,329.28 (423,204.40–426,536.11) | 424,809.30 (422,642.72–428,649.22) | -0.1% | overlap | – | – | – |
| fanout-http1 | direct/16384/1 | 419.60 (415.44–425.16) | 417.57 (407.84–431.05) | -0.5% | overlap | – | – | – |
| fanout-http1 | direct/16384/16 | 469.53 (458.91–479.44) | 474.73 (465.92–482.16) | +1.1% | overlap | – | – | – |
| fanout-http1 | direct/16384/256 | 493.90 (484.20–499.96) | 493.67 (491.49–499.50) | -0.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/1 | 99.29 (98.00–109.37) | 99.02 (98.11–99.35) | -0.3% | overlap | – | – | – |
| fanout-http1 | direct/2049/16 | 114.20 (111.83–114.53) | 115.34 (112.84–115.72) | +1.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/256 | 141.48 (140.62–142.06) | 145.37 (144.05–147.47) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | direct/2050/1 | 99.48 (97.93–101.66) | 99.09 (98.07–103.94) | -0.4% | overlap | – | – | – |
| fanout-http1 | direct/2050/16 | 114.06 (112.20–120.86) | 113.31 (112.32–113.95) | -0.7% | overlap | – | – | – |
| fanout-http1 | direct/2050/256 | 141.21 (140.39–144.81) | 145.52 (143.80–149.28) | +3.1% | overlap | – | – | – |
| fanout-http1 | direct/65536/1 | 1,676.75 (1,647.46–1,798.74) | 1,648.77 (1,621.01–1,709.02) | -1.7% | overlap | – | – | – |
| fanout-http1 | direct/65536/16 | 1,827.17 (1,818.52–1,837.65) | 1,840.99 (1,820.44–1,860.40) | +0.8% | overlap | – | – | – |
| fanout-http1 | direct/65536/256 | 2,998.87 (2,979.25–3,022.21) | 2,994.85 (2,971.79–3,030.06) | -0.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/1 | 91.01 (90.60–91.95) | 91.12 (90.30–91.68) | +0.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/16 | 88.25 (88.08–90.54) | 87.85 (86.64–88.14) | -0.5% | overlap | – | – | – |
| fanout-http1 | shared/1048576/256 | 89.77 (87.67–96.86) | 91.19 (90.34–92.29) | +1.6% | overlap | – | – | – |
| fanout-http1 | shared/16384/1 | 90.55 (89.30–107.57) | 90.37 (89.34–92.10) | -0.2% | overlap | – | – | – |
| fanout-http1 | shared/16384/16 | 86.20 (85.80–96.59) | 88.33 (86.55–90.78) | +2.5% | overlap | – | – | – |
| fanout-http1 | shared/16384/256 | 87.93 (87.30–89.05) | 90.42 (89.57–92.52) | +2.8% | apart, worse | – | – | – |
| fanout-http1 | shared/2049/1 | 91.37 (90.48–91.82) | 89.99 (89.25–94.77) | -1.5% | overlap | – | – | – |
| fanout-http1 | shared/2049/16 | 86.77 (86.41–92.10) | 86.93 (85.99–88.09) | +0.2% | overlap | – | – | – |
| fanout-http1 | shared/2049/256 | 87.66 (87.29–88.05) | 89.66 (89.51–90.32) | +2.3% | apart, worse | – | – | – |
| fanout-http1 | shared/2050/1 | 90.60 (89.74–91.89) | 89.89 (89.26–95.22) | -0.8% | overlap | – | – | – |
| fanout-http1 | shared/2050/16 | 86.41 (85.69–96.50) | 86.14 (85.78–86.51) | -0.3% | overlap | – | – | – |
| fanout-http1 | shared/2050/256 | 88.00 (87.15–94.66) | 89.83 (89.01–91.29) | +2.1% | overlap | – | – | – |
| fanout-http1 | shared/65536/1 | 91.00 (90.64–93.04) | 93.40 (90.02–94.33) | +2.6% | overlap | – | – | – |
| fanout-http1 | shared/65536/16 | 86.53 (86.27–92.16) | 88.06 (87.14–88.32) | +1.8% | overlap | – | – | – |
| fanout-http1 | shared/65536/256 | 88.47 (87.47–88.82) | 91.03 (89.61–96.19) | +2.9% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/1 | 99.64 (98.88–101.96) | 97.98 (95.64–102.17) | -1.7% | overlap | – | – | – |
| fanout-http1-chunked | adopted/1048576/16 | 96.15 (94.54–98.70) | 93.36 (92.77–94.09) | -2.9% | apart, better | – | – | – |
| fanout-http1-chunked | adopted/1048576/256 | 95.41 (95.01–97.95) | 95.42 (95.28–96.41) | +0.0% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/1 | 98.55 (97.25–99.16) | 93.71 (93.18–95.33) | -4.9% | apart, better | – | – | – |
| fanout-http1-chunked | adopted/16384/16 | 93.27 (92.76–94.57) | 91.32 (90.58–93.97) | -2.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/256 | 94.43 (93.50–96.24) | 95.16 (94.18–96.16) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/1 | 99.35 (96.61–99.58) | 94.49 (93.17–97.59) | -4.9% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/16 | 93.55 (92.85–94.90) | 90.48 (89.87–91.55) | -3.3% | apart, better | – | – | – |
| fanout-http1-chunked | adopted/2049/256 | 95.10 (94.03–96.46) | 96.48 (95.13–100.11) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/1 | 97.42 (96.40–97.68) | 94.30 (93.03–97.07) | -3.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/16 | 94.13 (92.28–97.67) | 91.28 (90.47–93.77) | -3.0% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/256 | 94.65 (93.74–96.67) | 94.00 (93.19–97.88) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/1 | 98.71 (98.28–101.45) | 95.17 (94.15–96.73) | -3.6% | apart, better | – | – | – |
| fanout-http1-chunked | adopted/65536/16 | 94.29 (94.11–95.37) | 92.21 (91.73–94.72) | -2.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/256 | 94.89 (94.38–96.56) | 95.54 (94.91–96.62) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/1 | 99.33 (98.82–99.85) | 96.88 (95.81–100.17) | -2.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/16 | 95.64 (94.54–96.00) | 93.32 (92.13–96.21) | -2.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/256 | 95.50 (95.36–98.49) | 95.54 (95.05–98.16) | +0.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/1 | 97.70 (96.99–99.66) | 94.92 (93.65–97.98) | -2.8% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/16 | 93.22 (92.93–94.65) | 92.58 (90.66–94.45) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/256 | 94.87 (93.98–103.78) | 95.03 (94.57–99.35) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/1 | 97.18 (96.66–102.15) | 93.98 (93.51–97.35) | -3.3% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/16 | 93.07 (92.32–93.31) | 90.47 (90.12–91.33) | -2.8% | apart, better | – | – | – |
| fanout-http1-chunked | assembled/2049/256 | 93.42 (92.78–101.06) | 95.26 (95.20–96.62) | +2.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/1 | 97.25 (96.44–97.88) | 93.37 (92.92–102.59) | -4.0% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/16 | 93.48 (92.24–95.19) | 90.26 (89.61–91.27) | -3.4% | apart, better | – | – | – |
| fanout-http1-chunked | assembled/2050/256 | 94.02 (93.05–94.79) | 94.90 (94.35–96.59) | +0.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/1 | 98.78 (97.81–99.62) | 96.75 (96.42–103.99) | -2.1% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/16 | 95.07 (93.78–95.43) | 93.33 (91.44–94.70) | -1.8% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/256 | 94.49 (94.10–97.29) | 95.76 (94.19–103.49) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/1 | 101.64 (100.10–103.44) | 96.36 (95.44–99.28) | -5.2% | apart, better | – | – | – |
| fanout-http1-chunked | built/1048576/16 | 97.20 (96.28–98.56) | 93.11 (92.12–93.23) | -4.2% | apart, better | – | – | – |
| fanout-http1-chunked | built/1048576/256 | 96.89 (96.55–97.31) | 96.56 (94.99–103.84) | -0.3% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/1 | 99.31 (98.80–100.28) | 93.93 (93.14–94.47) | -5.4% | apart, better | – | – | – |
| fanout-http1-chunked | built/16384/16 | 94.81 (93.60–95.25) | 90.78 (90.61–93.79) | -4.3% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/256 | 95.05 (94.51–96.03) | 93.95 (93.68–94.80) | -1.2% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/1 | 98.27 (97.29–109.47) | 93.57 (93.21–99.34) | -4.8% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/16 | 93.84 (93.23–95.67) | 90.61 (90.08–93.95) | -3.4% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/256 | 94.53 (94.00–111.21) | 94.77 (93.73–95.71) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/1 | 98.22 (97.86–99.08) | 94.41 (93.05–99.60) | -3.9% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/16 | 93.65 (93.20–94.63) | 90.63 (90.03–91.01) | -3.2% | apart, better | – | – | – |
| fanout-http1-chunked | built/2050/256 | 94.65 (93.68–97.49) | 94.64 (94.07–95.34) | -0.0% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/1 | 100.20 (98.78–100.59) | 96.51 (94.41–98.05) | -3.7% | apart, better | – | – | – |
| fanout-http1-chunked | built/65536/16 | 95.60 (94.79–96.04) | 92.95 (92.10–93.35) | -2.8% | apart, better | – | – | – |
| fanout-http1-chunked | built/65536/256 | 96.32 (95.78–97.47) | 95.54 (94.78–97.34) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/1 | 422,000.67 (420,188.70–423,382.37) | 423,218.26 (421,915.82–424,398.55) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/16 | 422,888.57 (420,958.33–425,381.82) | 422,361.90 (421,515.20–430,527.98) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/256 | 428,041.15 (425,788.04–431,437.61) | 427,747.57 (426,437.90–429,102.52) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/1 | 323.54 (322.56–357.46) | 308.49 (303.99–315.59) | -4.7% | apart, better | – | – | – |
| fanout-http1-chunked | copy/16384/16 | 429.71 (424.49–441.93) | 423.91 (418.75–433.61) | -1.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/256 | 491.70 (486.82–493.49) | 495.51 (490.46–505.27) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/1 | 102.57 (101.97–103.98) | 99.57 (99.20–100.47) | -2.9% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2049/16 | 116.32 (115.41–119.17) | 112.55 (111.86–112.73) | -3.2% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2049/256 | 143.79 (140.88–145.13) | 144.82 (143.27–146.36) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/1 | 102.32 (101.58–104.04) | 100.90 (100.14–102.30) | -1.4% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/16 | 115.00 (114.53–115.91) | 113.71 (111.94–114.30) | -1.1% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2050/256 | 141.58 (141.30–144.48) | 144.96 (143.66–150.66) | +2.4% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/1 | 1,511.81 (1,464.13–1,726.32) | 1,550.46 (1,532.23–1,626.99) | +2.6% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/16 | 1,806.49 (1,797.08–1,834.70) | 1,793.39 (1,774.21–1,826.06) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/256 | 2,983.26 (2,956.21–3,015.73) | 2,965.38 (2,935.92–3,092.81) | -0.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/1 | 421,004.38 (416,579.51–430,803.73) | 417,850.32 (415,831.81–424,125.27) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/16 | 422,484.10 (417,472.50–424,442.09) | 420,362.92 (418,092.97–422,351.25) | -0.5% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/256 | 427,354.33 (421,728.80–429,661.61) | 425,689.21 (421,764.75–428,720.94) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/1 | 427.69 (420.78–882.53) | 426.99 (416.44–433.69) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/16 | 463.03 (461.54–469.83) | 470.30 (467.39–504.52) | +1.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/256 | 495.98 (486.01–508.93) | 493.77 (493.24–503.07) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/1 | 102.78 (101.16–103.27) | 101.24 (99.81–105.63) | -1.5% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/16 | 112.31 (110.94–119.09) | 114.88 (114.03–120.66) | +2.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/256 | 142.76 (140.81–144.92) | 143.00 (142.43–144.93) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/1 | 101.77 (101.17–104.80) | 100.94 (100.04–101.95) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/16 | 111.10 (110.16–118.94) | 115.33 (114.20–118.45) | +3.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/256 | 142.04 (141.45–144.74) | 143.94 (142.27–146.59) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/1 | 1,662.83 (1,621.03–1,708.15) | 1,705.73 (1,620.32–2,098.83) | +2.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/16 | 1,821.14 (1,819.61–1,838.70) | 1,818.14 (1,809.01–1,852.84) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/256 | 3,015.48 (3,009.74–3,024.69) | 2,992.10 (2,967.37–3,026.82) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/1 | 99.35 (98.68–103.23) | 96.03 (95.44–96.38) | -3.3% | apart, better | – | – | – |
| fanout-http1-chunked | shared/1048576/16 | 95.06 (94.89–97.70) | 92.28 (92.12–94.58) | -2.9% | apart, better | – | – | – |
| fanout-http1-chunked | shared/1048576/256 | 96.33 (95.04–99.45) | 96.82 (96.24–97.64) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/1 | 98.38 (97.25–103.24) | 94.05 (93.63–97.27) | -4.4% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/16 | 93.59 (92.95–93.85) | 91.21 (90.95–92.37) | -2.5% | apart, better | – | – | – |
| fanout-http1-chunked | shared/16384/256 | 94.97 (93.72–101.44) | 94.79 (93.71–95.84) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/1 | 98.39 (96.76–99.67) | 94.72 (93.80–97.53) | -3.7% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/16 | 92.79 (92.42–95.93) | 91.72 (89.94–91.98) | -1.2% | apart, better | – | – | – |
| fanout-http1-chunked | shared/2049/256 | 94.04 (93.26–95.48) | 94.10 (93.43–97.40) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/1 | 98.08 (97.49–99.79) | 94.29 (92.77–96.23) | -3.9% | apart, better | – | – | – |
| fanout-http1-chunked | shared/2050/16 | 92.69 (92.41–94.63) | 90.39 (89.77–99.42) | -2.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/256 | 93.35 (92.93–94.95) | 93.96 (93.49–94.61) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/1 | 98.27 (97.49–99.24) | 95.39 (94.45–96.40) | -2.9% | apart, better | – | – | – |
| fanout-http1-chunked | shared/65536/16 | 94.28 (93.35–94.87) | 92.56 (91.28–93.16) | -1.8% | apart, better | – | – | – |
| fanout-http1-chunked | shared/65536/256 | 94.86 (93.96–97.60) | 95.23 (94.77–96.76) | +0.4% | overlap | – | – | – |

## The `adopted` bound (default build, back-end counters, each round)

| case | step 2's gap | step 3 − main, cycles a send, rounds 1–5 | all five above the gap | store-buffer-full stalls a send, main | step 3 | instructions a send, main | step 3 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| adopted/16384/16 | 5.27 | -2.82, -5.97, -2.95, -3.11, -3.91 | no | 8.30 (8.15–8.94) | 10.39 (10.32–10.53) | 282.77 (282.77–282.77) | 278.71 (278.71–278.71) |
| adopted/16384/256 | 4.16 | -0.30, -0.14, -0.68, +0.94, -1.15 | no | 9.21 (9.12–9.32) | 14.95 (13.52–15.70) | 279.32 (279.32–279.32) | 275.31 (275.31–275.31) |
| adopted/1048576/16 | 5.31 | -4.05, -4.45, -6.94, -3.66, -5.15 | no | 18.47 (18.38–19.14) | 9.41 (9.31–9.45) | 289.79 (289.79–289.79) | 285.73 (285.73–285.73) |
| adopted/1048576/256 | 4.56 | +4.57, -0.80, -0.16, -5.60, -0.26 | no | 20.77 (20.17–20.88) | 12.38 (0.59–13.43) | 283.28 (283.28–283.28) | 279.28 (279.28–279.28) |

## Fan-out of 1 KiB and less at eight heap placements (three rounds)

### default

| case | step 3 / main at each placement, median | placements apart and slower | apart and faster |
| --- | --- | --- | --- |

### aligned

| case | step 3 / main at each placement, median | placements apart and slower | apart and faster |
| --- | --- | --- | --- |

