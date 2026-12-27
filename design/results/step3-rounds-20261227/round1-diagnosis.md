# Diagnosis of round 1's instruction rises, 2026-12-27

Counted locally (not on hana) at low priority with `perf stat -e instructions:u`. Nothing was timed and no branch was changed. Builds:

- **main:** the gate's baseline, base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1.
- **main+#190:** main with base-scheduler `ffb55d3` (#189 and #190) patched in.
- **step 3:** round 1's commits.
- **r2 without #190:** base-buffer `9bea0cd`, base-scheduler `simplify` `b8f48b5`, base-http `simplify` `813001a7`.
- **r2:** round 2's commits: base-buffer `9bea0cd`, base-scheduler `0d257d3`, base-http `ea47a0ae`.

Scripts and raw output are in `/tmp/opencode/step3/diag/`:

- `hc.py` gives hello's instructions a request as the difference between a 4 s and a 1 s run, so start-up and shutdown cancel. Repeats agree to about ±3.
- `prof.sh` gives per-symbol shares.
- `*-counts*.txt` and `*.jsonl` hold the counts.

## 1. hello: +5 to +13 on the Base backends, +44 to +46 on base-tokio

Instructions a request, concurrency 64, default profile (16 codegen units):

| backend | main | main+#190 | step 3 | r2 without #190 | r2 | r2 − main |
| --- | --- | --- | --- | --- | --- | --- |
| base-native | 5,876 | 5,849 | 5,879 | 5,876 | 5,903 | **+27** |
| base-tokio | 6,483 | 6,451 | 6,526 | 6,523 | 6,494 | **+11** |
| base-iouring | 6,159 | 6,135 | 6,162 | 6,159 | 6,136 | −23 |

At concurrency 1 the pattern is the same: base-native +24, base-tokio +3, base-iouring −101.

The effects don't add up. #190 alone saves 27 to 32 on main. Step 3 and the simplification without #190 add 0 on base-native and 40 on base-tokio. Yet together, base-native comes out +27, not −27.

The only difference between the scheduler in "r2 without #190" and the one in "r2" is #190. #190's diff doesn't touch the per-request path. By symbol, the +27 is a change in inlining, not in work:

- `exchanges` (1,309 a request as its own symbol) is folded into `ResponseWriter` (+761) and `Http1Connection` (+711).
- `Response<BufferedBody>`'s drop glue is no longer inlined (+55 to +77).
- `memmove` rises by about 45.
- `Cancellation` doesn't appear in the difference.

**Cause: how the code is split into codegen units.** I rebuilt all four configurations with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`:

| backend, one codegen unit | main | main+#190 | r2 without #190 | r2 | r2 − main |
| --- | --- | --- | --- | --- | --- |
| base-native | 5,678 | 5,674 | 5,676 | 5,672 | −6 |
| base-tokio | 6,056 | 6,041 | 6,055 | 6,040 | −16 |
| base-iouring | 5,825 | 5,817 | 5,823 | 5,815 | −10 |

With the partitioning held fixed, round 2 does no more work than main on any backend, and #190 is the small saving it should be. base-tokio's step 3 rise (+40) also disappears (r2 without #190: −1). The default build's rises come from which generic instances share a codegen unit, which decides what LLVM inlines.

**Proposed fix:** I didn't find a code change with a counted saving.

- **Tried:** `#[inline(never)]` on `exchanges`. It counted the same as r2 (5,906 and 6,496), since on an `async fn` it reaches only the constructor, not the state machine's poll.
- **Not tried:** steering inlining with attributes. It would be fragile: any later change can move the partition again, and users build with their own profiles.
- **Option for you:** measure the gate's instruction counts, and possibly the timings, with `codegen-units = 1` in the benchmarks' release profile, for main and the candidate alike. That counts the code rather than the partition. It saves 198 to 454 instructions a request in every build. It changes the gate's method, so it would need your decision and a re-run of round 2's counts.

**Expected in round 2:** hello's counts will probably show base-native about +27 and base-tokio about +11 over main, beyond main's spread. By the agreed rule that is a miss, and the releases wait for you, whatever this diagnosis says.

