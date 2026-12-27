# Round 3 on hana, 2026-12-27: verdict **miss** (one case)

The method is the user's of 2026-12-27 ("Let's try (a)"): instructions counted with `codegen-units = 1` builds for main and the candidate alike, and timings on the normal release builds. Release only if every instruction case is at or below main's spread, and the re-timed client path overlaps main.

Candidate: base-buffer `f5e1946`, base-scheduler `0d257d3`, base-http `ea47a0ae`. Main: base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1. Ran 10:48–12:22 under `/tmp/base-benchmark-host.lock`, on CPU 3, alternating, with falcon and jellyfin stopped; both confirmed `active` afterwards.

## Verdict

- **Client path re-timed:** passes. All four ranges overlap. The candidate's median is equal or better in all four: default +9.6% req/s and −6.3% CPU, aligned +0.4% and −0.9%.
- **cg1 counts:** pass, 48 of 48 at or below main's spread.
- **cg1-aligned counts:** **one miss** in 48: client `hello/32/base-connection/False/False`, candidate median 8,874.0 against main's maximum 8,852.9, 21.1 above main's spread (+89.5 against main's median, +1.0%).
- **That case is bimodal in both builds:** every repeat lands near 8,400–8,530 or near 8,780–8,930.
  - main: 8,512.1, 8,521.7 | 8,784.5, 8,790.5, 8,852.9;
  - candidate: 8,408.6 | 8,787.9, 8,874.0, 8,876.4, 8,926.9.
  - Each build has three or four of its five repeats in the upper mode; the medians are both upper-mode values.
  - In the same round's cg1 build, the candidate's median is 8,386.6 against main's 8,424.8 (−38.2).
  - Earlier rounds, counted on hana in the normal builds: round 1 default −160.9, round 1 aligned +100.6 (within main's spread), round 2 default −187.6, round 2 aligned −22.3. Counted locally on round 2's commits (round 1's diagnosis, section 4): −110.3 in the default profile, −68.1 with one codegen unit.

## Instructions a request, cg1 (5 repeats a build)

| workload | case | main | candidate | difference | at or below main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,043.4 (6,043.4–6,043.4) | 6,033.2 (6,033.2–6,033.4) | -10.2 (-0.17%) | yes |
| hello | base-native | 5,896.4 (5,896.4–5,896.6) | 5,890.3 (5,890.2–5,890.3) | -6.1 (-0.10%) | yes |
| hello | base-native-background | 8,360.9 (8,236.6–8,449.3) | 8,130.0 (7,972.9–8,210.1) | -230.9 (-2.76%) | yes |
| hello | base-native-spawned | 6,051.3 (6,051.2–6,051.3) | 6,045.2 (6,045.2–6,045.4) | -6.1 (-0.10%) | yes |
| hello | base-native-spawned-2 | 6,114.8 (6,112.7–6,124.1) | 6,109.5 (6,106.7–6,118.6) | -5.3 (-0.09%) | yes |
| hello | base-tokio | 6,274.1 (6,274.1–6,274.2) | 6,259.1 (6,258.9–6,259.2) | -15.0 (-0.24%) | yes |
| hello | hyper-task-tokio | 5,790.0 (5,790.0–5,790.0) | 5,790.0 (5,790.0–5,790.1) | +0.0 (+0.00%) | yes |
| hello | hyper-tokio | 5,787.1 (5,787.1–5,787.2) | 5,787.1 (5,787.1–5,787.3) | +0.0 (+0.00%) | yes |
| client | hello/1/base-call-spawned/False/False | 22,012.3 (22,012.2–22,012.6) | 21,449.3 (21,449.1–21,449.4) | -563.0 (-2.56%) | yes |
| client | hello/1/base-call-spawned/True/False | 29,943.5 (29,943.4–29,943.9) | 29,388.9 (29,388.5–29,389.2) | -554.6 (-1.85%) | yes |
| client | hello/1/base-call/False/False | 21,983.2 (21,983.2–21,983.3) | 21,480.4 (21,480.1–21,480.5) | -502.8 (-2.29%) | yes |
| client | hello/1/base-call/True/False | 29,948.8 (29,948.7–29,949.0) | 29,431.9 (29,431.7–29,432.1) | -516.9 (-1.73%) | yes |
| client | hello/1/base-connection/False/False | 10,523.9 (10,523.6–10,524.1) | 10,482.8 (10,482.7–10,482.8) | -41.1 (-0.39%) | yes |
| client | hello/1/base-connection/True/False | 18,342.1 (18,341.9–18,342.2) | 18,237.2 (18,236.9–18,237.4) | -104.9 (-0.57%) | yes |
| client | hello/1/base-open-spawned/False/False | 21,857.2 (21,857.1–21,857.4) | 21,288.2 (21,288.0–21,288.4) | -569.0 (-2.60%) | yes |
| client | hello/1/base-open-spawned/True/False | 29,858.3 (29,858.3–29,858.4) | 29,301.9 (29,301.7–29,302.2) | -556.4 (-1.86%) | yes |
| client | hello/1/base-open/False/False | 21,864.3 (21,864.1–21,864.4) | 21,321.3 (21,321.1–21,321.4) | -543.0 (-2.48%) | yes |
| client | hello/1/base-open/True/False | 29,865.5 (29,865.5–29,865.9) | 29,322.8 (29,322.3–29,322.8) | -542.7 (-1.82%) | yes |
| client | hello/32/base-call-spawned/False/False | 19,196.2 (19,192.3–19,197.4) | 18,757.4 (18,755.2–18,760.2) | -438.8 (-2.29%) | yes |
| client | hello/32/base-call-spawned/True/False | 27,308.2 (27,302.8–27,316.0) | 26,888.3 (26,874.6–26,899.9) | -419.9 (-1.54%) | yes |
| client | hello/32/base-call/False/False | 19,149.4 (19,147.3–19,149.5) | 18,757.1 (18,755.8–18,759.0) | -392.3 (-2.05%) | yes |
| client | hello/32/base-call/True/False | 27,306.3 (27,300.5–27,309.0) | 26,892.3 (26,889.7–26,893.1) | -414.0 (-1.52%) | yes |
| client | hello/32/base-connection/False/False | 8,424.8 (8,377.2–8,501.1) | 8,386.6 (8,304.7–8,593.6) | -38.2 (-0.45%) | yes |
| client | hello/32/base-connection/True/False | 16,139.9 (16,136.0–16,151.7) | 16,029.3 (16,026.9–16,050.3) | -110.6 (-0.69%) | yes |
| client | hello/32/base-open-spawned/False/False | 19,030.2 (18,875.3–19,031.6) | 18,581.1 (18,567.2–18,584.6) | -449.1 (-2.36%) | yes |
| client | hello/32/base-open-spawned/True/False | 27,204.4 (27,188.8–27,354.3) | 26,776.2 (26,736.2–26,915.8) | -428.2 (-1.57%) | yes |
| client | hello/32/base-open/False/False | 19,026.4 (18,876.2–19,028.5) | 18,581.4 (18,433.0–18,587.2) | -445.0 (-2.34%) | yes |
| client | hello/32/base-open/True/False | 27,192.7 (27,184.3–27,198.1) | 26,762.4 (26,743.8–26,765.0) | -430.3 (-1.58%) | yes |
| proxy | both-65536/1/base-open/False/False | 61,371.4 (61,370.5–61,396.4) | 59,688.6 (59,686.3–59,703.4) | -1,682.8 (-2.74%) | yes |
| proxy | both-65536/1/base-open/False/True | 60,640.1 (60,637.6–60,678.1) | 59,004.8 (59,002.5–59,020.2) | -1,635.3 (-2.70%) | yes |
| proxy | both-65536/32/base-open/False/False | 51,163.4 (51,132.3–51,628.0) | 49,801.2 (49,747.9–49,823.5) | -1,362.2 (-2.66%) | yes |
| proxy | both-65536/32/base-open/False/True | 50,755.1 (50,659.2–51,005.0) | 49,301.6 (49,295.2–49,496.7) | -1,453.5 (-2.86%) | yes |
| proxy | hello/1/base-open/False/False | 32,689.2 (32,688.9–32,689.7) | 31,597.1 (31,596.9–31,597.4) | -1,092.1 (-3.34%) | yes |
| proxy | hello/1/base-open/False/True | 32,878.2 (32,878.0–32,878.3) | 31,781.0 (31,780.9–31,781.4) | -1,097.2 (-3.34%) | yes |
| proxy | hello/32/base-open/False/False | 24,980.0 (24,978.4–24,990.1) | 24,306.2 (24,300.0–24,311.7) | -673.8 (-2.70%) | yes |
| proxy | hello/32/base-open/False/True | 25,181.3 (25,161.0–25,186.6) | 24,492.3 (24,483.0–24,493.9) | -689.0 (-2.74%) | yes |
| proxy | response-1048576/1/base-open/False/False | 223,050.3 (223,043.5–223,055.7) | 213,806.8 (213,798.7–213,819.2) | -9,243.5 (-4.14%) | yes |
| proxy | response-1048576/1/base-open/False/True | 223,257.4 (223,228.4–255,033.3) | 213,992.6 (213,978.4–213,998.2) | -9,264.8 (-4.15%) | yes |
| proxy | response-1048576/32/base-open/False/False | 215,766.1 (215,695.4–220,215.0) | 207,021.7 (206,909.0–209,941.4) | -8,744.4 (-4.05%) | yes |
| proxy | response-1048576/32/base-open/False/True | 215,955.3 (215,856.5–217,474.8) | 207,213.1 (207,116.5–207,993.5) | -8,742.2 (-4.05%) | yes |
| proxy | upload-1048576/1/base-open/False/False | 219,912.7 (219,853.5–239,199.9) | 235,663.8 (218,086.4–237,088.4) | +15,751.1 (+7.16%) | yes |
| proxy | upload-1048576/1/base-open/False/True | 218,782.5 (218,714.8–219,258.7) | 217,238.1 (217,203.8–217,365.2) | -1,544.4 (-0.71%) | yes |
| proxy | upload-1048576/32/base-open/False/False | 241,740.8 (234,926.7–246,391.8) | 240,510.6 (239,724.2–241,967.7) | -1,230.2 (-0.51%) | yes |
| proxy | upload-1048576/32/base-open/False/True | 221,482.3 (220,251.9–224,063.3) | 220,066.0 (219,165.4–221,774.2) | -1,416.3 (-0.64%) | yes |
| proxy | upload-chunked-1048576/1/base-open/False/False | 457,590.8 (457,361.9–457,701.7) | 455,550.8 (454,999.6–455,800.5) | -2,040.0 (-0.45%) | yes |
| proxy | upload-chunked-1048576/1/base-open/False/True | 420,872.4 (420,702.4–421,125.4) | 418,956.9 (418,597.0–419,290.6) | -1,915.5 (-0.46%) | yes |
| proxy | upload-chunked-1048576/32/base-open/False/False | 483,663.2 (476,872.2–486,906.4) | 473,852.6 (468,591.6–484,246.5) | -9,810.6 (-2.03%) | yes |
| proxy | upload-chunked-1048576/32/base-open/False/True | 446,132.8 (442,738.1–448,090.1) | 443,946.3 (439,641.3–446,761.9) | -2,186.5 (-0.49%) | yes |

48 of 48 at or below main's spread.

## Instructions a request, cg1-aligned (5 repeats a build)

| workload | case | main | candidate | difference | at or below main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,157.5 (6,157.4–6,157.5) | 6,144.4 (6,144.3–6,144.6) | -13.1 (-0.21%) | yes |
| hello | base-native | 6,008.1 (6,008.0–6,008.1) | 6,003.9 (6,003.8–6,004.0) | -4.2 (-0.07%) | yes |
| hello | base-native-background | 8,542.2 (8,400.0–8,587.6) | 8,373.1 (7,997.2–8,381.8) | -169.1 (-1.98%) | yes |
| hello | base-native-spawned | 6,165.6 (6,165.5–6,165.6) | 6,161.4 (6,161.4–6,161.5) | -4.2 (-0.07%) | yes |
| hello | base-native-spawned-2 | 6,231.1 (6,229.2–6,248.9) | 6,236.2 (6,227.5–6,237.6) | +5.1 (+0.08%) | yes |
| hello | base-tokio | 6,394.5 (6,394.4–6,394.7) | 6,369.5 (6,369.3–6,369.5) | -25.0 (-0.39%) | yes |
| hello | hyper-task-tokio | 5,932.5 (5,932.5–5,932.6) | 5,932.6 (5,932.5–5,932.6) | +0.1 (+0.00%) | yes |
| hello | hyper-tokio | 5,929.5 (5,929.5–5,929.6) | 5,929.6 (5,929.5–5,929.6) | +0.1 (+0.00%) | yes |
| client | hello/1/base-call-spawned/False/False | 22,327.0 (22,326.6–22,327.2) | 21,768.7 (21,768.6–21,768.8) | -558.3 (-2.50%) | yes |
| client | hello/1/base-call-spawned/True/False | 30,425.2 (30,424.6–30,425.4) | 29,875.5 (29,875.2–29,876.0) | -549.7 (-1.81%) | yes |
| client | hello/1/base-call/False/False | 22,296.9 (22,296.6–22,297.0) | 21,800.9 (21,800.8–21,800.9) | -496.0 (-2.22%) | yes |
| client | hello/1/base-call/True/False | 30,453.1 (30,452.8–30,453.8) | 29,919.4 (29,918.6–29,920.3) | -533.7 (-1.75%) | yes |
| client | hello/1/base-connection/False/False | 10,725.5 (10,725.3–10,725.6) | 10,693.5 (10,693.4–10,693.6) | -32.0 (-0.30%) | yes |
| client | hello/1/base-connection/True/False | 18,690.8 (18,690.3–18,690.8) | 18,573.7 (18,573.4–18,574.1) | -117.1 (-0.63%) | yes |
| client | hello/1/base-open-spawned/False/False | 22,170.8 (22,170.7–22,170.9) | 21,607.6 (21,607.6–21,607.8) | -563.2 (-2.54%) | yes |
| client | hello/1/base-open-spawned/True/False | 30,341.2 (30,340.5–30,341.5) | 29,788.1 (29,787.8–29,788.3) | -553.1 (-1.82%) | yes |
| client | hello/1/base-open/False/False | 22,176.9 (22,176.8–22,177.0) | 21,641.8 (21,641.7–21,642.0) | -535.1 (-2.41%) | yes |
| client | hello/1/base-open/True/False | 30,369.1 (30,368.5–30,369.3) | 29,810.0 (29,809.7–29,810.1) | -559.1 (-1.84%) | yes |
| client | hello/32/base-call-spawned/False/False | 19,454.1 (19,447.3–19,457.0) | 19,024.5 (19,023.7–19,031.2) | -429.6 (-2.21%) | yes |
| client | hello/32/base-call-spawned/True/False | 27,726.8 (27,722.5–27,739.0) | 27,331.8 (27,307.0–27,332.8) | -395.0 (-1.42%) | yes |
| client | hello/32/base-call/False/False | 19,408.8 (19,406.8–19,418.5) | 19,027.5 (19,020.3–19,028.6) | -381.3 (-1.96%) | yes |
| client | hello/32/base-call/True/False | 27,735.8 (27,723.4–27,738.7) | 27,343.9 (27,333.3–27,348.2) | -391.9 (-1.41%) | yes |
| client | hello/32/base-connection/False/False | 8,784.5 (8,512.1–8,852.9) | 8,874.0 (8,408.6–8,926.9) | +89.5 (+1.02%) | **no** |
| client | hello/32/base-connection/True/False | 16,439.9 (16,434.3–16,479.2) | 16,323.0 (16,319.4–16,369.0) | -116.9 (-0.71%) | yes |
| client | hello/32/base-open-spawned/False/False | 19,282.9 (19,129.2–19,285.7) | 18,850.6 (18,829.4–18,856.1) | -432.3 (-2.24%) | yes |
| client | hello/32/base-open-spawned/True/False | 27,753.8 (27,612.0–27,768.3) | 27,225.9 (27,183.9–27,360.4) | -527.9 (-1.90%) | yes |
| client | hello/32/base-open/False/False | 19,283.7 (19,132.2–19,286.2) | 18,853.6 (18,838.9–18,856.8) | -430.1 (-2.23%) | yes |
| client | hello/32/base-open/True/False | 27,607.8 (27,596.6–27,619.8) | 27,191.0 (27,189.5–27,200.0) | -416.8 (-1.51%) | yes |
| proxy | both-65536/1/base-open/False/False | 62,489.7 (62,487.9–62,508.7) | 60,761.1 (60,747.6–60,763.1) | -1,728.6 (-2.77%) | yes |
| proxy | both-65536/1/base-open/False/True | 61,746.3 (61,738.9–61,750.1) | 60,078.4 (60,070.9–60,105.1) | -1,667.9 (-2.70%) | yes |
| proxy | both-65536/32/base-open/False/False | 52,154.5 (52,050.8–52,449.5) | 50,636.6 (50,619.8–50,777.1) | -1,517.9 (-2.91%) | yes |
| proxy | both-65536/32/base-open/False/True | 51,664.1 (51,531.9–51,829.2) | 50,195.1 (50,172.2–50,618.6) | -1,469.0 (-2.84%) | yes |
| proxy | hello/1/base-open/False/False | 33,281.1 (33,280.9–33,281.2) | 32,176.2 (32,176.0–32,176.2) | -1,104.9 (-3.32%) | yes |
| proxy | hello/1/base-open/False/True | 33,469.9 (33,469.9–33,470.3) | 32,360.0 (32,359.9–32,360.2) | -1,109.9 (-3.32%) | yes |
| proxy | hello/32/base-open/False/False | 25,386.7 (25,381.1–25,390.3) | 24,713.4 (24,710.5–24,720.8) | -673.3 (-2.65%) | yes |
| proxy | hello/32/base-open/False/True | 25,575.8 (25,566.7–25,587.9) | 24,899.8 (24,898.1–24,902.3) | -676.0 (-2.64%) | yes |
| proxy | response-1048576/1/base-open/False/False | 227,940.9 (227,932.9–227,946.6) | 218,170.5 (218,097.6–252,310.8) | -9,770.4 (-4.29%) | yes |
| proxy | response-1048576/1/base-open/False/True | 228,141.6 (228,135.6–228,153.1) | 218,300.1 (218,284.8–285,000.8) | -9,841.5 (-4.31%) | yes |
| proxy | response-1048576/32/base-open/False/False | 220,863.6 (220,414.4–225,861.5) | 211,031.6 (211,018.1–211,303.3) | -9,832.0 (-4.45%) | yes |
| proxy | response-1048576/32/base-open/False/True | 220,682.9 (220,638.4–220,811.6) | 211,459.0 (211,264.6–219,157.9) | -9,223.9 (-4.18%) | yes |
| proxy | upload-1048576/1/base-open/False/False | 224,406.4 (223,965.0–242,834.1) | 241,011.4 (222,243.1–241,731.5) | +16,605.0 (+7.40%) | yes |
| proxy | upload-1048576/1/base-open/False/True | 222,904.3 (222,811.6–223,505.2) | 221,339.5 (221,282.4–221,461.4) | -1,564.8 (-0.70%) | yes |
| proxy | upload-1048576/32/base-open/False/False | 244,571.7 (243,875.9–251,191.2) | 242,979.5 (241,149.4–246,395.7) | -1,592.2 (-0.65%) | yes |
| proxy | upload-1048576/32/base-open/False/True | 225,205.8 (222,521.2–228,231.5) | 224,411.5 (221,461.9–224,670.0) | -794.3 (-0.35%) | yes |
| proxy | upload-chunked-1048576/1/base-open/False/False | 464,167.3 (464,043.2–464,424.2) | 461,964.7 (461,940.0–462,785.2) | -2,202.6 (-0.47%) | yes |
| proxy | upload-chunked-1048576/1/base-open/False/True | 427,262.7 (427,025.9–427,539.3) | 425,439.1 (425,291.0–425,998.0) | -1,823.6 (-0.43%) | yes |
| proxy | upload-chunked-1048576/32/base-open/False/False | 489,400.0 (479,469.5–493,262.6) | 483,586.5 (479,676.9–489,084.8) | -5,813.5 (-1.19%) | yes |
| proxy | upload-chunked-1048576/32/base-open/False/True | 453,749.5 (451,612.3–461,139.0) | 445,712.6 (443,648.0–459,073.8) | -8,036.9 (-1.77%) | yes |

47 of 48 at or below main's spread.

## Client path: base-open, TCP, 32 connections (10 invocations a build, alternating)

| build | metric | main | candidate | difference of medians | ranges |
| --- | --- | --- | --- | --- | --- |
| default | req/s | 88,239.5 (85,451.0–96,903.0) | 96,713.5 (90,558.0–98,805.0) | +9.6% | overlap |
| default | CPU µs/req | 9.1 (8.6–9.5) | 8.5 (8.4–8.9) | -6.3% | overlap |
| aligned | req/s | 95,301.5 (92,680.0–98,399.0) | 95,693.5 (93,533.0–101,617.0) | +0.4% | overlap |
| aligned | CPU µs/req | 8.7 (8.3–8.8) | 8.6 (8.1–8.8) | -0.9% | overlap |

Misses: cg1-aligned client hello/32/base-connection/False/False +89.5 (candidate 8,874.0, main max 8,852.9)