## 2. Proxy, heap upload of 1 MiB at concurrency 32: +6,045 (default), +1,310 (aligned)

Round 1's three repeats were already as spread as the gap: main 229.5k–236.7k, step 3 229.9k–241.1k. The count rises as requests fall, with everything in the proxy's life divided by fewer requests.

Repeated locally, main against r2, default build, 8 repeats each:

| case | main median (range) | r2 median (range) | difference |
| --- | --- | --- | --- |
| heap upload 1 MiB, concurrency 32 | 229,872 (223,134–233,654) | 230,321 (222,863–232,839) | +449 (+0.2%), ranges coincide |
| pooled upload 1 MiB, concurrency 32 | 211,557 (203,422–213,958) | 206,047 (202,475–211,969) | −5,510 |
| heap upload 1 MiB, concurrency 1 | 209,381 (209,342–226,938) | 207,072 (207,016–207,135) | −2,309 |

**Cause: noise.** At concurrency 32, how the 1 MiB uploads are split into reads depends on timing, so the count spreads by about 10k either way. At concurrency 1, where it's steady, r2 counts 2,309 fewer.

**Proposed fix:** none in the code. For the method, count this case with 8 or more repeats, or judge it at concurrency 1.

## 3. The client's four timing misses: instructions on round 2's commits

Three repeats each, in the build kind each case missed in:

| build kind | case (round 1's miss) | main | r2 | difference |
| --- | --- | --- | --- | --- |
| default | TCP, 1 connection, `base-open-spawned` (responses/s −1.8%) | 21,218.3 | 20,651.2 | −567 |
| default | TLS, 1 connection, `base-connection` (CPU +3.0%) | 18,263.8 | 18,117.8 | −146 |
| aligned | TCP, 32 connections, `base-call` (CPU +2.3%) | 18,235.4 | 17,712.3 | −523 |
| aligned | TCP, 32 connections, `base-open` (CPU +5.6%) | 18,179.6 | 17,637.0 | −543 |

All four still count fewer, by more than in step 3 (which counted 100–180 fewer). Each repeat range is within ±2 of its median, except main's aligned `base-open`, which spans 18,029–18,182. So instruction counts don't explain these timing misses. Round 2 will show whether they recur.

## 4. The whole gate set, default profile against one codegen unit

Counted locally with the harness's own `counts.py`, using the gate's cases and concurrencies:

- **hello:** every backend, scoped and spawned, at concurrency 64.
- **The client:** TCP and TLS, 1 and 32 connections, all five paths.
- **The proxy:** the ten cases, heap and pooled.

The builds are main and round 2 (base-buffer `9bea0cd`, base-scheduler `0d257d3`, base-http `ea47a0ae`). Each was built twice, in the default profile and with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`, with the same driver (main's default client) for the roles not measured. hello and the client have 3 repeats a build; the proxy has 5. Cells give the median (minimum–maximum). A case is **marked** when round 2's median lies above main's range, the harness's "beyond main's spread" rule, under either setting. hello is counted over the server's whole life, so its figures sit above section 1's (which subtract a short run); the gaps agree.

Raw data: `/tmp/opencode/step3/diag/gate/{default,cg1}.jsonl`; script: `diag/gate-counts.sh`; table: `diag/gate-table.py`.

| workload | case | default: main | default: r2 | difference | cg1: main | cg1: r2 | difference | above main's spread |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,159.8 (6,159.8–6,159.8) | 6,136.8 (6,136.8–6,136.8) | -23.0 (-0.4%) | 5,826.0 (5,825.9–5,826.3) | 5,815.9 (5,815.8–5,816.5) | -10.1 (-0.2%) | no |
| hello | base-native | 5,877.1 (5,877.0–5,877.1) | 5,904.0 (5,904.0–5,904.0) | +26.9 (+0.5%) | 5,679.2 (5,678.9–5,679.2) | 5,673.3 (5,673.0–5,673.3) | -5.9 (-0.1%) | **default** |
| hello | base-native-background | 7,745.2 (7,734.5–7,757.1) | 7,648.4 (7,632.3–7,652.6) | -96.8 (-1.2%) | 7,634.3 (7,591.4–7,867.6) | 7,488.1 (7,440.6–7,575.2) | -146.2 (-1.9%) | no |
| hello | base-native-spawned | 6,050.0 (6,050.0–6,050.0) | 6,075.0 (6,075.0–6,075.0) | +25.0 (+0.4%) | 5,833.8 (5,833.6–5,841.9) | 5,827.7 (5,827.6–5,831.2) | -6.1 (-0.1%) | **default** |
| hello | base-native-spawned-2 | 6,123.1 (6,122.7–6,143.5) | 6,144.9 (6,141.4–6,148.9) | +21.8 (+0.4%) | 5,936.3 (5,904.2–6,036.0) | 5,899.1 (5,894.9–5,910.1) | -37.2 (-0.6%) | **default** |
| hello | base-tokio | 6,483.4 (6,483.4–6,483.4) | 6,494.3 (6,494.3–6,494.3) | +10.9 (+0.2%) | 6,057.2 (6,056.8–6,058.2) | 6,040.8 (6,040.8–6,041.1) | -16.4 (-0.3%) | **default** |
| hello | hyper-task-tokio | 5,858.6 (5,858.6–5,858.6) | 5,858.6 (5,858.6–5,858.6) | +0.0 (+0.0%) | 5,737.1 (5,737.1–5,737.5) | 5,737.3 (5,737.1–5,737.3) | +0.2 (+0.0%) | no |
| hello | hyper-tokio | 5,854.7 (5,854.7–5,854.7) | 5,854.8 (5,854.7–5,854.8) | +0.1 (+0.0%) | 5,734.5 (5,734.3–5,742.2) | 5,734.3 (5,734.2–5,775.7) | -0.2 (-0.0%) | **default** |
| client | hello/1/base-call-spawned/False/False | 21,261.2 (21,261.2–21,261.3) | 20,703.2 (20,702.9–20,703.2) | -558.0 (-2.6%) | 20,529.4 (20,529.3–20,529.5) | 19,996.4 (19,996.0–19,999.0) | -533.0 (-2.6%) | no |
| client | hello/1/base-call-spawned/True/False | 29,284.8 (29,284.8–29,285.2) | 28,672.1 (28,671.7–28,672.2) | -612.7 (-2.1%) | 28,240.8 (28,240.3–28,242.5) | 27,701.6 (27,701.2–27,702.6) | -539.2 (-1.9%) | no |
| client | hello/1/base-call/False/False | 21,244.3 (21,244.2–21,244.3) | 20,685.2 (20,685.2–20,685.3) | -559.1 (-2.6%) | 20,562.6 (20,562.4–20,562.8) | 20,026.4 (20,024.6–20,026.4) | -536.2 (-2.6%) | no |
| client | hello/1/base-call/True/False | 29,262.9 (29,262.9–29,263.0) | 28,642.7 (28,642.4–28,642.8) | -620.2 (-2.1%) | 28,282.5 (28,282.5–28,283.1) | 27,749.2 (27,749.1–27,749.4) | -533.3 (-1.9%) | no |
| client | hello/1/base-connection/False/False | 10,605.0 (10,605.0–10,605.1) | 10,541.1 (10,541.0–10,541.1) | -63.9 (-0.6%) | 10,479.5 (10,479.3–10,479.6) | 10,442.4 (10,442.2–10,442.7) | -37.1 (-0.4%) | no |
| client | hello/1/base-connection/True/False | 18,263.7 (18,263.7–18,264.2) | 18,117.8 (18,117.7–18,118.1) | -145.9 (-0.8%) | 17,742.1 (17,742.0–17,742.9) | 17,641.0 (17,640.9–17,641.2) | -101.1 (-0.6%) | no |
| client | hello/1/base-open-spawned/False/False | 21,218.3 (21,218.2–21,218.3) | 20,651.3 (20,651.2–20,651.3) | -567.0 (-2.7%) | 20,532.4 (20,531.3–20,532.4) | 19,987.3 (19,987.3–19,987.4) | -545.1 (-2.7%) | no |
| client | hello/1/base-open-spawned/True/False | 29,286.9 (29,286.8–29,286.9) | 28,650.8 (28,650.8–28,650.8) | -636.1 (-2.2%) | 28,280.0 (28,279.6–28,281.3) | 27,726.9 (27,726.3–27,730.1) | -553.1 (-2.0%) | no |
| client | hello/1/base-open/False/False | 21,198.2 (21,198.2–21,198.2) | 20,636.2 (20,636.2–20,636.3) | -562.0 (-2.7%) | 20,565.4 (20,565.4–20,565.5) | 20,014.3 (19,857.3–20,014.4) | -551.1 (-2.7%) | no |
| client | hello/1/base-open/True/False | 29,264.9 (29,264.7–29,265.1) | 28,622.0 (28,621.9–28,624.0) | -642.9 (-2.2%) | 28,333.8 (28,333.4–28,333.9) | 27,771.5 (27,771.5–27,772.6) | -562.3 (-2.0%) | no |
| client | hello/32/base-call-spawned/False/False | 17,937.5 (17,937.4–17,938.7) | 17,417.3 (17,414.8–17,417.9) | -520.2 (-2.9%) | 17,706.4 (17,704.5–17,708.3) | 17,287.9 (17,287.0–17,288.2) | -418.5 (-2.4%) | no |
| client | hello/32/base-call-spawned/True/False | 26,016.0 (26,013.1–26,018.6) | 25,443.5 (25,440.5–25,449.8) | -572.5 (-2.2%) | 25,472.8 (25,447.3–25,474.0) | 25,062.1 (25,058.8–25,068.0) | -410.7 (-1.6%) | no |
| client | hello/32/base-call/False/False | 17,938.3 (17,936.8–17,939.5) | 17,415.5 (17,415.1–17,420.2) | -522.8 (-2.9%) | 17,706.3 (17,705.8–17,709.0) | 17,287.1 (17,285.4–17,293.7) | -419.2 (-2.4%) | no |
| client | hello/32/base-call/True/False | 26,013.6 (26,013.1–26,015.8) | 25,435.2 (25,433.2–25,435.9) | -578.4 (-2.2%) | 25,476.0 (25,473.3–25,476.8) | 25,061.0 (25,030.0–25,062.3) | -415.0 (-1.6%) | no |
| client | hello/32/base-connection/False/False | 8,112.6 (8,071.2–8,119.8) | 8,002.3 (7,894.2–8,004.3) | -110.3 (-1.4%) | 8,197.2 (8,191.6–8,230.5) | 8,129.1 (8,126.6–8,183.1) | -68.1 (-0.8%) | no |
| client | hello/32/base-connection/True/False | 15,593.5 (15,593.1–15,595.2) | 15,449.3 (15,449.2–15,449.4) | -144.2 (-0.9%) | 15,451.0 (15,448.6–15,455.3) | 15,350.5 (15,348.2–15,353.5) | -100.5 (-0.7%) | no |
| client | hello/32/base-open-spawned/False/False | 17,877.6 (17,874.9–17,883.6) | 17,335.5 (17,334.5–17,336.4) | -542.1 (-3.0%) | 17,547.4 (17,546.2–17,549.3) | 17,255.7 (17,249.5–17,261.5) | -291.7 (-1.7%) | no |
| client | hello/32/base-open-spawned/True/False | 26,090.9 (26,042.8–26,094.4) | 25,384.3 (25,369.6–25,525.7) | -706.6 (-2.7%) | 25,588.2 (25,484.5–25,635.6) | 25,142.1 (25,040.6–25,216.9) | -446.1 (-1.7%) | no |
| client | hello/32/base-open/False/False | 17,880.9 (17,880.0–17,883.7) | 17,344.9 (17,323.0–17,347.9) | -536.0 (-3.0%) | 17,698.7 (17,697.3–17,705.3) | 17,245.6 (17,109.7–17,266.6) | -453.1 (-2.6%) | no |
| client | hello/32/base-open/True/False | 25,977.3 (25,966.2–26,087.0) | 25,414.2 (25,390.0–25,492.8) | -563.1 (-2.2%) | 25,489.4 (25,487.4–25,593.4) | 25,123.5 (25,031.3–25,152.0) | -365.9 (-1.4%) | no |
| proxy | both-65536/1/base-open/False/False | 62,915.8 (62,893.3–63,033.0) | 61,263.4 (61,248.8–61,280.2) | -1,652.4 (-2.6%) | 62,064.6 (62,027.8–62,077.0) | 60,372.9 (60,350.9–60,398.2) | -1,691.7 (-2.7%) | no |
| proxy | both-65536/1/base-open/False/True | 60,983.5 (60,958.8–61,020.8) | 59,342.6 (59,336.6–59,369.1) | -1,640.9 (-2.7%) | 60,126.3 (60,096.2–60,374.4) | 58,480.3 (58,475.5–58,702.9) | -1,646.0 (-2.7%) | no |
| proxy | both-65536/32/base-open/False/False | 50,870.2 (50,724.6–52,614.9) | 49,310.2 (49,284.9–52,409.1) | -1,560.0 (-3.1%) | 50,921.5 (50,871.0–51,273.7) | 49,582.9 (49,580.4–50,260.4) | -1,338.6 (-2.6%) | no |
| proxy | both-65536/32/base-open/False/True | 49,996.8 (49,755.5–51,690.4) | 48,462.0 (48,403.5–50,668.5) | -1,534.8 (-3.1%) | 49,945.0 (49,918.1–50,222.7) | 48,682.6 (48,679.3–48,714.8) | -1,262.4 (-2.5%) | no |
| proxy | hello/1/base-open/False/False | 32,411.9 (32,410.4–32,414.6) | 31,287.5 (31,285.0–31,288.6) | -1,124.4 (-3.5%) | 30,980.2 (30,979.1–30,980.4) | 29,894.4 (29,893.8–29,897.1) | -1,085.8 (-3.5%) | no |
| proxy | hello/1/base-open/False/True | 32,585.2 (32,582.4–32,589.4) | 31,456.1 (31,454.8–31,457.4) | -1,129.1 (-3.5%) | 31,130.3 (31,130.0–31,130.4) | 30,043.4 (30,042.8–30,043.5) | -1,086.9 (-3.5%) | no |
| proxy | hello/32/base-open/False/False | 23,700.5 (23,676.7–23,714.2) | 22,834.1 (22,829.5–22,838.4) | -866.4 (-3.7%) | 23,295.4 (23,285.4–23,313.9) | 22,604.1 (22,600.0–22,606.6) | -691.3 (-3.0%) | no |
| proxy | hello/32/base-open/False/True | 23,847.0 (23,841.4–23,863.1) | 23,002.3 (23,001.1–23,009.3) | -844.7 (-3.5%) | 23,445.3 (23,432.9–23,457.3) | 22,752.1 (22,744.2–22,781.7) | -693.2 (-3.0%) | no |
| proxy | response-1048576/1/base-open/False/False | 221,840.2 (221,823.9–222,244.8) | 213,462.2 (213,395.2–213,861.8) | -8,378.0 (-3.8%) | 222,004.3 (222,001.4–227,526.8) | 213,020.7 (213,018.0–213,026.3) | -8,983.6 (-4.0%) | no |
| proxy | response-1048576/1/base-open/False/True | 222,012.6 (222,002.9–222,117.1) | 213,573.5 (213,565.1–250,001.9) | -8,439.1 (-3.8%) | 222,156.8 (222,153.5–261,104.8) | 213,169.4 (213,164.9–213,349.9) | -8,987.4 (-4.0%) | no |
| proxy | response-1048576/32/base-open/False/False | 213,584.6 (213,238.9–219,457.1) | 205,375.1 (205,184.9–207,167.8) | -8,209.5 (-3.8%) | 214,612.2 (214,520.4–216,543.1) | 206,187.4 (205,932.3–206,538.6) | -8,424.8 (-3.9%) | no |
| proxy | response-1048576/32/base-open/False/True | 213,971.1 (213,602.7–218,713.2) | 205,490.3 (205,380.4–206,133.3) | -8,480.8 (-4.0%) | 216,295.7 (214,617.4–217,535.0) | 206,460.7 (206,189.1–207,014.4) | -9,835.0 (-4.5%) | no |
| proxy | upload-1048576/1/base-open/False/False | 226,944.9 (210,242.8–228,952.7) | 207,343.5 (207,075.5–224,717.0) | -19,601.4 (-8.6%) | 214,326.4 (214,301.4–231,833.5) | 230,302.0 (212,767.8–232,158.6) | +15,975.6 (+7.5%) | no |
| proxy | upload-1048576/1/base-open/False/True | 207,935.1 (207,846.6–209,696.8) | 205,681.8 (205,585.6–210,875.4) | -2,253.3 (-1.1%) | 212,747.2 (212,676.2–213,422.3) | 211,371.2 (211,303.6–215,372.3) | -1,376.0 (-0.6%) | no |
| proxy | upload-1048576/32/base-open/False/False | 229,754.0 (223,964.3–232,988.0) | 227,690.6 (225,251.7–234,853.2) | -2,063.4 (-0.9%) | 237,914.7 (227,646.3–244,304.6) | 234,660.5 (231,347.1–242,436.3) | -3,254.2 (-1.4%) | no |
| proxy | upload-1048576/32/base-open/False/True | 213,163.3 (202,666.2–215,747.6) | 203,987.2 (202,739.8–210,306.8) | -9,176.1 (-4.3%) | 216,747.3 (208,978.5–219,517.4) | 216,049.5 (211,537.4–218,689.7) | -697.8 (-0.3%) | no |
| proxy | upload-chunked-1048576/1/base-open/False/False | 487,510.9 (487,102.1–487,910.6) | 484,677.6 (484,167.2–485,320.9) | -2,833.3 (-0.6%) | 492,925.2 (492,764.7–493,100.0) | 491,557.9 (491,520.5–491,785.3) | -1,367.3 (-0.3%) | no |
| proxy | upload-chunked-1048576/1/base-open/False/True | 450,541.5 (450,402.6–450,739.2) | 447,482.0 (447,242.2–447,719.5) | -3,059.5 (-0.7%) | 455,990.2 (455,934.9–456,515.0) | 454,479.0 (454,240.0–454,926.3) | -1,511.2 (-0.3%) | no |
| proxy | upload-chunked-1048576/32/base-open/False/False | 484,989.7 (482,780.1–496,404.9) | 492,682.3 (483,541.0–494,895.0) | +7,692.6 (+1.6%) | 497,343.8 (492,770.8–504,708.9) | 500,842.6 (497,151.6–502,519.7) | +3,498.8 (+0.7%) | no |
| proxy | upload-chunked-1048576/32/base-open/False/True | 460,656.0 (458,303.1–463,013.5) | 456,096.5 (440,490.6–456,471.8) | -4,559.5 (-1.0%) | 465,076.4 (463,831.2–466,801.9) | 462,719.9 (462,569.9–464,537.9) | -2,356.5 (-0.5%) | no |

Marked: 5 of 48 cases: hello base-native (default); hello base-native-spawned (default); hello base-native-spawned-2 (default); hello base-tokio (default); hello hyper-tokio (default)

How to read the marked cases:

- **Four real marks, all hello, all in the default profile only:** base-native +26.9, base-native-spawned +25.0, base-native-spawned-2 +21.8 and base-tokio +10.9. With one codegen unit, each is below main (−5.9, −6.1, −37.2, −16.4), as section 1 found.
- **One mark that isn't a rise:** hyper-tokio, +0.1. Main's three repeats were all 5,854.7, so any higher median falls outside the range. hyper-tokio doesn't run Base's code, and its default difference is +0.1 with ranges that touch.
- **Nothing marked with one codegen unit:** no case is above main's spread in that setting.
- **Unmarked but worth a look:** heap upload of 1 MiB at concurrency 1 is +15,976 with one codegen unit and −19,601 by default. Both builds jump between about 207–214k and 225–232k from run to run (see the ranges), so its median depends on how many runs landed high. The chunked heap upload at concurrency 32 is +7,693 by default and +3,499 with one codegen unit, also inside main's range.
- **Everywhere else:** the client counts 37–707 fewer instructions a request on every path in both settings, and the proxy 691–9,835 fewer on all its fixed-size cases.
