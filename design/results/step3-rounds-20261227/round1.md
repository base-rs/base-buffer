# Round 1 on hana: step 3 against main, 2026-12-26 22:47 to 2026-12-27 05:37

*Corrected on 2026-12-27 in [the record](../../buffer-model.md#step-3s-rounds-on-hana): fan-out's small-send slowdowns are heap placement, not code. This round's placement study moved the heap with `FANOUT_SHIFT`, which leaves the connection buffer's data where it was, so its placements were one placement for that cost ([fanout-placement](fanout-placement/readme.md)).*

Step 3: base-buffer `5e4826b`, base-scheduler `8672c76`, base-http `230dbb61`. Main: base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1. Default and aligned builds; falcon and jellyfin stopped while measuring and active after. This round is not what would be released: the simplification with the fan-out fix is round 2.

## hello (base-benchmark, recorded, 10 rounds, a layout replica of main)

| build kind | scenario | variant | wall_time: change [rounds], worse, replica's range | cpu_time_per_operation: change [rounds], worse, replica's range | user_cpu_time_per_operation: change [rounds], worse, replica's range | gate |
| --- | --- | --- | --- | --- | --- | --- |
| default | http-closed | base-native | -0.50% [-1.73%, +12.15%], 3/10, within ±6.22% | -0.41% [-2.17%, +11.28%], 4/10, within ±6.00% | -1.14% [-6.58%, +12.15%], 2/10, within ±7.68% | within noise |
| default | http-closed | base-iouring | -4.28% [-9.31%, +10.61%], 2/10, within ±8.30% | -3.79% [-8.54%, +12.33%], 2/10, within ±7.75% | -4.72% [-10.79%, +21.58%], 2/10, within ±10.93% | within noise |
| default | http-closed | base-tokio | -2.15% [-4.80%, +2.25%], 2/10, within ±7.38% | -2.31% [-4.31%, +1.04%], 2/10, within ±5.80% | -2.94% [-7.59%, +5.00%], 2/10, within ±8.94% | within noise |
| default | http-closed | hyper-tokio | -2.75% [-9.33%, +5.39%], 3/10, within ±9.20% | -2.45% [-9.17%, +4.91%], 3/10, within ±9.13% | -3.36% [-15.84%, +8.80%], 3/10, within ±14.38% | within noise |
| default | http-closed | base-native-background | -2.31% [-8.99%, +2.51%], 1/10, within ±8.56% | -2.55% [-9.69%, +2.98%], 1/10, within ±9.36% | -5.63% [-9.61%, +5.97%], 1/10, within ±10.37% | within noise |
| default | http-closed | hyper-task-tokio | -3.82% [-12.27%, +4.08%], 2/10, within ±11.14% | -3.28% [-11.97%, +4.28%], 2/10, within ±10.30% | -6.04% [-19.36%, +6.42%], 3/10, within ±16.81% | within noise |
| default | http-closed-placement | base-native | -1.35% [-6.18%, +1.77%], 2/10, within ±5.68% | -1.86% [-6.94%, +1.17%], 2/10, within ±5.59% | -5.18% [-10.12%, +4.94%], 1/10, within ±9.93% | within noise |
| default | http-closed-placement | base-native-spawned | -4.66% [-6.92%, +1.17%], 1/10, within ±5.61% | -4.30% [-7.30%, +1.23%], 1/10, within ±5.82% | -7.94% [-12.20%, +0.74%], 1/10, within ±10.94% | within noise |
| default | http-closed-placement | base-native-spawned-2 | -2.73% [-6.31%, -0.49%], 0/10, within ±4.63% | -2.05% [-6.24%, +0.32%], 1/10, within ±5.12% | -2.71% [-7.54%, +1.60%], 1/10, within ±8.48% | within noise |
| aligned | http-closed | base-native | +1.30% [-2.21%, +3.00%], 8/10, within ±11.73% | +1.02% [-2.50%, +3.16%], 8/10, within ±12.35% | +1.21% [-3.06%, +6.53%], 6/10, within ±13.60% | within noise |
| aligned | http-closed | base-iouring | +3.20% [-9.00%, +11.84%], 9/10, within ±7.98% | +3.23% [-8.95%, +12.16%], 9/10, within ±8.60% | +4.94% [-12.55%, +17.58%], 9/10, within ±12.30% | within noise |
| aligned | http-closed | base-tokio | +1.08% [-3.39%, +5.03%], 7/10, within ±9.80% | +0.95% [-4.73%, +3.20%], 6/10, within ±9.05% | +0.63% [-10.97%, +4.73%], 5/10, within ±12.98% | within noise |
| aligned | http-closed | hyper-tokio | -0.17% [-11.81%, +5.03%], 5/10, within ±13.40% | -0.34% [-13.43%, +5.07%], 4/10, within ±13.49% | +1.51% [-15.95%, +14.98%], 7/10, within ±18.36% | within noise |
| aligned | http-closed | base-native-background | +6.88% [-6.21%, +18.39%], 7/10, within ±9.19% | +6.69% [-6.40%, +20.26%], 7/10, within ±10.60% | +4.77% [-9.57%, +30.06%], 6/10, within ±15.34% | within noise |
| aligned | http-closed | hyper-task-tokio | -1.06% [-4.03%, +7.37%], 3/10, within ±8.50% | -1.22% [-3.79%, +7.21%], 3/10, within ±11.18% | +0.10% [-6.19%, +17.36%], 4/10, within ±17.42% | within noise |
| aligned | http-closed-placement | base-native | +2.45% [-3.57%, +12.30%], 8/10, within ±11.93% | +2.56% [-3.13%, +13.22%], 8/10, within ±11.57% | +4.16% [-6.02%, +17.45%], 8/10, within ±18.14% | within noise |
| aligned | http-closed-placement | base-native-spawned | +1.50% [-4.15%, +8.21%], 6/10, within ±4.64% | +1.51% [-2.76%, +10.04%], 6/10, within ±4.71% | +2.07% [-5.38%, +9.62%], 7/10, within ±6.89% | within noise |
| aligned | http-closed-placement | base-native-spawned-2 | -0.40% [-2.21%, +3.10%], 3/10, within ±2.57% | -0.45% [-2.23%, +3.88%], 4/10, within ±3.32% | +0.34% [-4.69%, +5.67%], 6/10, within ±7.33% | within noise |

## Instructions a request (perf stat, user)

### default

| workload | case | main | step 3 | difference | beyond main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,420.30 (6,420.30–6,420.30) | 6,425.20 (6,425.20–6,425.30) | +4.9 (+0.1%) | more |
| hello | base-native | 6,137.40 (6,137.40–6,137.60) | 6,142.60 (6,142.50–6,142.60) | +5.2 (+0.1%) | more |
| hello | base-native-background | 8,619.70 (8,418.80–8,673.10) | 8,580.40 (8,433.30–8,638.20) | -39.3 (-0.5%) | no |
| hello | base-native-spawned | 6,309.80 (6,309.70–6,309.80) | 6,315.70 (6,315.70–6,315.80) | +5.9 (+0.1%) | more |
| hello | base-native-spawned-2 | 6,382.70 (6,376.70–6,387.10) | 6,388.30 (6,382.70–6,392.90) | +5.6 (+0.1%) | more |
| hello | base-tokio | 6,746.80 (6,746.70–6,747.00) | 6,790.70 (6,790.70–6,790.70) | +43.9 (+0.7%) | more |
| hello | hyper-task-tokio | 5,925.60 (5,925.60–5,925.70) | 5,870.60 (5,870.60–5,870.60) | -55.0 (-0.9%) | fewer |
| hello | hyper-tokio | 5,921.70 (5,921.70–5,921.80) | 5,866.70 (5,866.70–5,866.90) | -55.0 (-0.9%) | fewer |
| client | hello/1/base-call-spawned/False/False | 22,757.00 (22,757.00–22,757.10) | 22,655.20 (22,655.10–22,655.20) | -101.8 (-0.4%) | fewer |
| client | hello/1/base-call-spawned/True/False | 31,052.00 (31,051.80–31,052.10) | 30,914.80 (30,914.60–30,915.20) | -137.2 (-0.4%) | fewer |
| client | hello/1/base-call/False/False | 22,732.10 (22,731.90–22,732.30) | 22,622.20 (22,621.80–22,622.40) | -109.9 (-0.5%) | fewer |
| client | hello/1/base-call/True/False | 31,010.90 (31,010.90–31,010.90) | 30,922.30 (30,921.80–30,922.50) | -88.6 (-0.3%) | fewer |
| client | hello/1/base-connection/False/False | 10,695.00 (10,694.80–10,695.20) | 10,660.90 (10,660.80–10,661.50) | -34.1 (-0.3%) | fewer |
| client | hello/1/base-connection/True/False | 18,936.90 (18,936.60–18,937.10) | 18,848.10 (18,847.60–18,848.10) | -88.8 (-0.5%) | fewer |
| client | hello/1/base-open-spawned/False/False | 22,579.00 (22,578.70–22,579.10) | 22,426.10 (22,425.80–22,426.40) | -152.9 (-0.7%) | fewer |
| client | hello/1/base-open-spawned/True/False | 30,919.60 (30,919.50–30,920.50) | 30,777.10 (30,777.10–30,777.60) | -142.5 (-0.5%) | fewer |
| client | hello/1/base-open/False/False | 22,540.00 (22,539.80–22,540.10) | 22,417.00 (22,416.90–22,417.20) | -123.0 (-0.5%) | fewer |
| client | hello/1/base-open/True/False | 30,878.80 (30,878.70–30,879.20) | 30,735.60 (30,735.30–30,736.20) | -143.2 (-0.5%) | fewer |
| client | hello/32/base-call-spawned/False/False | 19,426.90 (19,422.60–19,428.50) | 19,325.50 (19,323.90–19,326.20) | -101.4 (-0.5%) | fewer |
| client | hello/32/base-call-spawned/True/False | 27,903.10 (27,899.00–27,922.20) | 27,778.30 (27,769.90–27,792.10) | -124.8 (-0.4%) | fewer |
| client | hello/32/base-call/False/False | 19,424.60 (19,422.70–19,425.10) | 19,315.00 (19,309.80–19,316.20) | -109.6 (-0.6%) | fewer |
| client | hello/32/base-call/True/False | 27,900.60 (27,871.20–27,908.30) | 27,816.30 (27,787.50–27,820.20) | -84.3 (-0.3%) | fewer |
| client | hello/32/base-connection/False/False | 8,385.90 (8,354.50–8,394.80) | 8,225.00 (8,110.10–8,445.20) | -160.9 (-1.9%) | fewer |
| client | hello/32/base-connection/True/False | 16,370.90 (16,364.50–16,378.60) | 16,271.90 (16,269.70–16,275.40) | -99.0 (-0.6%) | fewer |
| client | hello/32/base-open-spawned/False/False | 19,228.10 (19,075.90–19,229.20) | 19,092.90 (19,086.40–19,093.10) | -135.2 (-0.7%) | no |
| client | hello/32/base-open-spawned/True/False | 27,777.90 (27,742.50–27,800.00) | 27,624.50 (27,612.40–27,767.00) | -153.4 (-0.6%) | fewer |
| client | hello/32/base-open/False/False | 19,078.30 (19,075.00–19,228.50) | 19,085.10 (18,944.90–19,100.70) | +6.8 (+0.0%) | no |
| client | hello/32/base-open/True/False | 27,731.10 (27,727.70–27,740.40) | 27,552.20 (27,543.40–27,583.70) | -178.9 (-0.6%) | fewer |
| proxy | both-65536/1/base-open/False/False | 62,303.60 (62,302.50–62,306.50) | 62,068.60 (62,067.20–62,076.50) | -235.0 (-0.4%) | fewer |
| proxy | both-65536/1/base-open/False/True | 61,561.90 (61,558.20–61,562.80) | 61,502.10 (61,502.00–61,502.40) | -59.8 (-0.1%) | fewer |
| proxy | both-65536/32/base-open/False/False | 51,462.90 (51,120.50–51,521.30) | 50,826.30 (50,795.40–50,882.80) | -636.6 (-1.2%) | fewer |
| proxy | both-65536/32/base-open/False/True | 50,562.20 (50,561.40–50,730.90) | 50,706.30 (50,440.30–50,848.30) | +144.1 (+0.3%) | no |
| proxy | hello/1/base-open/False/False | 34,158.30 (34,158.20–34,158.40) | 33,951.10 (33,951.10–33,951.30) | -207.2 (-0.6%) | fewer |
| proxy | hello/1/base-open/False/True | 34,360.20 (34,359.70–34,360.30) | 34,168.10 (34,168.00–34,168.20) | -192.1 (-0.6%) | fewer |
| proxy | hello/32/base-open/False/False | 25,404.90 (25,401.90–25,440.90) | 25,220.90 (25,220.30–25,226.50) | -184.0 (-0.7%) | fewer |
| proxy | hello/32/base-open/False/True | 25,615.30 (25,612.90–25,615.90) | 25,440.40 (25,435.70–25,445.00) | -174.9 (-0.7%) | fewer |
| proxy | response-1048576/1/base-open/False/False | 223,490.50 (223,480.20–241,416.10) | 222,827.90 (222,815.80–263,579.50) | -662.6 (-0.3%) | fewer |
| proxy | response-1048576/1/base-open/False/True | 223,698.20 (223,697.80–223,700.10) | 223,035.30 (223,031.40–223,047.60) | -662.9 (-0.3%) | fewer |
| proxy | response-1048576/32/base-open/False/False | 215,295.10 (215,188.00–215,434.90) | 214,524.20 (214,462.80–217,558.50) | -770.9 (-0.4%) | fewer |
| proxy | response-1048576/32/base-open/False/True | 215,483.80 (215,373.60–215,938.90) | 214,737.30 (214,673.10–215,261.70) | -746.5 (-0.3%) | fewer |
| proxy | upload-1048576/1/base-open/False/False | 232,534.10 (216,040.70–233,924.40) | 232,025.60 (214,504.90–233,395.80) | -508.5 (-0.2%) | no |
| proxy | upload-1048576/1/base-open/False/True | 213,863.20 (213,862.10–214,232.30) | 213,660.60 (213,611.60–213,970.90) | -202.6 (-0.1%) | fewer |
| proxy | upload-1048576/32/base-open/False/False | 233,494.20 (229,500.50–236,686.40) | 239,539.70 (229,928.30–241,101.20) | +6,045.5 (+2.6%) | more |
| proxy | upload-1048576/32/base-open/False/True | 215,705.00 (215,118.30–217,355.90) | 214,989.60 (214,966.30–217,761.80) | -715.4 (-0.3%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/False | 452,139.10 (452,020.10–452,338.00) | 451,276.30 (450,764.90–451,308.30) | -862.8 (-0.2%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/True | 415,546.30 (414,826.90–415,701.80) | 414,377.50 (414,355.10–414,484.40) | -1,168.8 (-0.3%) | fewer |
| proxy | upload-chunked-1048576/32/base-open/False/False | 474,842.50 (465,597.80–481,843.10) | 472,109.00 (466,064.50–475,713.50) | -2,733.5 (-0.6%) | no |
| proxy | upload-chunked-1048576/32/base-open/False/True | 447,843.90 (437,668.90–449,076.30) | 442,723.20 (440,323.20–443,147.80) | -5,120.7 (-1.1%) | no |

Proxy, step 3's pooled against its heap instructions:

| case | heap | pooled | difference |
| --- | --- | --- | --- |
| both-65536/1/base-open/False | 62,068.60 (62,067.20–62,076.50) | 61,502.10 (61,502.00–61,502.40) | -566.5 |
| both-65536/32/base-open/False | 50,826.30 (50,795.40–50,882.80) | 50,706.30 (50,440.30–50,848.30) | -120.0 |
| hello/1/base-open/False | 33,951.10 (33,951.10–33,951.30) | 34,168.10 (34,168.00–34,168.20) | +217.0 |
| hello/32/base-open/False | 25,220.90 (25,220.30–25,226.50) | 25,440.40 (25,435.70–25,445.00) | +219.5 |
| response-1048576/1/base-open/False | 222,827.90 (222,815.80–263,579.50) | 223,035.30 (223,031.40–223,047.60) | +207.4 |
| response-1048576/32/base-open/False | 214,524.20 (214,462.80–217,558.50) | 214,737.30 (214,673.10–215,261.70) | +213.1 |
| upload-1048576/1/base-open/False | 232,025.60 (214,504.90–233,395.80) | 213,660.60 (213,611.60–213,970.90) | -18,365.0 |
| upload-1048576/32/base-open/False | 239,539.70 (229,928.30–241,101.20) | 214,989.60 (214,966.30–217,761.80) | -24,550.1 |
| upload-chunked-1048576/1/base-open/False | 451,276.30 (450,764.90–451,308.30) | 414,377.50 (414,355.10–414,484.40) | -36,898.8 |
| upload-chunked-1048576/32/base-open/False | 472,109.00 (466,064.50–475,713.50) | 442,723.20 (440,323.20–443,147.80) | -29,385.8 |

### aligned

| workload | case | main | step 3 | difference | beyond main's spread |
| --- | --- | --- | --- | --- | --- |
| hello | base-iouring | 6,538.90 (6,538.90–6,539.00) | 6,545.90 (6,545.90–6,546.10) | +7.0 (+0.1%) | more |
| hello | base-native | 6,247.00 (6,246.90–6,247.10) | 6,259.10 (6,259.10–6,259.20) | +12.1 (+0.2%) | more |
| hello | base-native-background | 8,734.20 (8,682.00–8,790.00) | 8,784.70 (8,759.70–8,785.60) | +50.5 (+0.6%) | no |
| hello | base-native-spawned | 6,424.00 (6,424.00–6,424.00) | 6,437.00 (6,437.00–6,437.10) | +13.0 (+0.2%) | more |
| hello | base-native-spawned-2 | 6,497.00 (6,491.40–6,502.30) | 6,503.40 (6,500.90–6,526.10) | +6.4 (+0.1%) | more |
| hello | base-tokio | 6,873.30 (6,873.20–6,873.40) | 6,919.20 (6,919.10–6,919.30) | +45.9 (+0.7%) | more |
| hello | hyper-task-tokio | 6,063.20 (6,063.10–6,063.20) | 5,990.20 (5,990.20–5,990.20) | -73.0 (-1.2%) | fewer |
| hello | hyper-tokio | 6,059.30 (6,059.30–6,059.40) | 5,986.30 (5,986.30–5,986.40) | -73.0 (-1.2%) | fewer |
| client | hello/1/base-call-spawned/False/False | 23,121.10 (23,121.00–23,121.30) | 23,010.20 (23,009.80–23,010.30) | -110.9 (-0.5%) | fewer |
| client | hello/1/base-call-spawned/True/False | 31,554.80 (31,554.60–31,555.70) | 31,410.80 (31,410.70–31,411.00) | -144.0 (-0.5%) | fewer |
| client | hello/1/base-call/False/False | 23,101.90 (23,101.90–23,102.10) | 22,982.90 (22,982.90–22,983.00) | -119.0 (-0.5%) | fewer |
| client | hello/1/base-call/True/False | 31,520.10 (31,519.50–31,520.60) | 31,423.90 (31,423.40–31,424.30) | -96.2 (-0.3%) | fewer |
| client | hello/1/base-connection/False/False | 10,912.60 (10,912.40–10,912.80) | 10,878.60 (10,878.50–10,878.70) | -34.0 (-0.3%) | fewer |
| client | hello/1/base-connection/True/False | 19,311.00 (19,310.50–19,311.10) | 19,213.50 (19,213.20–19,213.50) | -97.5 (-0.5%) | fewer |
| client | hello/1/base-open-spawned/False/False | 22,945.10 (22,944.90–22,945.20) | 22,780.10 (22,779.90–22,780.20) | -165.0 (-0.7%) | fewer |
| client | hello/1/base-open-spawned/True/False | 31,424.80 (31,424.10–31,425.00) | 31,272.20 (31,271.90–31,272.20) | -152.6 (-0.5%) | fewer |
| client | hello/1/base-open/False/False | 22,911.90 (22,911.70–22,912.20) | 22,776.70 (22,776.60–22,777.00) | -135.2 (-0.6%) | fewer |
| client | hello/1/base-open/True/False | 31,390.10 (31,389.20–31,390.30) | 31,236.90 (31,236.70–31,237.00) | -153.2 (-0.5%) | fewer |
| client | hello/32/base-call-spawned/False/False | 19,724.90 (19,723.80–19,731.40) | 19,619.40 (19,613.90–19,624.00) | -105.5 (-0.5%) | fewer |
| client | hello/32/base-call-spawned/True/False | 28,348.50 (28,348.10–28,358.00) | 28,217.00 (28,208.80–28,223.30) | -131.5 (-0.5%) | fewer |
| client | hello/32/base-call/False/False | 19,728.60 (19,727.20–19,732.50) | 19,612.60 (19,605.30–19,612.80) | -116.0 (-0.6%) | fewer |
| client | hello/32/base-call/True/False | 28,330.20 (28,322.90–28,355.40) | 28,235.00 (28,232.80–28,242.50) | -95.2 (-0.3%) | fewer |
| client | hello/32/base-connection/False/False | 8,597.70 (8,397.40–8,723.60) | 8,698.30 (8,582.40–8,748.60) | +100.6 (+1.2%) | no |
| client | hello/32/base-connection/True/False | 16,677.50 (16,676.70–16,686.60) | 16,581.30 (16,581.10–16,586.20) | -96.2 (-0.6%) | fewer |
| client | hello/32/base-open-spawned/False/False | 19,533.50 (19,380.30–19,534.00) | 19,382.30 (19,380.30–19,382.90) | -151.2 (-0.8%) | no |
| client | hello/32/base-open-spawned/True/False | 28,278.00 (28,236.80–28,324.50) | 28,175.70 (28,063.90–28,215.50) | -102.3 (-0.4%) | fewer |
| client | hello/32/base-open/False/False | 19,532.60 (19,522.00–19,536.20) | 19,392.20 (19,390.70–19,400.20) | -140.4 (-0.7%) | fewer |
| client | hello/32/base-open/True/False | 28,160.90 (28,106.40–28,168.70) | 28,040.00 (28,020.40–28,127.20) | -120.9 (-0.4%) | fewer |
| proxy | both-65536/1/base-open/False/False | 63,385.30 (63,385.10–63,386.70) | 63,126.70 (63,125.10–63,127.50) | -258.6 (-0.4%) | fewer |
| proxy | both-65536/1/base-open/False/True | 62,639.30 (62,638.70–62,647.10) | 62,554.20 (62,551.00–62,576.70) | -85.1 (-0.1%) | fewer |
| proxy | both-65536/32/base-open/False/False | 51,951.00 (51,921.60–51,972.00) | 51,716.60 (51,479.50–51,795.90) | -234.4 (-0.5%) | fewer |
| proxy | both-65536/32/base-open/False/True | 51,735.20 (51,541.50–51,746.00) | 51,365.50 (51,343.00–51,517.60) | -369.7 (-0.7%) | fewer |
| proxy | hello/1/base-open/False/False | 34,775.30 (34,771.40–34,775.30) | 34,564.10 (34,563.90–34,564.20) | -211.2 (-0.6%) | fewer |
| proxy | hello/1/base-open/False/True | 34,977.20 (34,977.10–34,977.30) | 34,781.10 (34,780.90–34,781.20) | -196.1 (-0.6%) | fewer |
| proxy | hello/32/base-open/False/False | 25,844.60 (25,842.80–25,847.80) | 25,650.50 (25,650.00–25,661.90) | -194.1 (-0.8%) | fewer |
| proxy | hello/32/base-open/False/True | 26,047.70 (26,046.40–26,051.10) | 25,864.90 (25,862.90–25,875.20) | -182.8 (-0.7%) | fewer |
| proxy | response-1048576/1/base-open/False/False | 227,402.70 (227,377.20–227,404.30) | 226,523.60 (226,523.60–226,528.70) | -879.1 (-0.4%) | fewer |
| proxy | response-1048576/1/base-open/False/True | 227,596.40 (227,585.40–245,856.10) | 226,737.90 (226,735.60–226,752.80) | -858.5 (-0.4%) | fewer |
| proxy | response-1048576/32/base-open/False/False | 218,995.30 (218,940.00–219,430.70) | 218,130.20 (217,960.90–220,362.20) | -865.1 (-0.4%) | fewer |
| proxy | response-1048576/32/base-open/False/True | 219,251.60 (219,043.80–222,962.50) | 218,260.80 (218,237.40–224,401.20) | -990.8 (-0.5%) | fewer |
| proxy | upload-1048576/1/base-open/False/False | 238,001.60 (219,838.40–238,532.50) | 235,994.00 (218,523.00–237,421.00) | -2,007.6 (-0.8%) | no |
| proxy | upload-1048576/1/base-open/False/True | 217,980.70 (217,846.30–218,376.80) | 217,825.60 (217,766.10–217,882.30) | -155.1 (-0.1%) | fewer |
| proxy | upload-1048576/32/base-open/False/False | 239,054.00 (233,573.30–240,246.20) | 240,363.80 (240,127.80–243,398.90) | +1,309.8 (+0.5%) | more |
| proxy | upload-1048576/32/base-open/False/True | 224,387.30 (220,468.10–225,305.30) | 220,709.40 (219,332.50–221,526.40) | -3,677.9 (-1.6%) | no |
| proxy | upload-chunked-1048576/1/base-open/False/False | 459,979.80 (459,449.60–460,360.80) | 458,291.30 (457,958.70–458,324.30) | -1,688.5 (-0.4%) | fewer |
| proxy | upload-chunked-1048576/1/base-open/False/True | 422,721.70 (422,683.70–422,977.70) | 421,974.00 (421,176.50–422,059.00) | -747.7 (-0.2%) | fewer |
| proxy | upload-chunked-1048576/32/base-open/False/False | 485,674.90 (472,077.70–487,256.90) | 477,165.10 (474,327.70–490,483.30) | -8,509.8 (-1.8%) | no |
| proxy | upload-chunked-1048576/32/base-open/False/True | 448,088.00 (443,209.90–452,237.40) | 447,831.20 (447,445.10–449,828.60) | -256.8 (-0.1%) | no |

Proxy, step 3's pooled against its heap instructions:

| case | heap | pooled | difference |
| --- | --- | --- | --- |
| both-65536/1/base-open/False | 63,126.70 (63,125.10–63,127.50) | 62,554.20 (62,551.00–62,576.70) | -572.5 |
| both-65536/32/base-open/False | 51,716.60 (51,479.50–51,795.90) | 51,365.50 (51,343.00–51,517.60) | -351.1 |
| hello/1/base-open/False | 34,564.10 (34,563.90–34,564.20) | 34,781.10 (34,780.90–34,781.20) | +217.0 |
| hello/32/base-open/False | 25,650.50 (25,650.00–25,661.90) | 25,864.90 (25,862.90–25,875.20) | +214.4 |
| response-1048576/1/base-open/False | 226,523.60 (226,523.60–226,528.70) | 226,737.90 (226,735.60–226,752.80) | +214.3 |
| response-1048576/32/base-open/False | 218,130.20 (217,960.90–220,362.20) | 218,260.80 (218,237.40–224,401.20) | +130.6 |
| upload-1048576/1/base-open/False | 235,994.00 (218,523.00–237,421.00) | 217,825.60 (217,766.10–217,882.30) | -18,168.4 |
| upload-1048576/32/base-open/False | 240,363.80 (240,127.80–243,398.90) | 220,709.40 (219,332.50–221,526.40) | -19,654.4 |
| upload-chunked-1048576/1/base-open/False | 458,291.30 (457,958.70–458,324.30) | 421,974.00 (421,176.50–422,059.00) | -36,317.3 |
| upload-chunked-1048576/32/base-open/False | 477,165.10 (474,327.70–490,483.30) | 447,831.20 (447,445.10–449,828.60) | -29,333.9 |

## Client benchmark (run.py, five invocations a build)

### default

| transport | connections | path | main responses/s | step 3 | | main CPU µs/response | step 3 | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tcp | 1 | base-call | 43,770.50 (42,562.78–44,256.89) | 44,258.87 (43,284.31–44,721.30) | +1.1%, overlap | 15.00 (14.85–15.54) | 14.87 (14.59–14.94) | -0.9%, overlap |
| tcp | 1 | base-call-spawned | 43,921.61 (43,281.37–44,392.66) | 44,194.98 (43,571.30–44,953.62) | +0.6%, overlap | 15.02 (14.72–15.50) | 14.93 (14.47–15.11) | -0.5%, overlap |
| tcp | 1 | base-connection | 55,362.77 (54,701.41–55,755.52) | 54,039.22 (53,201.61–54,921.98) | -2.4%, overlap | 9.03 (9.00–9.26) | 9.39 (9.13–9.60) | +4.1%, overlap |
| tcp | 1 | base-open | 44,524.14 (44,040.11–44,727.11) | 44,261.32 (43,238.82–44,638.42) | -0.6%, overlap | 14.96 (14.82–15.26) | 15.18 (14.77–15.40) | +1.5%, overlap |
| tcp | 1 | base-open-spawned | 44,426.56 (43,977.88–45,625.78) | 43,608.72 (43,452.68–43,841.45) | -1.8%, apart, worse | 14.85 (14.55–15.51) | 15.15 (15.04–15.24) | +2.0%, overlap |
| tcp | 32 | base-call | 88,583.44 (84,413.68–95,465.91) | 92,921.86 (88,395.32–96,600.58) | +4.9%, overlap | 9.17 (8.70–9.69) | 8.84 (8.60–9.07) | -3.7%, overlap |
| tcp | 32 | base-call-spawned | 91,523.61 (86,407.49–96,722.70) | 95,012.61 (92,144.37–96,345.39) | +3.8%, overlap | 8.93 (8.59–9.33) | 8.74 (8.61–8.86) | -2.2%, overlap |
| tcp | 32 | base-connection | 174,784.28 (173,874.93–184,203.00) | 175,560.46 (173,014.04–179,027.19) | +0.4%, overlap | 4.36 (4.15–4.41) | 4.34 (4.28–4.40) | -0.5%, overlap |
| tcp | 32 | base-open | 93,700.21 (87,165.34–96,203.00) | 90,532.37 (87,531.54–96,450.99) | -3.4%, overlap | 8.75 (8.67–9.30) | 9.01 (8.64–9.36) | +2.9%, overlap |
| tcp | 32 | base-open-spawned | 90,172.26 (85,519.86–95,521.26) | 92,461.06 (89,701.69–94,239.97) | +2.5%, overlap | 9.07 (8.74–9.36) | 8.90 (8.80–9.08) | -2.0%, overlap |
| tls | 1 | base-call | 35,408.38 (34,660.77–35,848.33) | 35,692.90 (35,116.09–35,756.65) | +0.8%, overlap | 18.54 (18.18–18.96) | 18.53 (18.41–18.82) | -0.1%, overlap |
| tls | 1 | base-call-spawned | 35,465.48 (35,028.31–35,698.72) | 35,944.72 (35,858.42–36,055.54) | +1.4%, apart, better | 18.38 (18.29–18.64) | 18.45 (18.24–18.65) | +0.4%, overlap |
| tls | 1 | base-connection | 42,733.53 (42,225.21–43,214.65) | 42,661.88 (42,232.48–42,917.98) | -0.2%, overlap | 12.50 (12.41–12.78) | 12.88 (12.79–13.16) | +3.0%, apart, worse |
| tls | 1 | base-open | 35,542.68 (34,982.31–35,851.00) | 36,147.56 (35,322.50–36,444.30) | +1.7%, overlap | 18.74 (18.42–19.09) | 18.49 (18.32–18.82) | -1.3%, overlap |
| tls | 1 | base-open-spawned | 35,671.80 (35,367.81–35,831.50) | 35,850.31 (35,500.19–36,457.63) | +0.5%, overlap | 18.44 (18.35–18.94) | 18.68 (18.26–18.98) | +1.3%, overlap |
| tls | 32 | base-call | 70,658.84 (67,442.59–71,346.57) | 69,916.71 (68,911.21–70,411.47) | -1.1%, overlap | 11.81 (11.63–12.34) | 11.82 (11.64–12.00) | +0.1%, overlap |
| tls | 32 | base-call-spawned | 70,105.58 (68,874.95–71,724.95) | 70,721.56 (69,557.80–71,288.11) | +0.9%, overlap | 11.83 (11.66–12.07) | 11.65 (11.53–11.83) | -1.5%, overlap |
| tls | 32 | base-connection | 118,904.82 (115,084.72–122,274.62) | 118,990.19 (113,413.16–121,360.08) | +0.1%, overlap | 6.78 (6.51–7.01) | 6.84 (6.70–7.14) | +1.0%, overlap |
| tls | 32 | base-open | 69,719.53 (69,356.71–71,561.12) | 69,650.09 (68,146.28–71,184.62) | -0.1%, overlap | 11.88 (11.73–11.97) | 11.91 (11.75–12.17) | +0.3%, overlap |
| tls | 32 | base-open-spawned | 70,229.58 (68,437.09–71,582.17) | 70,290.69 (69,967.48–74,006.15) | +0.1%, overlap | 11.89 (11.60–12.09) | 11.69 (11.51–11.93) | -1.7%, overlap |

### aligned

| transport | connections | path | main responses/s | step 3 | | main CPU µs/response | step 3 | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tcp | 1 | base-call | 44,732.88 (43,600.81–45,441.14) | 43,776.42 (42,775.44–43,932.19) | -2.1%, overlap | 14.68 (14.46–14.87) | 14.88 (14.69–15.11) | +1.4%, overlap |
| tcp | 1 | base-call-spawned | 44,422.23 (43,366.59–44,695.21) | 44,101.50 (43,007.34–44,692.12) | -0.7%, overlap | 14.89 (14.53–14.96) | 15.02 (14.51–15.14) | +0.8%, overlap |
| tcp | 1 | base-connection | 53,805.94 (52,798.46–55,194.87) | 54,171.00 (53,780.10–54,691.93) | +0.7%, overlap | 9.44 (9.34–9.60) | 9.25 (9.13–9.41) | -2.0%, overlap |
| tcp | 1 | base-open | 44,756.56 (43,653.85–45,378.49) | 43,977.70 (43,533.70–45,129.72) | -1.7%, overlap | 14.76 (14.67–15.24) | 15.14 (14.94–15.52) | +2.5%, overlap |
| tcp | 1 | base-open-spawned | 44,634.38 (43,911.57–45,681.09) | 44,458.82 (43,932.52–45,270.45) | -0.4%, overlap | 14.61 (14.51–15.13) | 15.01 (14.83–15.48) | +2.8%, overlap |
| tcp | 32 | base-call | 95,050.90 (94,281.41–97,315.80) | 92,444.68 (86,496.06–95,603.89) | -2.7%, overlap | 8.57 (8.36–8.68) | 8.77 (8.73–9.26) | +2.3%, apart, worse |
| tcp | 32 | base-call-spawned | 91,955.04 (87,794.81–98,572.25) | 91,328.08 (89,027.41–97,187.89) | -0.7%, overlap | 8.87 (8.37–9.26) | 8.88 (8.55–8.99) | +0.1%, overlap |
| tcp | 32 | base-connection | 173,022.91 (166,544.98–175,336.64) | 175,997.97 (168,300.72–177,164.61) | +1.7%, overlap | 4.40 (4.38–4.61) | 4.33 (4.28–4.54) | -1.6%, overlap |
| tcp | 32 | base-open | 95,669.34 (93,096.07–96,922.62) | 90,545.58 (88,701.15–94,111.45) | -5.4%, overlap | 8.57 (8.56–8.65) | 9.06 (8.78–9.14) | +5.6%, apart, worse |
| tcp | 32 | base-open-spawned | 93,570.16 (88,946.82–95,797.68) | 90,219.00 (86,221.85–96,414.32) | -3.6%, overlap | 8.60 (8.57–9.04) | 8.99 (8.64–9.36) | +4.5%, overlap |
| tls | 1 | base-call | 35,655.35 (35,476.21–35,953.76) | 35,862.75 (35,445.90–36,047.85) | +0.6%, overlap | 18.28 (18.00–18.46) | 18.29 (18.27–18.73) | +0.1%, overlap |
| tls | 1 | base-call-spawned | 35,694.43 (35,300.30–35,905.79) | 35,792.80 (35,142.66–36,172.54) | +0.3%, overlap | 18.29 (17.92–18.49) | 18.45 (18.19–18.74) | +0.9%, overlap |
| tls | 1 | base-connection | 42,004.88 (41,281.51–42,804.81) | 43,347.88 (42,758.49–43,638.43) | +3.2%, overlap | 13.06 (12.77–13.19) | 12.37 (12.15–12.54) | -5.3%, apart, better |
| tls | 1 | base-open | 35,625.81 (35,107.39–36,071.63) | 35,580.32 (35,334.42–35,928.37) | -0.1%, overlap | 18.66 (18.31–19.01) | 18.93 (18.31–19.06) | +1.4%, overlap |
| tls | 1 | base-open-spawned | 36,095.65 (35,376.15–36,334.70) | 35,649.87 (35,379.23–35,894.81) | -1.2%, overlap | 18.31 (18.11–19.01) | 18.66 (18.34–19.00) | +1.9%, overlap |
| tls | 32 | base-call | 70,851.65 (69,771.01–71,587.25) | 70,887.29 (68,418.54–73,766.77) | +0.1%, overlap | 11.66 (11.48–11.96) | 11.64 (11.38–12.14) | -0.1%, overlap |
| tls | 32 | base-call-spawned | 70,645.81 (69,563.02–73,880.36) | 69,704.47 (67,952.16–71,549.54) | -1.3%, overlap | 11.77 (11.30–12.00) | 11.85 (11.62–12.16) | +0.7%, overlap |
| tls | 32 | base-connection | 117,434.22 (110,836.47–119,874.37) | 118,579.18 (116,100.35–120,478.04) | +1.0%, overlap | 6.88 (6.67–7.27) | 6.82 (6.79–6.94) | -0.8%, overlap |
| tls | 32 | base-open | 69,141.98 (67,642.58–70,846.54) | 68,906.65 (65,702.15–70,185.13) | -0.3%, overlap | 12.03 (11.61–12.22) | 11.96 (11.90–12.75) | -0.5%, overlap |
| tls | 32 | base-open-spawned | 68,518.35 (65,996.46–71,060.19) | 67,894.40 (67,212.34–70,882.71) | -0.9%, overlap | 12.07 (11.71–12.73) | 12.29 (11.71–12.61) | +1.8%, overlap |

## Proxy (run.py, proxy against before-proxy, five repeats)

### default

| storage | case | connections | main CPU µs/request | step 3 | difference | ranges |
| --- | --- | --- | --- | --- | --- | --- |
| heap | both-65536 | 1 | 81.53 (81.44–83.81) | 83.66 (81.77–84.85) | +2.6% | overlap |
| heap | both-65536 | 32 | 73.61 (72.93–74.18) | 72.44 (71.76–73.13) | -1.6% | overlap |
| heap | hello | 1 | 26.45 (26.16–28.69) | 27.36 (26.25–28.20) | +3.4% | overlap |
| heap | hello | 32 | 14.49 (14.26–14.65) | 14.70 (14.27–14.95) | +1.5% | overlap |
| heap | response-1048576 | 1 | 381.49 (379.20–393.87) | 387.90 (378.03–394.79) | +1.7% | overlap |
| heap | response-1048576 | 32 | 422.66 (419.81–428.71) | 424.95 (421.22–428.80) | +0.5% | overlap |
| heap | upload-1048576 | 1 | 445.92 (441.65–451.61) | 444.96 (438.13–446.77) | -0.2% | overlap |
| heap | upload-1048576 | 32 | 484.88 (474.34–490.73) | 469.59 (464.49–476.04) | -3.2% | overlap |
| heap | upload-chunked-1048576 | 1 | 668.00 (661.94–673.43) | 667.02 (659.15–679.40) | -0.1% | overlap |
| heap | upload-chunked-1048576 | 32 | 696.26 (694.58–710.18) | 696.56 (684.32–710.83) | +0.0% | overlap |
| pooled | both-65536 | 1 | 82.56 (81.43–83.00) | 83.56 (82.35–84.06) | +1.2% | overlap |
| pooled | both-65536 | 32 | 73.96 (73.34–74.11) | 72.94 (72.65–73.04) | -1.4% | apart, better |
| pooled | hello | 1 | 26.58 (26.24–26.85) | 27.27 (26.53–27.37) | +2.6% | overlap |
| pooled | hello | 32 | 14.52 (14.40–14.98) | 14.37 (14.07–14.92) | -1.0% | overlap |
| pooled | response-1048576 | 1 | 386.31 (378.49–398.64) | 383.15 (380.61–388.88) | -0.8% | overlap |
| pooled | response-1048576 | 32 | 419.75 (417.00–427.95) | 422.28 (420.95–425.58) | +0.6% | overlap |
| pooled | upload-1048576 | 1 | 440.63 (433.72–455.19) | 443.17 (439.71–444.45) | +0.6% | overlap |
| pooled | upload-1048576 | 32 | 472.92 (465.35–489.03) | 467.22 (464.14–481.06) | -1.2% | overlap |
| pooled | upload-chunked-1048576 | 1 | 663.93 (658.13–674.61) | 669.42 (659.58–679.98) | +0.8% | overlap |
| pooled | upload-chunked-1048576 | 32 | 696.22 (689.30–699.35) | 698.07 (694.06–704.98) | +0.3% | overlap |

### aligned

| storage | case | connections | main CPU µs/request | step 3 | difference | ranges |
| --- | --- | --- | --- | --- | --- | --- |
| heap | both-65536 | 1 | 81.92 (81.56–83.86) | 83.41 (82.96–84.47) | +1.8% | overlap |
| heap | both-65536 | 32 | 73.00 (72.14–73.57) | 71.67 (71.49–72.47) | -1.8% | overlap |
| heap | hello | 1 | 26.19 (25.89–26.43) | 26.59 (25.98–27.02) | +1.5% | overlap |
| heap | hello | 32 | 13.72 (13.62–14.46) | 14.02 (13.85–14.47) | +2.2% | overlap |
| heap | response-1048576 | 1 | 384.98 (380.44–393.75) | 382.51 (381.01–398.30) | -0.6% | overlap |
| heap | response-1048576 | 32 | 419.37 (418.82–431.16) | 421.88 (416.15–428.27) | +0.6% | overlap |
| heap | upload-1048576 | 1 | 441.85 (436.91–447.59) | 437.96 (437.30–449.18) | -0.9% | overlap |
| heap | upload-1048576 | 32 | 476.86 (468.60–485.87) | 478.55 (469.69–494.07) | +0.4% | overlap |
| heap | upload-chunked-1048576 | 1 | 671.21 (654.20–678.45) | 671.04 (659.93–680.31) | -0.0% | overlap |
| heap | upload-chunked-1048576 | 32 | 694.90 (689.13–708.12) | 694.91 (686.74–697.24) | +0.0% | overlap |
| pooled | both-65536 | 1 | 81.80 (81.42–82.32) | 81.83 (81.42–83.18) | +0.0% | overlap |
| pooled | both-65536 | 32 | 73.00 (72.65–73.98) | 73.37 (72.34–74.09) | +0.5% | overlap |
| pooled | hello | 1 | 26.26 (26.11–27.31) | 27.04 (26.40–27.19) | +3.0% | overlap |
| pooled | hello | 32 | 13.77 (13.69–14.32) | 14.36 (13.97–14.73) | +4.3% | overlap |
| pooled | response-1048576 | 1 | 382.76 (378.91–390.11) | 393.55 (385.19–397.69) | +2.8% | overlap |
| pooled | response-1048576 | 32 | 424.32 (420.00–428.54) | 421.29 (416.83–425.20) | -0.7% | overlap |
| pooled | upload-1048576 | 1 | 443.39 (439.73–451.17) | 440.75 (439.84–442.05) | -0.6% | overlap |
| pooled | upload-1048576 | 32 | 478.49 (466.11–503.88) | 469.47 (469.13–484.24) | -1.9% | overlap |
| pooled | upload-chunked-1048576 | 1 | 653.73 (648.08–659.35) | 661.25 (654.44–670.72) | +1.1% | overlap |
| pooled | upload-chunked-1048576 | 32 | 696.87 (693.05–704.67) | 689.66 (686.02–700.36) | -1.0% | overlap |

## In process (five alternating rounds on CPU 3; instructions a unit counted once)

Cases apart and slower in both build kinds: 125: fanout adopted/1048576/1, fanout adopted/1048576/16, fanout adopted/1048576/256, fanout adopted/125/256, fanout adopted/16/1, fanout adopted/16/256, fanout adopted/16384/1, fanout adopted/16384/16, fanout adopted/16384/256, fanout adopted/2049/1, fanout adopted/2049/16, fanout adopted/2049/256, fanout adopted/2050/1, fanout adopted/2050/256, fanout adopted/65536/1, fanout adopted/65536/16, fanout adopted/65536/256, fanout assembled/1048576/1, fanout assembled/1048576/16, fanout assembled/1048576/256, fanout assembled/125/1, fanout assembled/125/256, fanout assembled/16/16, fanout assembled/16/256, fanout assembled/16384/1, fanout assembled/16384/16, fanout assembled/16384/256, fanout assembled/2049/1, fanout assembled/2049/16, fanout assembled/2049/256, fanout assembled/2050/1, fanout assembled/2050/16, fanout assembled/2050/256, fanout assembled/65536/1, fanout assembled/65536/16, fanout assembled/65536/256, fanout built/1048576/1, fanout built/1048576/256, fanout built/125/1, fanout built/125/16, fanout built/125/256, fanout built/16/1, fanout built/16/256, fanout built/16384/1, fanout built/16384/16, fanout built/16384/256, fanout built/2049/1, fanout built/2049/16, fanout built/2049/256, fanout built/2050/1, fanout built/2050/16, fanout built/2050/256, fanout built/65536/1, fanout built/65536/16, fanout built/65536/256, fanout copy/125/1, fanout copy/125/16, fanout copy/125/256, fanout copy/16/1, fanout copy/16/16, fanout copy/16/256, fanout copy/2049/256, fanout copy/2050/256, fanout direct/125/256, fanout direct/16/256, fanout direct/2049/256, fanout direct/2050/256, fanout shared/1048576/1, fanout shared/1048576/16, fanout shared/1048576/256, fanout shared/125/256, fanout shared/16/256, fanout shared/16384/1, fanout shared/16384/16, fanout shared/16384/256, fanout shared/2049/1, fanout shared/2049/16, fanout shared/2049/256, fanout shared/2050/1, fanout shared/2050/16, fanout shared/2050/256, fanout shared/65536/1, fanout shared/65536/16, fanout shared/65536/256, fanout-http1 adopted/1048576/16, fanout-http1 adopted/1048576/256, fanout-http1 adopted/16384/1, fanout-http1 adopted/16384/256, fanout-http1 adopted/2049/1, fanout-http1 adopted/2049/16, fanout-http1 adopted/2049/256, fanout-http1 assembled/1048576/16, fanout-http1 assembled/16384/256, fanout-http1 assembled/2049/16, fanout-http1 assembled/2050/16, fanout-http1 assembled/2050/256, fanout-http1 assembled/65536/256, fanout-http1 built/16384/1, fanout-http1 built/16384/16, fanout-http1 built/16384/256, fanout-http1 built/2049/16, fanout-http1 built/2049/256, fanout-http1 built/2050/256, fanout-http1 built/65536/16, fanout-http1 shared/16384/256, fanout-http1 shared/2049/256, fanout-http1 shared/2050/16, fanout-http1 shared/2050/256, fanout-http1 shared/65536/16, fanout-http1 shared/65536/256, fanout-http1-chunked adopted/1048576/16, fanout-http1-chunked adopted/2049/256, fanout-http1-chunked adopted/65536/256, fanout-http1-chunked assembled/1048576/256, fanout-http1-chunked assembled/16384/256, fanout-http1-chunked assembled/65536/256, fanout-http1-chunked built/2049/256, fanout-http1-chunked built/2050/256, fanout-http1-chunked shared/16384/256, fanout-http1-chunked shared/2049/256, fanout-http1-chunked shared/2050/16, fanout-http1-chunked shared/2050/256, fanout-http1-chunked shared/65536/256, session-batch0-read4096 binary/16384, session-batch1 text-mixed/16

### default: cases with more instructions a unit than main (73)

| family | case | main | step 3 | difference |
| --- | --- | --- | --- | --- |
| bodies-pooled | channel-16384/16384 | 11,077,314.43 | 11,123,508.33 | +46,193.90 (+0.42%) |
| bodies-heap | forward-chunked-8k/0 | 17,819,389.18 | 17,860,263.08 | +40,873.90 (+0.23%) |
| bodies-pooled | forward-chunked-8k/0 | 17,819,401.16 | 17,860,238.42 | +40,837.26 (+0.23%) |
| bodies-pooled | channel-8192/8192 | 23,341,505.53 | 23,358,989.39 | +17,483.86 (+0.07%) |
| bodies-pooled | forward-chunked/0 | 6,747,963.20 | 6,760,149.64 | +12,186.44 (+0.18%) |
| bodies-heap | forward-chunked/0 | 6,747,975.41 | 6,760,155.82 | +12,180.41 (+0.18%) |
| bodies-pooled | forward-length/0 | 4,717,237.03 | 4,725,330.97 | +8,093.94 (+0.17%) |
| bodies-heap | forward-length/0 | 4,717,233.84 | 4,725,318.24 | +8,084.40 (+0.17%) |
| bodies-pooled | small-length-kept/1024 | 3,987.21 | 4,055.01 | +67.80 (+1.70%) |
| bodies-pooled | small-chunked-kept/1024 | 5,162.00 | 5,220.63 | +58.63 (+1.14%) |
| bodies-pooled | small-chunked-each/1024 | 7,268.97 | 7,319.68 | +50.71 (+0.70%) |
| bodies-pooled | small-length-each/1024 | 6,130.41 | 6,178.15 | +47.74 (+0.78%) |
| fanout | shared/1048576/256 | 283.27 | 306.27 | +23.00 (+8.12%) |
| fanout | assembled/16384/256 | 279.29 | 302.29 | +23.00 (+8.24%) |
| fanout | built/16384/256 | 284.29 | 307.29 | +23.00 (+8.09%) |
| fanout | adopted/16384/256 | 279.29 | 302.29 | +23.00 (+8.24%) |
| fanout | shared/2049/256 | 279.26 | 302.25 | +22.99 (+8.23%) |
| fanout | shared/2050/256 | 279.26 | 302.25 | +22.99 (+8.23%) |
| fanout | shared/16384/256 | 279.32 | 302.31 | +22.99 (+8.23%) |
| fanout | shared/65536/256 | 282.51 | 305.50 | +22.99 (+8.14%) |
| fanout | assembled/2049/256 | 279.24 | 302.23 | +22.99 (+8.23%) |
| fanout | assembled/2050/256 | 279.24 | 302.23 | +22.99 (+8.23%) |
| fanout | assembled/65536/256 | 282.49 | 305.48 | +22.99 (+8.14%) |
| fanout | assembled/1048576/256 | 283.25 | 306.24 | +22.99 (+8.12%) |
| fanout | built/2049/256 | 284.24 | 307.23 | +22.99 (+8.09%) |
| fanout | built/2050/256 | 284.24 | 307.23 | +22.99 (+8.09%) |
| fanout | built/65536/256 | 287.49 | 310.48 | +22.99 (+8.00%) |
| fanout | built/1048576/256 | 288.25 | 311.24 | +22.99 (+7.98%) |
| fanout | adopted/2049/256 | 279.24 | 302.23 | +22.99 (+8.23%) |
| fanout | adopted/2050/256 | 279.24 | 302.23 | +22.99 (+8.23%) |
| fanout | adopted/65536/256 | 282.49 | 305.48 | +22.99 (+8.14%) |
| fanout | adopted/1048576/256 | 283.25 | 306.24 | +22.99 (+8.12%) |
| fanout | shared/2049/16 | 283.07 | 305.95 | +22.88 (+8.08%) |
| fanout | shared/2050/16 | 283.07 | 305.95 | +22.88 (+8.08%) |
| fanout | shared/1048576/16 | 290.14 | 313.02 | +22.88 (+7.89%) |
| fanout | assembled/16384/16 | 282.75 | 305.63 | +22.88 (+8.09%) |
| fanout | assembled/65536/16 | 285.94 | 308.82 | +22.88 (+8.00%) |
| fanout | built/16384/16 | 287.75 | 310.63 | +22.88 (+7.95%) |
| fanout | built/65536/16 | 290.94 | 313.82 | +22.88 (+7.86%) |
| fanout | adopted/16384/16 | 282.75 | 305.63 | +22.88 (+8.09%) |
| fanout | adopted/65536/16 | 285.94 | 308.82 | +22.88 (+8.00%) |
| fanout | shared/16384/16 | 283.13 | 306.00 | +22.87 (+8.08%) |
| fanout | shared/65536/16 | 286.32 | 309.19 | +22.87 (+7.99%) |
| fanout | assembled/2049/16 | 282.70 | 305.57 | +22.87 (+8.09%) |
| fanout | assembled/2050/16 | 282.70 | 305.57 | +22.87 (+8.09%) |
| fanout | assembled/1048576/16 | 289.77 | 312.64 | +22.87 (+7.89%) |
| fanout | built/2049/16 | 287.70 | 310.57 | +22.87 (+7.95%) |
| fanout | built/2050/16 | 287.70 | 310.57 | +22.87 (+7.95%) |
| fanout | built/1048576/16 | 294.77 | 317.64 | +22.87 (+7.76%) |
| fanout | adopted/2049/16 | 282.70 | 305.57 | +22.87 (+8.09%) |
| fanout | adopted/2050/16 | 282.70 | 305.57 | +22.87 (+8.09%) |
| fanout | adopted/1048576/16 | 289.77 | 312.64 | +22.87 (+7.89%) |
| fanout | shared/2049/1 | 344.01 | 365.01 | +21.00 (+6.10%) |
| fanout | shared/2050/1 | 344.01 | 365.01 | +21.00 (+6.10%) |
| fanout | shared/16384/1 | 344.06 | 365.06 | +21.00 (+6.10%) |
| fanout | shared/65536/1 | 347.25 | 368.25 | +21.00 (+6.05%) |
| fanout | shared/1048576/1 | 351.08 | 372.08 | +21.00 (+5.98%) |
| fanout | assembled/2049/1 | 338.01 | 359.01 | +21.00 (+6.21%) |
| fanout | assembled/2050/1 | 338.01 | 359.01 | +21.00 (+6.21%) |
| fanout | assembled/16384/1 | 338.06 | 359.06 | +21.00 (+6.21%) |
| fanout | assembled/65536/1 | 341.25 | 362.25 | +21.00 (+6.15%) |
| fanout | assembled/1048576/1 | 345.08 | 366.08 | +21.00 (+6.09%) |
| fanout | built/2049/1 | 343.01 | 364.01 | +21.00 (+6.12%) |
| fanout | built/2050/1 | 343.01 | 364.01 | +21.00 (+6.12%) |
| fanout | built/16384/1 | 343.06 | 364.06 | +21.00 (+6.12%) |
| fanout | built/65536/1 | 346.25 | 367.25 | +21.00 (+6.06%) |
| fanout | built/1048576/1 | 350.08 | 371.08 | +21.00 (+6.00%) |
| fanout | adopted/2049/1 | 338.01 | 359.01 | +21.00 (+6.21%) |
| fanout | adopted/2050/1 | 338.01 | 359.01 | +21.00 (+6.21%) |
| fanout | adopted/16384/1 | 338.06 | 359.06 | +21.00 (+6.21%) |
| fanout | adopted/65536/1 | 341.25 | 362.25 | +21.00 (+6.15%) |
| fanout | adopted/1048576/1 | 345.08 | 366.08 | +21.00 (+6.09%) |
| session-batch0 | text-kept/1024 | 1,018.98 | 1,019.75 | +0.77 (+0.08%) |

### aligned: cases with more instructions a unit than main (73)

| family | case | main | step 3 | difference |
| --- | --- | --- | --- | --- |
| bodies-pooled | forward-chunked-8k/0 | 18,036,712.38 | 18,106,259.72 | +69,547.34 (+0.39%) |
| bodies-heap | forward-chunked-8k/0 | 18,036,705.98 | 18,106,218.83 | +69,512.85 (+0.39%) |
| bodies-pooled | channel-16384/16384 | 11,316,942.75 | 11,379,454.71 | +62,511.96 (+0.55%) |
| bodies-pooled | channel-8192/8192 | 23,736,825.57 | 23,782,969.98 | +46,144.41 (+0.19%) |
| bodies-pooled | forward-chunked/0 | 6,864,350.87 | 6,893,947.33 | +29,596.46 (+0.43%) |
| bodies-heap | forward-chunked/0 | 6,864,371.25 | 6,893,965.28 | +29,594.03 (+0.43%) |
| bodies-pooled | forward-length/0 | 4,786,983.47 | 4,815,566.94 | +28,583.47 (+0.60%) |
| bodies-heap | forward-length/0 | 4,786,978.29 | 4,815,548.71 | +28,570.42 (+0.60%) |
| bodies-pooled | small-chunked-kept/1024 | 5,248.54 | 5,317.11 | +68.57 (+1.31%) |
| bodies-pooled | small-chunked-each/1024 | 7,389.38 | 7,454.68 | +65.30 (+0.88%) |
| bodies-pooled | small-length-kept/1024 | 4,099.65 | 4,149.37 | +49.72 (+1.21%) |
| bodies-pooled | small-length-each/1024 | 6,242.54 | 6,274.54 | +32.00 (+0.51%) |
| fanout | shared/2049/256 | 288.27 | 310.26 | +21.99 (+7.63%) |
| fanout | shared/2050/256 | 288.27 | 310.26 | +21.99 (+7.63%) |
| fanout | shared/16384/256 | 288.33 | 310.32 | +21.99 (+7.63%) |
| fanout | shared/65536/256 | 292.52 | 314.51 | +21.99 (+7.52%) |
| fanout | assembled/2049/256 | 288.24 | 310.23 | +21.99 (+7.63%) |
| fanout | assembled/2050/256 | 288.24 | 310.23 | +21.99 (+7.63%) |
| fanout | assembled/16384/256 | 288.30 | 310.29 | +21.99 (+7.63%) |
| fanout | assembled/65536/256 | 292.49 | 314.48 | +21.99 (+7.52%) |
| fanout | assembled/1048576/256 | 293.26 | 315.25 | +21.99 (+7.50%) |
| fanout | built/2049/256 | 294.24 | 316.23 | +21.99 (+7.47%) |
| fanout | built/2050/256 | 294.24 | 316.23 | +21.99 (+7.47%) |
| fanout | built/16384/256 | 294.30 | 316.29 | +21.99 (+7.47%) |
| fanout | built/65536/256 | 298.49 | 320.48 | +21.99 (+7.37%) |
| fanout | built/1048576/256 | 299.26 | 321.25 | +21.99 (+7.35%) |
| fanout | adopted/2049/256 | 288.24 | 310.23 | +21.99 (+7.63%) |
| fanout | adopted/2050/256 | 288.24 | 310.23 | +21.99 (+7.63%) |
| fanout | adopted/16384/256 | 288.30 | 310.29 | +21.99 (+7.63%) |
| fanout | adopted/65536/256 | 292.49 | 314.48 | +21.99 (+7.52%) |
| fanout | adopted/1048576/256 | 293.26 | 315.25 | +21.99 (+7.50%) |
| fanout | shared/1048576/256 | 293.29 | 315.27 | +21.98 (+7.49%) |
| fanout | shared/16384/16 | 292.25 | 314.13 | +21.88 (+7.49%) |
| fanout | shared/65536/16 | 296.44 | 318.32 | +21.88 (+7.38%) |
| fanout | assembled/16384/16 | 291.81 | 313.69 | +21.88 (+7.50%) |
| fanout | built/16384/16 | 297.81 | 319.69 | +21.88 (+7.35%) |
| fanout | adopted/16384/16 | 291.81 | 313.69 | +21.88 (+7.50%) |
| fanout | shared/2049/16 | 292.20 | 314.07 | +21.87 (+7.48%) |
| fanout | shared/2050/16 | 292.20 | 314.07 | +21.87 (+7.48%) |
| fanout | assembled/2049/16 | 291.76 | 313.63 | +21.87 (+7.50%) |
| fanout | assembled/2050/16 | 291.76 | 313.63 | +21.87 (+7.50%) |
| fanout | assembled/65536/16 | 296.01 | 317.88 | +21.87 (+7.39%) |
| fanout | built/2049/16 | 297.76 | 319.63 | +21.87 (+7.34%) |
| fanout | built/2050/16 | 297.76 | 319.63 | +21.87 (+7.34%) |
| fanout | built/65536/16 | 302.01 | 323.88 | +21.87 (+7.24%) |
| fanout | adopted/2049/16 | 291.76 | 313.63 | +21.87 (+7.50%) |
| fanout | adopted/2050/16 | 291.76 | 313.63 | +21.87 (+7.50%) |
| fanout | adopted/65536/16 | 296.01 | 317.88 | +21.87 (+7.39%) |
| fanout | shared/1048576/16 | 300.28 | 322.14 | +21.86 (+7.28%) |
| fanout | assembled/1048576/16 | 299.84 | 321.70 | +21.86 (+7.29%) |
| fanout | built/1048576/16 | 305.84 | 327.70 | +21.86 (+7.15%) |
| fanout | adopted/1048576/16 | 299.84 | 321.70 | +21.86 (+7.29%) |
| fanout | shared/2049/1 | 355.01 | 375.01 | +20.00 (+5.63%) |
| fanout | shared/2050/1 | 355.01 | 375.01 | +20.00 (+5.63%) |
| fanout | shared/16384/1 | 355.06 | 375.06 | +20.00 (+5.63%) |
| fanout | assembled/2049/1 | 348.01 | 368.01 | +20.00 (+5.75%) |
| fanout | assembled/2050/1 | 348.01 | 368.01 | +20.00 (+5.75%) |
| fanout | assembled/16384/1 | 348.06 | 368.06 | +20.00 (+5.75%) |
| fanout | built/2049/1 | 354.01 | 374.01 | +20.00 (+5.65%) |
| fanout | built/2050/1 | 354.01 | 374.01 | +20.00 (+5.65%) |
| fanout | built/16384/1 | 354.06 | 374.06 | +20.00 (+5.65%) |
| fanout | adopted/2049/1 | 348.01 | 368.01 | +20.00 (+5.75%) |
| fanout | adopted/2050/1 | 348.01 | 368.01 | +20.00 (+5.75%) |
| fanout | adopted/16384/1 | 348.06 | 368.06 | +20.00 (+5.75%) |
| fanout | shared/65536/1 | 359.26 | 379.25 | +19.99 (+5.56%) |
| fanout | shared/1048576/1 | 363.09 | 383.08 | +19.99 (+5.51%) |
| fanout | assembled/65536/1 | 352.26 | 372.25 | +19.99 (+5.67%) |
| fanout | assembled/1048576/1 | 356.09 | 376.08 | +19.99 (+5.61%) |
| fanout | built/65536/1 | 358.26 | 378.25 | +19.99 (+5.58%) |
| fanout | built/1048576/1 | 362.09 | 382.08 | +19.99 (+5.52%) |
| fanout | adopted/65536/1 | 352.26 | 372.25 | +19.99 (+5.67%) |
| fanout | adopted/1048576/1 | 356.09 | 376.08 | +19.99 (+5.61%) |
| session-batch1 | text/16 | 131.30 | 133.15 | +1.85 (+1.41%) |

### default: every case

| family | case | main ns | step 3 ns | difference | ranges | main instructions | step 3 | difference |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| bodies-heap | channel-1024/1024 | 16,308,924.76 (16,173,481.15–16,475,019.66) | 16,203,327.55 (16,158,445.24–16,270,414.50) | -0.6% | overlap | 109,361,691.22 | 107,321,796.95 | -2,039,894.27 |
| bodies-heap | channel-16384/16384 | 4,672,985.15 (4,607,537.53–4,724,660.33) | 4,637,668.17 (4,587,974.92–4,751,353.11) | -0.8% | overlap | 11,756,525.92 | 11,393,000.35 | -363,525.57 |
| bodies-heap | channel-4096/4096 | 7,309,698.10 (7,096,346.38–7,350,261.98) | 7,180,080.95 (7,107,128.38–7,289,690.55) | -1.8% | overlap | 44,099,317.48 | 43,831,592.64 | -267,724.84 |
| bodies-heap | channel-64/64 | 187,929,698.33 (187,218,976.83–189,689,476.67) | 188,092,003.83 (187,448,495.83–189,264,774.33) | +0.1% | overlap | 1,415,976,634.67 | 1,398,806,320.33 | -17,170,314.34 |
| bodies-heap | channel-8192/8192 | 5,582,536.02 (5,568,223.26–5,695,205.12) | 5,467,826.31 (5,421,082.05–5,493,700.82) | -2.1% | apart, better | 23,920,950.55 | 23,362,765.75 | -558,184.80 |
| bodies-heap | forward-chunked-8k/0 | 6,757,694.22 (6,598,802.30–6,801,496.86) | 6,730,812.02 (6,701,244.76–6,738,503.21) | -0.4% | overlap | 17,819,389.18 | 17,860,263.08 | +40,873.90 |
| bodies-heap | forward-chunked/0 | 5,975,904.52 (5,930,716.28–6,026,286.45) | 5,937,592.19 (5,862,798.83–5,995,849.24) | -0.6% | overlap | 6,747,975.41 | 6,760,155.82 | +12,180.41 |
| bodies-heap | forward-length/0 | 4,964,421.89 (4,889,221.21–5,087,645.21) | 4,985,362.86 (4,959,593.12–5,094,164.22) | +0.4% | overlap | 4,717,233.84 | 4,725,318.24 | +8,084.40 |
| bodies-heap | read-chunked-64k/16384 | 3,894,264.61 (3,862,288.81–3,903,137.34) | 3,882,605.55 (3,829,218.53–3,918,225.60) | -0.3% | overlap | 3,237,005.10 | 3,214,452.39 | -22,552.71 |
| bodies-heap | read-chunked-64k/65536 | 3,795,738.29 (3,732,630.32–3,888,268.05) | 3,767,714.10 (3,681,028.21–3,965,040.09) | -0.7% | overlap | 1,625,538.78 | 1,621,413.21 | -4,125.57 |
| bodies-heap | read-chunked-8k/16384 | 4,763,389.62 (4,729,838.09–4,808,856.61) | 4,741,700.77 (4,726,768.73–4,801,756.86) | -0.5% | overlap | 14,471,511.03 | 14,405,988.32 | -65,522.71 |
| bodies-heap | read-chunked-8k/65536 | 4,882,607.72 (4,850,668.42–4,995,095.01) | 4,878,873.63 (4,826,378.39–4,918,777.23) | -0.1% | overlap | 14,483,422.11 | 14,417,883.56 | -65,538.55 |
| bodies-heap | read-length/16384 | 3,444,716.45 (3,402,114.63–3,484,328.29) | 3,427,739.09 (3,402,001.73–3,466,494.93) | -0.5% | overlap | 1,868,098.08 | 1,851,687.31 | -16,410.77 |
| bodies-heap | read-length/65536 | 3,173,936.89 (3,171,613.73–3,282,016.07) | 3,191,606.40 (3,167,228.35–3,199,796.62) | +0.6% | overlap | 470,226.62 | 466,104.13 | -4,122.49 |
| bodies-heap | respond-owned/1024 | 458.83 (454.37–471.93) | 456.08 (452.13–462.66) | -0.6% | overlap | 4,398.62 | 4,317.84 | -80.78 |
| bodies-heap | respond-owned/1048576 | 450,630.41 (449,176.36–452,294.22) | 452,291.00 (449,411.51–455,169.31) | +0.4% | overlap | 5,516.10 | 5,474.69 | -41.41 |
| bodies-heap | respond-owned/16777216 | 3,113,478.38 (3,112,140.37–3,122,093.39) | 3,123,750.65 (3,114,147.60–3,135,541.18) | +0.3% | overlap | 931,851.31 | 931,833.80 | -17.51 |
| bodies-heap | respond-owned/65536 | 2,694.77 (2,677.31–2,775.42) | 2,698.07 (2,669.70–2,720.48) | +0.1% | overlap | 4,563.00 | 4,552.81 | -10.19 |
| bodies-heap | respond-shared/1024 | 418.48 (414.07–428.33) | 418.31 (408.60–437.48) | -0.0% | overlap | 4,081.63 | 4,022.61 | -59.02 |
| bodies-heap | respond-shared/1048576 | 32,804.97 (32,542.49–33,192.56) | 33,110.23 (32,507.28–33,416.66) | +0.9% | overlap | 4,711.28 | 4,691.01 | -20.27 |
| bodies-heap | respond-shared/16777216 | 808,435.54 (800,222.08–819,704.74) | 813,140.16 (797,952.44–817,742.09) | +0.6% | overlap | 13,292.77 | 13,255.31 | -37.46 |
| bodies-heap | respond-shared/65536 | 1,948.72 (1,931.59–1,966.16) | 1,907.28 (1,893.85–1,936.96) | -2.1% | overlap | 4,130.94 | 4,094.82 | -36.12 |
| bodies-heap | respond-static/1024 | 412.60 (407.34–426.43) | 415.03 (404.50–422.24) | +0.6% | overlap | 4,072.63 | 4,013.61 | -59.02 |
| bodies-heap | respond-static/1048576 | 32,914.48 (32,638.24–33,158.78) | 33,064.18 (32,672.08–33,620.71) | +0.5% | overlap | 4,695.39 | 4,670.88 | -24.51 |
| bodies-heap | respond-static/16777216 | 808,387.04 (802,642.53–824,725.50) | 808,294.55 (798,806.58–819,729.35) | -0.0% | overlap | 13,275.99 | 13,238.05 | -37.94 |
| bodies-heap | respond-static/65536 | 1,907.49 (1,895.83–1,967.83) | 1,903.94 (1,884.25–1,998.33) | -0.2% | overlap | 4,114.94 | 4,078.81 | -36.13 |
| bodies-heap | small-chunked-each/1024 | 667.72 (653.31–704.16) | 658.80 (650.70–665.55) | -1.3% | overlap | 5,475.48 | 5,414.90 | -60.58 |
| bodies-heap | small-chunked-kept/1024 | 616.03 (606.00–622.78) | 592.86 (589.40–609.36) | -3.8% | overlap | 4,937.66 | 4,937.32 | -0.34 |
| bodies-heap | small-length-each/1024 | 542.45 (531.12–546.04) | 532.75 (529.92–545.42) | -1.8% | overlap | 4,324.89 | 4,268.75 | -56.14 |
| bodies-heap | small-length-kept/1024 | 470.15 (462.39–474.76) | 470.99 (463.18–482.83) | +0.2% | overlap | 3,782.71 | 3,767.69 | -15.02 |
| bodies-pooled | channel-1024/1024 | 16,489,801.44 (16,035,345.44–16,681,082.40) | 16,311,255.16 (16,181,565.31–16,880,867.55) | -1.1% | overlap | 108,414,871.47 | 106,609,514.57 | -1,805,356.90 |
| bodies-pooled | channel-16384/16384 | 4,179,393.79 (4,153,999.06–4,365,388.64) | 4,161,467.56 (4,145,966.48–4,188,282.97) | -0.4% | overlap | 11,077,314.43 | 11,123,508.33 | +46,193.90 |
| bodies-pooled | channel-4096/4096 | 7,508,014.96 (7,314,766.02–7,673,937.73) | 7,448,963.69 (7,389,365.99–7,539,773.43) | -0.8% | overlap | 43,890,592.12 | 43,676,345.10 | -214,247.02 |
| bodies-pooled | channel-64/64 | 189,081,541.67 (187,180,814.17–189,308,114.00) | 189,004,334.17 (186,868,013.50–196,986,619.67) | -0.0% | overlap | 1,403,350,361.00 | 1,387,469,063.00 | -15,881,298.00 |
| bodies-pooled | channel-8192/8192 | 5,075,026.95 (5,068,071.42–5,112,526.29) | 5,065,340.38 (4,959,881.26–5,072,211.65) | -0.2% | overlap | 23,341,505.53 | 23,358,989.39 | +17,483.86 |
| bodies-pooled | forward-chunked-8k/0 | 6,670,457.82 (6,606,991.93–6,694,669.10) | 6,722,435.57 (6,622,811.28–6,797,202.99) | +0.8% | overlap | 17,819,401.16 | 17,860,238.42 | +40,837.26 |
| bodies-pooled | forward-chunked/0 | 5,949,456.72 (5,916,766.76–6,025,637.99) | 5,957,434.91 (5,848,353.76–6,021,001.99) | +0.1% | overlap | 6,747,963.20 | 6,760,149.64 | +12,186.44 |
| bodies-pooled | forward-length/0 | 5,057,389.22 (5,020,681.40–5,069,025.81) | 5,013,494.07 (4,993,942.12–5,070,955.33) | -0.9% | overlap | 4,717,237.03 | 4,725,330.97 | +8,093.94 |
| bodies-pooled | read-chunked-64k/16384 | 3,797,771.42 (3,790,031.06–3,834,665.98) | 3,811,106.89 (3,798,908.06–3,856,937.01) | +0.4% | overlap | 3,179,040.41 | 3,161,695.81 | -17,344.60 |
| bodies-pooled | read-chunked-64k/65536 | 3,677,608.80 (3,653,467.95–3,710,138.48) | 3,703,982.55 (3,677,152.10–3,739,114.48) | +0.7% | overlap | 1,601,164.73 | 1,599,174.59 | -1,990.14 |
| bodies-pooled | read-chunked-8k/16384 | 4,758,389.40 (4,715,307.62–4,812,202.62) | 4,737,085.55 (4,695,794.61–4,775,891.31) | -0.4% | overlap | 14,335,950.22 | 14,282,774.39 | -53,175.83 |
| bodies-pooled | read-chunked-8k/65536 | 4,728,109.75 (4,666,335.27–4,809,051.94) | 4,714,674.81 (4,707,850.52–4,839,723.79) | -0.3% | overlap | 14,335,930.18 | 14,282,777.40 | -53,152.78 |
| bodies-pooled | read-length/16384 | 3,321,275.62 (3,306,010.31–3,344,616.84) | 3,345,683.80 (3,299,988.75–3,381,109.85) | +0.7% | overlap | 1,819,156.08 | 1,806,942.37 | -12,213.71 |
| bodies-pooled | read-length/65536 | 3,157,215.91 (3,153,136.90–3,228,930.68) | 3,161,023.55 (3,139,135.09–3,186,554.87) | +0.1% | overlap | 458,142.66 | 455,141.07 | -3,001.59 |
| bodies-pooled | respond-owned/1024 | 458.38 (450.23–470.01) | 442.37 (441.24–497.20) | -3.5% | overlap | 4,386.64 | 4,337.64 | -49.00 |
| bodies-pooled | respond-owned/1048576 | 450,215.19 (449,304.33–452,494.88) | 451,140.02 (449,086.96–455,129.76) | +0.2% | overlap | 5,520.42 | 5,492.87 | -27.55 |
| bodies-pooled | respond-owned/16777216 | 3,117,783.19 (3,102,937.77–3,128,289.86) | 3,125,351.42 (3,120,088.85–3,141,350.41) | +0.2% | overlap | 931,850.38 | 931,844.98 | -5.40 |
| bodies-pooled | respond-owned/65536 | 2,711.65 (2,669.70–2,768.45) | 2,687.98 (2,650.34–2,705.28) | -0.9% | overlap | 4,574.98 | 4,536.98 | -38.00 |
| bodies-pooled | respond-shared/1024 | 421.50 (413.83–424.62) | 412.94 (408.10–429.67) | -2.0% | overlap | 4,065.78 | 4,006.80 | -58.98 |
| bodies-pooled | respond-shared/1048576 | 33,096.97 (32,543.02–33,442.94) | 33,236.79 (32,598.09–33,796.52) | +0.4% | overlap | 4,695.31 | 4,670.75 | -24.56 |
| bodies-pooled | respond-shared/16777216 | 810,630.77 (799,006.26–815,713.79) | 804,798.80 (797,343.52–808,554.89) | -0.7% | overlap | 13,276.93 | 13,268.39 | -8.54 |
| bodies-pooled | respond-shared/65536 | 1,944.76 (1,924.54–1,998.11) | 1,925.36 (1,911.43–2,012.30) | -1.0% | overlap | 4,110.92 | 4,094.82 | -16.10 |
| bodies-pooled | respond-static/1024 | 419.19 (410.69–428.75) | 409.91 (401.93–419.17) | -2.2% | overlap | 4,076.72 | 4,001.64 | -75.08 |
| bodies-pooled | respond-static/1048576 | 33,096.52 (33,064.59–33,343.45) | 33,236.62 (32,769.99–33,942.66) | +0.4% | overlap | 4,679.33 | 4,654.54 | -24.79 |
| bodies-pooled | respond-static/16777216 | 803,759.93 (796,204.83–814,412.21) | 804,716.84 (800,368.77–809,891.30) | +0.1% | overlap | 13,281.28 | 13,235.32 | -45.96 |
| bodies-pooled | respond-static/65536 | 1,954.54 (1,930.37–1,980.90) | 1,885.95 (1,878.90–1,924.82) | -3.5% | apart, better | 4,110.83 | 4,090.80 | -20.03 |
| bodies-pooled | small-chunked-each/1024 | 8,244.45 (6,340.41–8,465.85) | 6,357.07 (6,155.23–8,039.48) | -22.9% | overlap | 7,268.97 | 7,319.68 | +50.71 |
| bodies-pooled | small-chunked-kept/1024 | 625.90 (614.97–630.37) | 629.88 (627.86–652.84) | +0.6% | overlap | 5,162.00 | 5,220.63 | +58.63 |
| bodies-pooled | small-length-each/1024 | 7,949.78 (6,110.43–8,151.02) | 6,127.33 (6,077.73–7,822.37) | -22.9% | overlap | 6,130.41 | 6,178.15 | +47.74 |
| bodies-pooled | small-length-kept/1024 | 498.55 (492.40–501.20) | 508.31 (501.70–510.36) | +2.0% | apart, worse | 3,987.21 | 4,055.01 | +67.80 |
| fanout | adopted/1024/1 | 32.73 (32.06–33.06) | 32.42 (32.15–33.38) | -0.9% | overlap | 409.00 | 402.00 | -7.00 |
| fanout | adopted/1024/16 | 38.37 (37.93–40.61) | 39.39 (38.98–40.48) | +2.7% | overlap | 353.69 | 348.57 | -5.12 |
| fanout | adopted/1024/256 | 53.72 (53.17–53.81) | 54.72 (54.29–55.59) | +1.9% | apart, worse | 350.11 | 345.10 | -5.01 |
| fanout | adopted/1048576/1 | 35.83 (35.78–36.42) | 41.18 (40.89–41.34) | +14.9% | apart, worse | 345.08 | 366.08 | +21.00 |
| fanout | adopted/1048576/16 | 31.75 (31.65–31.95) | 37.28 (36.85–37.83) | +17.4% | apart, worse | 289.77 | 312.64 | +22.87 |
| fanout | adopted/1048576/256 | 31.76 (31.56–31.88) | 37.82 (37.27–37.89) | +19.1% | apart, worse | 283.25 | 306.24 | +22.99 |
| fanout | adopted/125/1 | 27.19 (27.11–27.87) | 26.12 (25.62–33.08) | -3.9% | overlap | 305.00 | 298.00 | -7.00 |
| fanout | adopted/125/16 | 23.55 (22.92–24.20) | 22.44 (21.08–24.20) | -4.7% | overlap | 249.69 | 244.56 | -5.13 |
| fanout | adopted/125/256 | 23.69 (23.60–24.15) | 25.49 (25.15–26.86) | +7.6% | apart, worse | 246.23 | 241.22 | -5.01 |
| fanout | adopted/16/1 | 23.25 (22.75–23.79) | 24.58 (24.27–25.29) | +5.7% | apart, worse | 294.00 | 287.00 | -7.00 |
| fanout | adopted/16/16 | 18.56 (18.35–19.06) | 19.90 (19.69–20.44) | +7.2% | apart, worse | 238.69 | 233.56 | -5.13 |
| fanout | adopted/16/256 | 19.32 (19.25–19.63) | 22.05 (21.65–22.97) | +14.1% | apart, worse | 235.23 | 230.22 | -5.01 |
| fanout | adopted/16384/1 | 35.30 (35.12–36.87) | 40.29 (40.14–44.31) | +14.1% | apart, worse | 338.06 | 359.06 | +21.00 |
| fanout | adopted/16384/16 | 31.43 (31.35–31.70) | 36.61 (36.25–36.75) | +16.5% | apart, worse | 282.75 | 305.63 | +22.88 |
| fanout | adopted/16384/256 | 31.19 (31.08–31.42) | 37.41 (36.75–38.08) | +19.9% | apart, worse | 279.29 | 302.29 | +23.00 |
| fanout | adopted/2049/1 | 35.46 (35.14–36.14) | 40.60 (40.14–40.95) | +14.5% | apart, worse | 338.01 | 359.01 | +21.00 |
| fanout | adopted/2049/16 | 31.13 (31.02–31.86) | 36.59 (36.29–36.86) | +17.5% | apart, worse | 282.70 | 305.57 | +22.87 |
| fanout | adopted/2049/256 | 31.23 (31.15–31.37) | 36.83 (36.78–37.10) | +17.9% | apart, worse | 279.24 | 302.23 | +22.99 |
| fanout | adopted/2050/1 | 35.12 (35.04–35.54) | 40.33 (40.18–41.15) | +14.8% | apart, worse | 338.01 | 359.01 | +21.00 |
| fanout | adopted/2050/16 | 31.18 (31.02–31.48) | 36.42 (36.25–36.65) | +16.8% | apart, worse | 282.70 | 305.57 | +22.87 |
| fanout | adopted/2050/256 | 31.12 (31.02–31.83) | 37.05 (36.80–37.14) | +19.1% | apart, worse | 279.24 | 302.23 | +22.99 |
| fanout | adopted/65536/1 | 35.70 (35.53–36.46) | 41.03 (40.88–42.70) | +14.9% | apart, worse | 341.25 | 362.25 | +21.00 |
| fanout | adopted/65536/16 | 31.82 (31.68–32.06) | 36.72 (36.68–37.25) | +15.4% | apart, worse | 285.94 | 308.82 | +22.88 |
| fanout | adopted/65536/256 | 31.66 (31.43–32.09) | 37.22 (36.94–38.29) | +17.6% | apart, worse | 282.49 | 305.48 | +22.99 |
| fanout | assembled/1024/1 | 32.48 (32.35–33.31) | 32.41 (32.10–32.66) | -0.2% | overlap | 409.00 | 402.00 | -7.00 |
| fanout | assembled/1024/16 | 38.72 (37.92–40.98) | 39.64 (38.84–40.05) | +2.4% | overlap | 353.69 | 348.57 | -5.12 |
| fanout | assembled/1024/256 | 53.61 (53.30–54.46) | 54.67 (54.34–55.08) | +2.0% | overlap | 350.11 | 345.10 | -5.01 |
| fanout | assembled/1048576/1 | 35.90 (35.76–36.86) | 41.44 (40.97–42.05) | +15.4% | apart, worse | 345.08 | 366.08 | +21.00 |
| fanout | assembled/1048576/16 | 31.77 (31.66–32.27) | 37.33 (37.13–37.96) | +17.5% | apart, worse | 289.77 | 312.64 | +22.87 |
| fanout | assembled/1048576/256 | 31.66 (31.53–31.78) | 37.86 (37.72–38.21) | +19.6% | apart, worse | 283.25 | 306.24 | +22.99 |
| fanout | assembled/125/1 | 23.82 (23.44–24.47) | 25.68 (25.61–26.03) | +7.8% | apart, worse | 305.00 | 298.00 | -7.00 |
| fanout | assembled/125/16 | 22.16 (21.87–23.08) | 21.43 (21.08–21.80) | -3.3% | apart, better | 249.69 | 244.56 | -5.13 |
| fanout | assembled/125/256 | 23.99 (23.71–24.09) | 25.57 (25.48–28.24) | +6.6% | apart, worse | 246.23 | 241.22 | -5.01 |
| fanout | assembled/16/1 | 23.06 (22.79–23.39) | 24.73 (24.35–29.68) | +7.2% | apart, worse | 294.00 | 287.00 | -7.00 |
| fanout | assembled/16/16 | 18.70 (18.45–19.19) | 19.91 (19.79–20.38) | +6.5% | apart, worse | 238.69 | 233.56 | -5.13 |
| fanout | assembled/16/256 | 19.35 (19.01–19.64) | 22.12 (21.91–22.86) | +14.3% | apart, worse | 235.23 | 230.22 | -5.01 |
| fanout | assembled/16384/1 | 35.18 (35.06–35.69) | 40.34 (40.24–40.52) | +14.7% | apart, worse | 338.06 | 359.06 | +21.00 |
| fanout | assembled/16384/16 | 31.68 (31.29–31.76) | 36.41 (36.26–36.90) | +14.9% | apart, worse | 282.75 | 305.63 | +22.88 |
| fanout | assembled/16384/256 | 31.37 (31.12–31.56) | 36.81 (36.31–37.30) | +17.3% | apart, worse | 279.29 | 302.29 | +23.00 |
| fanout | assembled/2049/1 | 35.48 (35.15–35.59) | 40.52 (40.44–42.25) | +14.2% | apart, worse | 338.01 | 359.01 | +21.00 |
| fanout | assembled/2049/16 | 31.11 (30.93–31.45) | 36.64 (36.29–37.98) | +17.8% | apart, worse | 282.70 | 305.57 | +22.87 |
| fanout | assembled/2049/256 | 31.22 (31.09–31.94) | 37.20 (36.48–37.58) | +19.2% | apart, worse | 279.24 | 302.23 | +22.99 |
| fanout | assembled/2050/1 | 35.19 (35.09–36.86) | 40.34 (40.17–40.54) | +14.6% | apart, worse | 338.01 | 359.01 | +21.00 |
| fanout | assembled/2050/16 | 31.09 (30.89–31.56) | 36.49 (36.29–37.02) | +17.4% | apart, worse | 282.70 | 305.57 | +22.87 |
| fanout | assembled/2050/256 | 31.24 (31.10–31.48) | 37.00 (36.73–37.13) | +18.4% | apart, worse | 279.24 | 302.23 | +22.99 |
| fanout | assembled/65536/1 | 36.17 (35.57–36.58) | 41.00 (40.70–41.38) | +13.4% | apart, worse | 341.25 | 362.25 | +21.00 |
| fanout | assembled/65536/16 | 32.00 (31.73–32.22) | 37.25 (36.73–37.35) | +16.4% | apart, worse | 285.94 | 308.82 | +22.88 |
| fanout | assembled/65536/256 | 31.61 (31.51–31.75) | 37.55 (36.95–38.43) | +18.8% | apart, worse | 282.49 | 305.48 | +22.99 |
| fanout | built/1024/1 | 32.30 (32.11–33.33) | 32.16 (32.09–32.50) | -0.4% | overlap | 409.00 | 402.00 | -7.00 |
| fanout | built/1024/16 | 37.95 (37.69–38.74) | 39.52 (38.97–40.10) | +4.1% | apart, worse | 353.69 | 348.57 | -5.12 |
| fanout | built/1024/256 | 53.19 (52.98–54.01) | 54.44 (53.94–55.51) | +2.4% | overlap | 350.11 | 345.10 | -5.01 |
| fanout | built/1048576/1 | 36.20 (35.83–36.42) | 41.42 (41.17–42.42) | +14.4% | apart, worse | 350.08 | 371.08 | +21.00 |
| fanout | built/1048576/16 | 31.84 (31.73–32.98) | 37.80 (37.54–37.84) | +18.7% | apart, worse | 294.77 | 317.64 | +22.87 |
| fanout | built/1048576/256 | 31.68 (31.38–32.43) | 38.29 (38.24–39.32) | +20.9% | apart, worse | 288.25 | 311.24 | +22.99 |
| fanout | built/125/1 | 23.62 (23.40–24.90) | 26.16 (25.63–27.70) | +10.8% | apart, worse | 305.00 | 298.00 | -7.00 |
| fanout | built/125/16 | 23.65 (23.30–23.96) | 24.76 (24.56–25.29) | +4.7% | apart, worse | 249.69 | 244.56 | -5.13 |
| fanout | built/125/256 | 23.99 (23.75–24.19) | 25.44 (24.77–25.90) | +6.0% | apart, worse | 246.23 | 241.22 | -5.01 |
| fanout | built/16/1 | 23.15 (22.96–23.76) | 24.64 (24.41–25.01) | +6.4% | apart, worse | 294.00 | 287.00 | -7.00 |
| fanout | built/16/16 | 18.52 (18.38–18.64) | 20.31 (19.71–21.02) | +9.7% | apart, worse | 238.69 | 233.56 | -5.13 |
| fanout | built/16/256 | 19.39 (19.06–19.94) | 22.13 (21.78–22.62) | +14.1% | apart, worse | 235.23 | 230.22 | -5.01 |
| fanout | built/16384/1 | 35.51 (35.09–36.17) | 40.53 (40.24–41.01) | +14.1% | apart, worse | 343.06 | 364.06 | +21.00 |
| fanout | built/16384/16 | 31.54 (31.32–32.24) | 36.61 (36.49–37.71) | +16.1% | apart, worse | 287.75 | 310.63 | +22.88 |
| fanout | built/16384/256 | 31.32 (31.07–32.00) | 37.01 (36.61–37.86) | +18.2% | apart, worse | 284.29 | 307.29 | +23.00 |
| fanout | built/2049/1 | 35.21 (35.06–35.99) | 40.72 (40.29–40.99) | +15.6% | apart, worse | 343.01 | 364.01 | +21.00 |
| fanout | built/2049/16 | 31.23 (31.17–32.07) | 36.59 (36.50–38.21) | +17.2% | apart, worse | 287.70 | 310.57 | +22.87 |
| fanout | built/2049/256 | 31.37 (31.08–31.44) | 37.30 (37.03–37.73) | +18.9% | apart, worse | 284.24 | 307.23 | +22.99 |
| fanout | built/2050/1 | 35.15 (35.05–35.95) | 40.37 (39.08–40.88) | +14.9% | apart, worse | 343.01 | 364.01 | +21.00 |
| fanout | built/2050/16 | 31.25 (31.17–31.88) | 36.84 (36.59–37.39) | +17.9% | apart, worse | 287.70 | 310.57 | +22.87 |
| fanout | built/2050/256 | 31.40 (31.24–32.11) | 36.95 (36.60–37.24) | +17.7% | apart, worse | 284.24 | 307.23 | +22.99 |
| fanout | built/65536/1 | 35.92 (35.49–36.27) | 40.97 (40.89–42.13) | +14.1% | apart, worse | 346.25 | 367.25 | +21.00 |
| fanout | built/65536/16 | 31.81 (31.73–33.69) | 37.61 (36.95–38.55) | +18.2% | apart, worse | 290.94 | 313.82 | +22.88 |
| fanout | built/65536/256 | 31.83 (31.45–32.55) | 37.46 (37.35–37.63) | +17.7% | apart, worse | 287.49 | 310.48 | +22.99 |
| fanout | copy/1024/1 | 32.23 (32.03–38.83) | 32.56 (32.42–32.84) | +1.0% | overlap | 406.00 | 400.00 | -6.00 |
| fanout | copy/1024/16 | 38.51 (37.73–39.22) | 39.47 (39.35–42.00) | +2.5% | apart, worse | 347.88 | 343.75 | -4.13 |
| fanout | copy/1024/256 | 53.19 (53.04–53.65) | 54.44 (54.20–54.71) | +2.4% | apart, worse | 344.12 | 340.11 | -4.01 |
| fanout | copy/1048576/1 | 423,795.79 (420,741.44–426,103.10) | 422,589.06 (421,538.41–427,421.11) | -0.3% | overlap | 1,194.49 | 1,126.39 | -68.10 |
| fanout | copy/1048576/16 | 426,585.64 (420,159.54–429,715.78) | 426,455.07 (419,768.24–430,325.67) | -0.0% | overlap | 1,138.36 | 1,070.20 | -68.16 |
| fanout | copy/1048576/256 | 427,594.04 (424,645.90–431,541.38) | 426,198.32 (423,896.46–428,690.04) | -0.3% | overlap | 1,132.01 | 1,062.86 | -69.15 |
| fanout | copy/125/1 | 23.59 (23.38–24.18) | 28.84 (28.82–29.37) | +22.3% | apart, worse | 302.00 | 296.00 | -6.00 |
| fanout | copy/125/16 | 20.51 (20.35–21.02) | 22.33 (21.65–24.01) | +8.9% | apart, worse | 243.88 | 239.75 | -4.13 |
| fanout | copy/125/256 | 23.75 (23.62–24.14) | 25.34 (24.99–25.72) | +6.7% | apart, worse | 240.24 | 236.23 | -4.01 |
| fanout | copy/16/1 | 22.31 (21.97–22.40) | 23.90 (23.74–24.06) | +7.1% | apart, worse | 291.00 | 285.00 | -6.00 |
| fanout | copy/16/16 | 18.70 (18.56–19.42) | 19.81 (19.67–21.01) | +5.9% | apart, worse | 232.88 | 228.75 | -4.13 |
| fanout | copy/16/256 | 19.33 (19.11–20.27) | 21.92 (21.86–22.14) | +13.4% | apart, worse | 229.24 | 225.23 | -4.01 |
| fanout | copy/16384/1 | 316.37 (313.23–318.76) | 304.66 (302.27–310.59) | -3.7% | apart, better | 313.07 | 307.07 | -6.00 |
| fanout | copy/16384/16 | 363.32 (359.18–367.92) | 366.53 (362.58–368.03) | +0.9% | overlap | 254.94 | 250.81 | -4.13 |
| fanout | copy/16384/256 | 388.38 (380.30–397.63) | 382.73 (381.41–394.13) | -1.5% | overlap | 251.31 | 247.30 | -4.01 |
| fanout | copy/2049/1 | 40.35 (40.27–40.81) | 40.70 (40.32–41.58) | +0.9% | overlap | 502.01 | 496.01 | -6.00 |
| fanout | copy/2049/16 | 58.33 (57.65–59.54) | 59.39 (58.26–60.54) | +1.8% | overlap | 443.88 | 439.76 | -4.12 |
| fanout | copy/2049/256 | 81.43 (80.81–81.97) | 85.10 (84.62–85.64) | +4.5% | apart, worse | 440.13 | 436.12 | -4.01 |
| fanout | copy/2050/1 | 40.47 (40.34–42.63) | 40.51 (40.27–42.14) | +0.1% | overlap | 502.01 | 496.01 | -6.00 |
| fanout | copy/2050/16 | 58.37 (57.39–58.91) | 59.57 (59.42–60.14) | +2.1% | apart, worse | 443.88 | 439.76 | -4.12 |
| fanout | copy/2050/256 | 81.57 (81.26–81.78) | 85.25 (84.52–85.41) | +4.5% | apart, worse | 440.13 | 436.12 | -4.01 |
| fanout | copy/65536/1 | 1,555.24 (1,543.83–1,993.83) | 1,486.67 (1,474.58–1,550.42) | -4.4% | overlap | 954.26 | 883.26 | -71.00 |
| fanout | copy/65536/16 | 1,722.53 (1,718.03–1,792.09) | 1,732.68 (1,720.57–1,808.14) | +0.6% | overlap | 1,061.13 | 992.01 | -69.12 |
| fanout | copy/65536/256 | 2,885.89 (2,870.70–2,905.08) | 2,875.64 (2,849.04–2,892.21) | -0.4% | overlap | 1,217.01 | 1,148.35 | -68.66 |
| fanout | direct/1024/1 | 32.38 (32.09–32.69) | 32.57 (32.18–33.66) | +0.6% | overlap | 417.00 | 410.00 | -7.00 |
| fanout | direct/1024/16 | 37.84 (37.44–38.37) | 39.72 (39.24–41.16) | +5.0% | apart, worse | 356.07 | 350.94 | -5.13 |
| fanout | direct/1024/256 | 53.27 (52.92–53.77) | 55.16 (54.55–55.52) | +3.5% | apart, worse | 352.13 | 347.13 | -5.00 |
| fanout | direct/1048576/1 | 420,701.33 (417,144.06–422,552.46) | 419,181.90 (415,585.82–422,378.09) | -0.4% | overlap | 1,207.22 | 1,134.51 | -72.71 |
| fanout | direct/1048576/16 | 418,940.81 (417,225.58–419,886.80) | 420,332.81 (418,161.02–424,523.18) | +0.3% | overlap | 1,145.19 | 1,074.73 | -70.46 |
| fanout | direct/1048576/256 | 428,862.92 (421,483.95–437,095.30) | 424,446.70 (421,246.34–426,731.08) | -1.0% | overlap | 1,137.88 | 1,068.69 | -69.19 |
| fanout | direct/125/1 | 27.30 (27.21–28.15) | 25.87 (25.66–26.14) | -5.2% | apart, better | 313.00 | 306.00 | -7.00 |
| fanout | direct/125/16 | 23.42 (22.89–23.63) | 22.20 (21.70–22.75) | -5.2% | apart, better | 252.06 | 246.94 | -5.12 |
| fanout | direct/125/256 | 23.93 (23.57–24.44) | 25.26 (24.79–25.55) | +5.6% | apart, worse | 248.25 | 243.25 | -5.00 |
| fanout | direct/16/1 | 21.70 (21.63–22.11) | 24.76 (24.23–25.07) | +14.1% | apart, worse | 302.00 | 295.00 | -7.00 |
| fanout | direct/16/16 | 17.62 (17.58–18.23) | 19.99 (19.80–20.11) | +13.5% | apart, worse | 241.06 | 235.94 | -5.12 |
| fanout | direct/16/256 | 19.27 (19.18–19.51) | 22.05 (21.83–22.07) | +14.4% | apart, worse | 237.25 | 232.25 | -5.00 |
| fanout | direct/16384/1 | 312.98 (310.99–321.13) | 317.25 (314.55–320.08) | +1.4% | overlap | 324.06 | 317.06 | -7.00 |
| fanout | direct/16384/16 | 368.68 (363.45–371.70) | 372.91 (366.58–385.55) | +1.1% | overlap | 263.13 | 258.00 | -5.13 |
| fanout | direct/16384/256 | 390.43 (379.48–402.91) | 385.01 (379.77–388.56) | -1.4% | overlap | 259.32 | 254.31 | -5.01 |
| fanout | direct/2049/1 | 41.14 (40.26–41.59) | 40.57 (40.41–40.77) | -1.4% | overlap | 513.01 | 506.01 | -7.00 |
| fanout | direct/2049/16 | 57.36 (54.92–58.71) | 58.63 (57.75–59.20) | +2.2% | overlap | 452.07 | 446.95 | -5.12 |
| fanout | direct/2049/256 | 81.72 (81.11–81.89) | 85.26 (85.24–85.60) | +4.3% | apart, worse | 448.14 | 443.13 | -5.01 |
| fanout | direct/2050/1 | 40.38 (40.27–40.83) | 40.34 (40.27–42.11) | -0.1% | overlap | 513.01 | 506.01 | -7.00 |
| fanout | direct/2050/16 | 58.35 (57.84–58.69) | 59.92 (57.73–63.30) | +2.7% | overlap | 452.07 | 446.95 | -5.12 |
| fanout | direct/2050/256 | 81.47 (80.91–81.97) | 85.53 (84.56–87.47) | +5.0% | apart, worse | 448.14 | 443.13 | -5.01 |
| fanout | direct/65536/1 | 1,561.43 (1,533.75–1,581.87) | 1,569.02 (1,531.40–1,606.30) | +0.5% | overlap | 1,010.26 | 938.25 | -72.01 |
| fanout | direct/65536/16 | 1,733.03 (1,721.20–1,749.49) | 1,737.68 (1,730.71–1,813.93) | +0.3% | overlap | 1,068.31 | 998.20 | -70.11 |
| fanout | direct/65536/256 | 2,892.70 (2,846.83–2,900.34) | 2,870.97 (2,862.54–2,938.81) | -0.8% | overlap | 1,224.61 | 1,154.23 | -70.38 |
| fanout | shared/1024/1 | 32.59 (32.14–32.78) | 32.99 (32.33–33.38) | +1.2% | overlap | 415.00 | 408.00 | -7.00 |
| fanout | shared/1024/16 | 38.78 (37.81–42.16) | 39.45 (38.81–39.69) | +1.7% | overlap | 354.07 | 348.94 | -5.13 |
| fanout | shared/1024/256 | 53.79 (53.14–55.26) | 55.03 (53.74–55.54) | +2.3% | overlap | 350.13 | 345.13 | -5.00 |
| fanout | shared/1048576/1 | 35.89 (35.85–36.49) | 40.83 (40.79–42.66) | +13.8% | apart, worse | 351.08 | 372.08 | +21.00 |
| fanout | shared/1048576/16 | 31.68 (31.58–32.25) | 37.69 (37.20–38.32) | +19.0% | apart, worse | 290.14 | 313.02 | +22.88 |
| fanout | shared/1048576/256 | 31.65 (31.46–31.93) | 37.56 (37.47–38.49) | +18.7% | apart, worse | 283.27 | 306.27 | +23.00 |
| fanout | shared/125/1 | 27.41 (27.25–27.53) | 25.88 (25.55–26.25) | -5.6% | apart, better | 311.00 | 304.00 | -7.00 |
| fanout | shared/125/16 | 23.24 (23.02–23.29) | 21.69 (21.27–22.86) | -6.7% | apart, better | 250.06 | 244.94 | -5.12 |
| fanout | shared/125/256 | 23.95 (23.86–24.07) | 25.43 (25.01–25.75) | +6.2% | apart, worse | 246.25 | 241.25 | -5.00 |
| fanout | shared/16/1 | 23.07 (22.93–23.60) | 24.52 (24.27–25.29) | +6.3% | apart, worse | 300.00 | 293.00 | -7.00 |
| fanout | shared/16/16 | 18.65 (18.50–19.26) | 20.00 (19.87–20.44) | +7.2% | apart, worse | 239.06 | 233.94 | -5.12 |
| fanout | shared/16/256 | 19.32 (19.02–19.99) | 22.25 (22.01–22.63) | +15.2% | apart, worse | 235.25 | 230.25 | -5.00 |
| fanout | shared/16384/1 | 35.57 (35.14–37.04) | 40.15 (40.04–41.52) | +12.9% | apart, worse | 344.06 | 365.06 | +21.00 |
| fanout | shared/16384/16 | 31.37 (31.22–33.88) | 36.41 (36.19–36.57) | +16.1% | apart, worse | 283.13 | 306.00 | +22.87 |
| fanout | shared/16384/256 | 31.22 (31.14–31.67) | 36.60 (36.31–36.90) | +17.2% | apart, worse | 279.32 | 302.31 | +22.99 |
| fanout | shared/2049/1 | 35.31 (35.05–35.56) | 40.21 (40.14–40.72) | +13.9% | apart, worse | 344.01 | 365.01 | +21.00 |
| fanout | shared/2049/16 | 31.08 (30.92–31.53) | 36.75 (36.22–37.07) | +18.2% | apart, worse | 283.07 | 305.95 | +22.88 |
| fanout | shared/2049/256 | 31.17 (31.03–31.59) | 37.16 (36.39–37.25) | +19.2% | apart, worse | 279.26 | 302.25 | +22.99 |
| fanout | shared/2050/1 | 35.29 (35.04–35.55) | 40.50 (40.03–41.70) | +14.8% | apart, worse | 344.01 | 365.01 | +21.00 |
| fanout | shared/2050/16 | 30.93 (30.88–31.24) | 36.42 (36.24–36.97) | +17.7% | apart, worse | 283.07 | 305.95 | +22.88 |
| fanout | shared/2050/256 | 31.29 (31.10–31.60) | 36.80 (36.33–38.20) | +17.6% | apart, worse | 279.26 | 302.25 | +22.99 |
| fanout | shared/65536/1 | 35.75 (35.54–36.27) | 41.08 (40.57–41.56) | +14.9% | apart, worse | 347.25 | 368.25 | +21.00 |
| fanout | shared/65536/16 | 31.74 (31.70–33.11) | 36.76 (36.70–37.42) | +15.8% | apart, worse | 286.32 | 309.19 | +22.87 |
| fanout | shared/65536/256 | 31.55 (31.40–31.63) | 37.18 (37.00–37.33) | +17.8% | apart, worse | 282.51 | 305.50 | +22.99 |
| fanout-http1 | adopted/1048576/1 | 90.71 (90.62–92.33) | 93.15 (92.92–105.19) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | adopted/1048576/16 | 86.78 (86.37–88.04) | 89.48 (89.13–90.02) | +3.1% | apart, worse | – | – | – |
| fanout-http1 | adopted/1048576/256 | 87.44 (87.18–88.43) | 92.33 (91.97–96.00) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | adopted/16384/1 | 90.87 (90.24–91.14) | 92.58 (91.76–103.09) | +1.9% | apart, worse | – | – | – |
| fanout-http1 | adopted/16384/16 | 86.22 (85.92–90.23) | 88.59 (88.22–89.78) | +2.7% | overlap | – | – | – |
| fanout-http1 | adopted/16384/256 | 87.78 (87.22–88.51) | 92.77 (92.15–93.56) | +5.7% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/1 | 90.60 (90.04–91.17) | 94.25 (91.59–98.88) | +4.0% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/16 | 87.33 (86.01–87.63) | 88.98 (88.40–90.29) | +1.9% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/256 | 86.80 (86.46–88.47) | 92.22 (91.74–92.91) | +6.2% | apart, worse | – | – | – |
| fanout-http1 | adopted/2050/1 | 90.85 (90.24–91.86) | 92.44 (91.56–94.56) | +1.8% | overlap | – | – | – |
| fanout-http1 | adopted/2050/16 | 86.23 (85.66–89.70) | 88.71 (88.30–90.52) | +2.9% | overlap | – | – | – |
| fanout-http1 | adopted/2050/256 | 87.95 (87.05–93.15) | 91.91 (91.46–93.31) | +4.5% | overlap | – | – | – |
| fanout-http1 | adopted/65536/1 | 91.09 (90.13–93.83) | 92.52 (92.31–93.17) | +1.6% | overlap | – | – | – |
| fanout-http1 | adopted/65536/16 | 87.04 (85.68–87.58) | 89.41 (88.71–95.05) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | adopted/65536/256 | 88.55 (87.14–108.67) | 93.01 (92.30–94.07) | +5.0% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/1 | 91.44 (90.94–94.75) | 93.04 (92.77–98.47) | +1.7% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/16 | 87.00 (86.54–87.88) | 90.67 (89.91–91.41) | +4.2% | apart, worse | – | – | – |
| fanout-http1 | assembled/1048576/256 | 87.61 (86.86–87.68) | 92.48 (92.08–92.88) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/16384/1 | 90.45 (90.28–90.97) | 92.85 (91.75–95.66) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | assembled/16384/16 | 86.77 (86.04–87.65) | 88.71 (88.54–90.76) | +2.2% | apart, worse | – | – | – |
| fanout-http1 | assembled/16384/256 | 87.09 (86.72–87.52) | 91.94 (91.88–92.69) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/1 | 91.68 (90.83–93.60) | 91.84 (91.54–92.26) | +0.2% | overlap | – | – | – |
| fanout-http1 | assembled/2049/16 | 86.37 (86.12–87.40) | 88.40 (88.14–90.62) | +2.4% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/256 | 87.84 (87.33–92.04) | 91.86 (91.52–94.79) | +4.6% | overlap | – | – | – |
| fanout-http1 | assembled/2050/1 | 90.56 (90.20–91.38) | 92.96 (92.01–94.15) | +2.7% | apart, worse | – | – | – |
| fanout-http1 | assembled/2050/16 | 86.19 (85.72–87.53) | 88.83 (88.36–89.80) | +3.1% | apart, worse | – | – | – |
| fanout-http1 | assembled/2050/256 | 87.84 (87.45–90.09) | 92.75 (92.42–92.97) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/65536/1 | 90.67 (90.30–92.78) | 93.99 (92.42–96.89) | +3.7% | overlap | – | – | – |
| fanout-http1 | assembled/65536/16 | 86.73 (86.04–88.98) | 88.84 (88.72–92.56) | +2.4% | overlap | – | – | – |
| fanout-http1 | assembled/65536/256 | 88.29 (87.31–90.88) | 93.05 (92.16–95.52) | +5.4% | apart, worse | – | – | – |
| fanout-http1 | built/1048576/1 | 91.29 (90.90–94.78) | 94.08 (93.52–100.76) | +3.1% | overlap | – | – | – |
| fanout-http1 | built/1048576/16 | 86.64 (86.29–89.02) | 90.54 (90.05–93.29) | +4.5% | apart, worse | – | – | – |
| fanout-http1 | built/1048576/256 | 88.01 (86.86–89.29) | 92.73 (92.26–93.35) | +5.4% | apart, worse | – | – | – |
| fanout-http1 | built/16384/1 | 91.48 (90.73–92.14) | 93.43 (92.43–95.26) | +2.1% | apart, worse | – | – | – |
| fanout-http1 | built/16384/16 | 86.62 (85.81–87.49) | 89.21 (88.91–92.40) | +3.0% | apart, worse | – | – | – |
| fanout-http1 | built/16384/256 | 86.72 (86.43–89.31) | 92.21 (91.79–93.26) | +6.3% | apart, worse | – | – | – |
| fanout-http1 | built/2049/1 | 91.61 (91.52–92.21) | 93.31 (92.34–97.81) | +1.9% | apart, worse | – | – | – |
| fanout-http1 | built/2049/16 | 86.04 (85.82–87.35) | 90.49 (89.15–91.68) | +5.2% | apart, worse | – | – | – |
| fanout-http1 | built/2049/256 | 87.12 (86.62–88.98) | 92.13 (91.94–93.33) | +5.8% | apart, worse | – | – | – |
| fanout-http1 | built/2050/1 | 92.94 (90.77–93.18) | 92.56 (92.35–94.08) | -0.4% | overlap | – | – | – |
| fanout-http1 | built/2050/16 | 87.25 (86.21–87.64) | 89.37 (89.04–96.11) | +2.4% | apart, worse | – | – | – |
| fanout-http1 | built/2050/256 | 87.03 (86.40–88.56) | 92.49 (91.43–94.75) | +6.3% | apart, worse | – | – | – |
| fanout-http1 | built/65536/1 | 91.02 (90.50–93.70) | 94.27 (92.78–104.49) | +3.6% | overlap | – | – | – |
| fanout-http1 | built/65536/16 | 87.48 (86.67–87.88) | 91.31 (89.53–92.06) | +4.4% | apart, worse | – | – | – |
| fanout-http1 | built/65536/256 | 87.67 (86.77–88.85) | 94.17 (92.33–94.97) | +7.4% | apart, worse | – | – | – |
| fanout-http1 | copy/1048576/1 | 421,825.76 (420,552.85–426,948.49) | 421,961.09 (419,410.24–425,481.45) | +0.0% | overlap | – | – | – |
| fanout-http1 | copy/1048576/16 | 423,559.75 (422,497.30–425,245.76) | 426,198.85 (422,470.68–439,005.43) | +0.6% | overlap | – | – | – |
| fanout-http1 | copy/1048576/256 | 427,512.79 (425,813.74–430,205.57) | 427,894.73 (425,267.14–440,572.74) | +0.1% | overlap | – | – | – |
| fanout-http1 | copy/16384/1 | 323.02 (321.38–327.56) | 302.68 (294.41–307.54) | -6.3% | apart, better | – | – | – |
| fanout-http1 | copy/16384/16 | 416.96 (411.13–435.24) | 395.33 (389.65–400.81) | -5.2% | apart, better | – | – | – |
| fanout-http1 | copy/16384/256 | 490.16 (488.07–512.91) | 488.12 (486.62–489.90) | -0.4% | overlap | – | – | – |
| fanout-http1 | copy/2049/1 | 98.14 (97.91–100.50) | 98.12 (97.15–98.97) | -0.0% | overlap | – | – | – |
| fanout-http1 | copy/2049/16 | 114.09 (111.85–114.65) | 110.88 (110.35–113.23) | -2.8% | overlap | – | – | – |
| fanout-http1 | copy/2049/256 | 139.53 (138.90–141.89) | 142.42 (138.35–146.46) | +2.1% | overlap | – | – | – |
| fanout-http1 | copy/2050/1 | 99.11 (98.41–114.95) | 98.23 (97.57–102.67) | -0.9% | overlap | – | – | – |
| fanout-http1 | copy/2050/16 | 113.07 (112.44–115.30) | 111.20 (110.35–121.36) | -1.7% | overlap | – | – | – |
| fanout-http1 | copy/2050/256 | 139.87 (139.23–142.04) | 141.91 (141.38–145.32) | +1.5% | overlap | – | – | – |
| fanout-http1 | copy/65536/1 | 1,516.47 (1,487.24–1,537.38) | 1,523.07 (1,499.27–1,608.21) | +0.4% | overlap | – | – | – |
| fanout-http1 | copy/65536/16 | 1,799.07 (1,777.35–1,816.40) | 1,737.77 (1,726.71–1,770.81) | -3.4% | apart, better | – | – | – |
| fanout-http1 | copy/65536/256 | 2,971.91 (2,923.75–2,978.59) | 2,973.71 (2,960.16–3,020.49) | +0.1% | overlap | – | – | – |
| fanout-http1 | direct/1048576/1 | 417,390.94 (415,395.34–424,607.33) | 418,676.71 (415,792.84–422,032.90) | +0.3% | overlap | – | – | – |
| fanout-http1 | direct/1048576/16 | 422,056.33 (417,078.79–424,657.50) | 420,420.58 (418,512.55–425,428.41) | -0.4% | overlap | – | – | – |
| fanout-http1 | direct/1048576/256 | 425,338.97 (421,279.00–426,521.60) | 425,806.71 (420,803.15–426,451.97) | +0.1% | overlap | – | – | – |
| fanout-http1 | direct/16384/1 | 421.80 (413.82–422.44) | 420.86 (417.37–427.74) | -0.2% | overlap | – | – | – |
| fanout-http1 | direct/16384/16 | 461.74 (454.53–464.92) | 460.54 (452.34–468.10) | -0.3% | overlap | – | – | – |
| fanout-http1 | direct/16384/256 | 494.94 (488.03–502.42) | 490.05 (486.05–500.86) | -1.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/1 | 99.56 (98.97–100.02) | 99.03 (98.23–100.28) | -0.5% | overlap | – | – | – |
| fanout-http1 | direct/2049/16 | 113.52 (112.64–115.33) | 114.07 (113.13–117.85) | +0.5% | overlap | – | – | – |
| fanout-http1 | direct/2049/256 | 140.50 (140.05–142.25) | 143.57 (141.94–145.52) | +2.2% | overlap | – | – | – |
| fanout-http1 | direct/2050/1 | 98.99 (98.80–101.41) | 98.65 (98.11–99.98) | -0.3% | overlap | – | – | – |
| fanout-http1 | direct/2050/16 | 113.70 (112.25–115.15) | 114.21 (112.74–119.87) | +0.4% | overlap | – | – | – |
| fanout-http1 | direct/2050/256 | 140.62 (140.13–146.76) | 142.57 (141.76–144.21) | +1.4% | overlap | – | – | – |
| fanout-http1 | direct/65536/1 | 1,648.26 (1,633.41–2,094.33) | 1,664.54 (1,617.27–1,702.29) | +1.0% | overlap | – | – | – |
| fanout-http1 | direct/65536/16 | 1,832.01 (1,821.50–1,888.19) | 1,816.59 (1,801.84–1,840.81) | -0.8% | overlap | – | – | – |
| fanout-http1 | direct/65536/256 | 2,993.68 (2,960.85–3,023.78) | 2,990.35 (2,959.58–2,998.00) | -0.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/1 | 91.79 (91.33–92.17) | 93.06 (92.43–94.12) | +1.4% | apart, worse | – | – | – |
| fanout-http1 | shared/1048576/16 | 87.17 (86.61–89.73) | 89.83 (89.35–92.26) | +3.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/256 | 88.64 (87.06–92.37) | 92.43 (92.11–93.55) | +4.3% | overlap | – | – | – |
| fanout-http1 | shared/16384/1 | 91.14 (90.90–93.20) | 92.59 (91.56–94.07) | +1.6% | overlap | – | – | – |
| fanout-http1 | shared/16384/16 | 87.27 (86.46–91.43) | 88.68 (88.41–89.92) | +1.6% | overlap | – | – | – |
| fanout-http1 | shared/16384/256 | 86.95 (86.52–87.24) | 91.84 (91.47–92.61) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | shared/2049/1 | 90.86 (90.80–91.77) | 92.39 (91.72–92.70) | +1.7% | overlap | – | – | – |
| fanout-http1 | shared/2049/16 | 86.59 (86.03–91.43) | 88.57 (88.38–93.65) | +2.3% | overlap | – | – | – |
| fanout-http1 | shared/2049/256 | 87.94 (86.97–88.53) | 92.27 (91.98–93.18) | +4.9% | apart, worse | – | – | – |
| fanout-http1 | shared/2050/1 | 92.09 (90.84–92.61) | 92.36 (91.69–93.22) | +0.3% | overlap | – | – | – |
| fanout-http1 | shared/2050/16 | 86.61 (85.95–87.31) | 89.40 (88.20–90.20) | +3.2% | apart, worse | – | – | – |
| fanout-http1 | shared/2050/256 | 88.04 (86.54–90.89) | 93.59 (91.97–94.44) | +6.3% | apart, worse | – | – | – |
| fanout-http1 | shared/65536/1 | 91.42 (90.75–95.94) | 92.69 (91.89–93.64) | +1.4% | overlap | – | – | – |
| fanout-http1 | shared/65536/16 | 86.41 (86.22–88.89) | 90.66 (89.08–94.58) | +4.9% | apart, worse | – | – | – |
| fanout-http1 | shared/65536/256 | 87.09 (86.95–88.73) | 91.99 (91.81–93.44) | +5.6% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/1 | 101.35 (98.35–102.24) | 100.83 (100.43–101.95) | -0.5% | overlap | – | – | – |
| fanout-http1-chunked | adopted/1048576/16 | 94.26 (93.86–94.88) | 97.13 (97.00–99.19) | +3.0% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/256 | 94.18 (93.87–99.24) | 99.35 (98.63–100.44) | +5.5% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/1 | 97.61 (97.17–101.77) | 98.68 (98.35–98.93) | +1.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/16 | 92.86 (92.78–93.90) | 95.23 (94.62–95.36) | +2.6% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/16384/256 | 94.09 (93.18–97.40) | 98.41 (96.99–105.95) | +4.6% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/1 | 97.85 (96.71–98.43) | 99.16 (98.34–100.22) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/16 | 92.62 (92.11–95.51) | 94.65 (93.99–97.26) | +2.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/256 | 92.82 (92.54–96.08) | 96.72 (96.41–98.23) | +4.2% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/2050/1 | 96.88 (96.68–98.00) | 99.58 (97.69–100.50) | +2.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/16 | 92.46 (92.15–94.29) | 94.12 (94.00–98.59) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/256 | 93.25 (92.70–94.68) | 97.42 (96.97–98.78) | +4.5% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/65536/1 | 98.36 (97.80–99.12) | 100.61 (99.37–101.59) | +2.3% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/65536/16 | 94.04 (93.07–94.77) | 95.82 (95.45–98.05) | +1.9% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/65536/256 | 93.30 (93.14–93.75) | 98.86 (98.00–103.58) | +6.0% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/1048576/1 | 98.46 (98.19–99.91) | 101.05 (100.78–102.39) | +2.6% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/1048576/16 | 93.79 (93.67–96.04) | 97.42 (96.57–98.42) | +3.9% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/1048576/256 | 95.07 (93.88–95.78) | 98.85 (98.64–99.19) | +4.0% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/16384/1 | 97.73 (97.34–100.97) | 99.22 (98.41–100.27) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/16 | 93.66 (92.61–96.19) | 95.44 (94.43–97.20) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/256 | 93.13 (92.58–93.44) | 97.80 (96.88–108.50) | +5.0% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/2049/1 | 97.01 (96.69–98.54) | 99.04 (97.85–101.23) | +2.1% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/16 | 92.40 (92.10–93.32) | 94.68 (94.19–95.67) | +2.5% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/2049/256 | 93.02 (92.77–93.71) | 96.55 (96.18–99.44) | +3.8% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/2050/1 | 97.82 (96.92–98.48) | 98.56 (98.10–99.34) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/16 | 92.93 (92.04–101.11) | 94.39 (93.99–94.50) | +1.6% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/256 | 93.36 (92.51–97.58) | 97.36 (96.48–104.06) | +4.3% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/1 | 98.78 (97.59–101.88) | 100.27 (99.61–101.04) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/16 | 93.40 (93.16–96.45) | 96.11 (95.41–98.91) | +2.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/256 | 94.35 (93.20–95.32) | 97.84 (97.47–102.83) | +3.7% | apart, worse | – | – | – |
| fanout-http1-chunked | built/1048576/1 | 99.65 (98.52–102.76) | 99.84 (99.33–100.24) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/16 | 94.09 (93.82–98.24) | 98.09 (96.56–99.15) | +4.3% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/256 | 93.72 (93.27–95.92) | 99.11 (98.72–100.25) | +5.8% | apart, worse | – | – | – |
| fanout-http1-chunked | built/16384/1 | 97.64 (97.48–97.85) | 99.14 (98.98–102.38) | +1.5% | apart, worse | – | – | – |
| fanout-http1-chunked | built/16384/16 | 93.30 (93.01–94.98) | 97.09 (95.45–100.91) | +4.1% | apart, worse | – | – | – |
| fanout-http1-chunked | built/16384/256 | 93.14 (92.85–94.83) | 98.50 (97.45–98.69) | +5.8% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2049/1 | 97.03 (96.74–97.56) | 99.03 (98.07–103.50) | +2.1% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2049/16 | 93.03 (92.18–96.69) | 94.78 (94.26–95.65) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/256 | 94.05 (92.47–94.65) | 98.28 (97.34–99.96) | +4.5% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2050/1 | 97.60 (96.68–99.10) | 100.83 (98.22–103.11) | +3.3% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/16 | 92.57 (92.25–93.55) | 95.83 (94.73–96.61) | +3.5% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2050/256 | 93.06 (92.77–95.93) | 96.96 (96.67–98.63) | +4.2% | apart, worse | – | – | – |
| fanout-http1-chunked | built/65536/1 | 98.23 (97.73–99.08) | 100.71 (99.79–101.13) | +2.5% | apart, worse | – | – | – |
| fanout-http1-chunked | built/65536/16 | 94.45 (93.02–96.76) | 98.92 (96.08–100.70) | +4.7% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/256 | 93.83 (93.07–98.00) | 98.23 (97.85–98.98) | +4.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/1 | 422,794.16 (420,076.92–434,225.42) | 422,324.96 (420,388.38–426,637.73) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/16 | 423,157.28 (420,818.61–425,258.43) | 423,880.19 (421,386.62–424,973.63) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/256 | 426,966.57 (425,597.78–429,724.47) | 427,567.99 (426,621.81–431,196.35) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/1 | 317.99 (310.75–336.93) | 311.17 (307.87–316.30) | -2.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/16 | 435.72 (426.19–442.16) | 435.60 (432.46–439.33) | -0.0% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/256 | 493.22 (484.29–512.24) | 492.76 (486.12–530.35) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/1 | 101.99 (101.48–102.69) | 101.08 (100.84–102.02) | -0.9% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/16 | 115.67 (114.01–116.60) | 113.67 (112.75–117.22) | -1.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/256 | 139.16 (138.56–141.23) | 142.65 (140.79–143.09) | +2.5% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/1 | 102.62 (101.27–104.67) | 101.93 (100.75–104.20) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/16 | 114.91 (114.51–136.94) | 117.51 (113.71–118.99) | +2.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/256 | 139.06 (137.99–139.46) | 141.65 (141.07–142.87) | +1.9% | apart, worse | – | – | – |
| fanout-http1-chunked | copy/65536/1 | 1,500.29 (1,477.61–1,533.60) | 1,529.52 (1,522.80–1,562.81) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/16 | 1,814.79 (1,795.13–1,826.25) | 1,801.46 (1,790.04–1,830.53) | -0.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/256 | 2,971.43 (2,959.09–2,987.63) | 2,976.10 (2,953.81–3,000.88) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/1 | 418,203.06 (415,753.49–418,462.55) | 417,457.93 (415,557.17–419,167.10) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/16 | 418,047.22 (417,029.25–422,703.87) | 419,992.06 (417,266.61–425,092.68) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/256 | 422,446.41 (421,213.90–429,283.00) | 422,900.91 (421,323.63–423,929.94) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/1 | 416.39 (409.41–428.61) | 426.35 (414.97–437.31) | +2.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/16 | 464.65 (456.29–468.47) | 465.84 (460.18–468.66) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/256 | 493.24 (488.37–500.21) | 491.03 (483.81–496.54) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/1 | 101.68 (101.42–103.71) | 102.65 (101.79–104.37) | +1.0% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/16 | 110.06 (110.00–110.86) | 110.72 (110.27–115.51) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/256 | 139.45 (139.02–144.73) | 141.81 (141.16–147.67) | +1.7% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/1 | 101.00 (100.78–101.82) | 101.99 (101.67–103.33) | +1.0% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/16 | 111.60 (109.84–114.75) | 110.96 (109.55–115.53) | -0.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/256 | 139.98 (139.22–143.31) | 142.28 (140.84–143.11) | +1.6% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/1 | 1,694.67 (1,664.78–2,062.90) | 1,646.86 (1,625.33–1,655.49) | -2.8% | apart, better | – | – | – |
| fanout-http1-chunked | direct/65536/16 | 1,830.66 (1,809.83–1,849.85) | 1,831.82 (1,810.67–1,860.97) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/256 | 3,002.37 (2,980.34–3,009.27) | 2,972.93 (2,955.91–3,024.34) | -1.0% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/1 | 99.38 (98.84–101.35) | 100.78 (100.51–102.59) | +1.4% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/16 | 94.46 (94.16–96.80) | 97.89 (97.13–101.09) | +3.6% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/1048576/256 | 94.69 (94.20–95.88) | 99.55 (98.97–100.63) | +5.1% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/16384/1 | 98.64 (98.12–100.46) | 98.99 (98.81–102.11) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/16 | 93.61 (93.11–94.49) | 95.75 (95.03–96.04) | +2.3% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/16384/256 | 93.55 (92.85–95.67) | 97.35 (97.14–97.68) | +4.1% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2049/1 | 97.73 (97.28–99.01) | 99.00 (97.75–99.16) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/16 | 92.48 (92.36–95.79) | 95.63 (93.93–96.18) | +3.4% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/256 | 93.19 (92.48–93.88) | 96.97 (96.33–98.69) | +4.1% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2050/1 | 97.56 (97.34–99.78) | 99.35 (98.06–102.00) | +1.8% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/16 | 92.48 (92.25–93.03) | 94.62 (93.97–94.81) | +2.3% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2050/256 | 93.40 (92.57–94.29) | 97.60 (97.03–98.74) | +4.5% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/65536/1 | 98.23 (98.04–100.89) | 99.75 (99.47–105.82) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/16 | 94.17 (93.67–94.98) | 95.94 (95.61–99.06) | +1.9% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/65536/256 | 93.71 (93.45–95.94) | 99.85 (98.19–105.18) | +6.6% | apart, worse | – | – | – |
| session-batch0 | binary-kept/1024 | 123.02 (121.91–124.04) | 123.41 (122.18–126.92) | +0.3% | overlap | 856.46 | 855.60 | -0.86 |
| session-batch0 | binary-kept/1048576 | 114,408.40 (114,002.74–114,797.88) | 113,994.27 (113,721.76–114,353.99) | -0.4% | overlap | 227,322.41 | 227,009.63 | -312.78 |
| session-batch0 | binary-kept/125 | 45.97 (45.78–46.25) | 45.06 (44.88–46.06) | -2.0% | overlap | 475.47 | 465.73 | -9.74 |
| session-batch0 | binary-kept/16 | 32.31 (31.94–33.01) | 30.33 (30.07–30.81) | -6.1% | apart, better | 372.83 | 363.72 | -9.11 |
| session-batch0 | binary-kept/16384 | 1,724.26 (1,717.26–1,806.05) | 1,741.07 (1,717.58–1,759.52) | +1.0% | overlap | 5,437.57 | 5,380.16 | -57.41 |
| session-batch0 | binary-kept/65536 | 6,560.51 (6,542.60–6,583.70) | 6,488.27 (6,485.48–6,582.69) | -1.1% | overlap | 16,937.29 | 16,771.15 | -166.14 |
| session-batch0 | binary/1024 | 86.97 (85.86–88.26) | 86.33 (86.11–88.53) | -0.7% | overlap | 509.34 | 501.48 | -7.86 |
| session-batch0 | binary/1048576 | 83,896.15 (83,683.92–85,198.86) | 83,748.82 (83,381.67–85,513.64) | -0.2% | overlap | 226,554.70 | 226,264.43 | -290.27 |
| session-batch0 | binary/125 | 25.78 (25.64–26.19) | 26.46 (26.04–26.48) | +2.6% | overlap | 250.45 | 247.72 | -2.73 |
| session-batch0 | binary/16 | 13.60 (13.49–13.69) | 12.70 (12.57–13.07) | -6.6% | apart, better | 158.83 | 156.72 | -2.11 |
| session-batch0 | binary/16384 | 1,314.10 (1,312.15–1,325.01) | 1,322.73 (1,316.18–1,357.46) | +0.7% | overlap | 5,026.33 | 4,961.91 | -64.42 |
| session-batch0 | binary/65536 | 4,577.34 (4,559.99–4,663.20) | 4,672.85 (4,596.79–4,782.42) | +2.1% | overlap | 16,266.88 | 16,113.75 | -153.13 |
| session-batch0 | fragmented-text/1024 | 168.20 (165.87–171.75) | 165.60 (165.11–165.67) | -1.5% | apart, better | 1,534.67 | 1,523.98 | -10.69 |
| session-batch0 | fragmented-text/1048576 | 100,941.94 (100,735.72–101,464.13) | 101,465.69 (100,817.74–102,200.97) | +0.5% | overlap | 353,830.01 | 353,383.25 | -446.76 |
| session-batch0 | fragmented-text/125 | 87.86 (87.65–88.89) | 87.20 (86.32–87.39) | -0.8% | apart, better | 1,045.48 | 1,039.69 | -5.79 |
| session-batch0 | fragmented-text/16 | 64.16 (63.73–65.47) | 64.05 (63.48–64.89) | -0.2% | overlap | 815.71 | 810.50 | -5.21 |
| session-batch0 | fragmented-text/16384 | 1,534.72 (1,520.99–1,558.04) | 1,528.43 (1,522.03–1,555.16) | -0.4% | overlap | 9,341.17 | 9,273.69 | -67.48 |
| session-batch0 | fragmented-text/65536 | 6,773.40 (6,649.46–6,884.48) | 6,722.92 (6,696.31–6,774.18) | -0.7% | overlap | 29,090.92 | 28,827.62 | -263.30 |
| session-batch0 | fragmented/1024 | 137.66 (137.48–139.63) | 142.06 (140.23–143.57) | +3.2% | apart, worse | 1,225.66 | 1,216.09 | -9.57 |
| session-batch0 | fragmented/1048576 | 98,666.37 (98,577.39–98,990.29) | 98,735.13 (98,114.51–100,055.07) | +0.1% | overlap | 230,343.37 | 229,904.78 | -438.59 |
| session-batch0 | fragmented/125 | 72.74 (72.36–73.51) | 70.84 (70.78–71.95) | -2.6% | apart, better | 860.05 | 855.27 | -4.78 |
| session-batch0 | fragmented/16 | 55.49 (55.44–55.75) | 55.92 (55.75–56.67) | +0.8% | overlap | 708.68 | 704.47 | -4.21 |
| session-batch0 | fragmented/16384 | 1,439.74 (1,431.48–1,447.04) | 1,433.32 (1,419.73–1,447.80) | -0.4% | overlap | 7,135.85 | 7,071.36 | -64.49 |
| session-batch0 | fragmented/65536 | 6,547.20 (6,489.46–6,620.54) | 6,539.29 (6,483.40–6,559.94) | -0.1% | overlap | 20,817.35 | 20,563.07 | -254.28 |
| session-batch0 | text-kept/1024 | 129.47 (129.14–132.03) | 129.26 (127.98–129.68) | -0.2% | overlap | 1,018.98 | 1,019.75 | +0.77 |
| session-batch0 | text-kept/1048576 | 114,575.62 (113,669.68–116,656.42) | 113,928.32 (113,691.60–114,521.88) | -0.6% | overlap | 350,426.86 | 350,110.30 | -316.56 |
| session-batch0 | text-kept/125 | 53.82 (53.09–54.24) | 51.35 (50.73–51.67) | -4.6% | apart, better | 598.64 | 590.87 | -7.77 |
| session-batch0 | text-kept/16 | 33.78 (33.31–33.96) | 31.29 (31.25–31.48) | -7.4% | apart, better | 400.90 | 391.79 | -9.11 |
| session-batch0 | text-kept/16384 | 1,758.85 (1,739.24–1,789.92) | 1,759.76 (1,756.42–1,761.43) | +0.1% | overlap | 7,502.47 | 7,443.05 | -59.42 |
| session-batch0 | text-kept/65536 | 6,704.10 (6,681.07–6,748.97) | 6,686.12 (6,663.37–6,777.06) | -0.3% | overlap | 24,762.34 | 24,594.20 | -168.14 |
| session-batch0 | text-mixed-unchecked/1024 | 86.94 (86.17–88.30) | 86.45 (85.77–87.04) | -0.6% | overlap | 513.77 | 504.92 | -8.85 |
| session-batch0 | text-mixed-unchecked/1048576 | 83,828.02 (83,537.81–84,087.77) | 83,756.34 (83,379.49–84,528.49) | -0.1% | overlap | 226,588.60 | 226,297.74 | -290.86 |
| session-batch0 | text-mixed-unchecked/125 | 26.07 (25.89–26.25) | 26.76 (26.54–26.86) | +2.6% | apart, worse | 254.51 | 250.77 | -3.74 |
| session-batch0 | text-mixed-unchecked/16 | 13.63 (13.59–13.75) | 12.93 (12.86–13.10) | -5.1% | apart, better | 162.84 | 159.73 | -3.11 |
| session-batch0 | text-mixed-unchecked/16384 | 1,313.24 (1,306.66–1,326.94) | 1,333.92 (1,312.77–1,361.40) | +1.6% | overlap | 5,042.33 | 4,976.92 | -65.41 |
| session-batch0 | text-mixed-unchecked/65536 | 4,636.16 (4,561.66–4,658.21) | 4,614.19 (4,567.77–4,721.58) | -0.5% | overlap | 16,279.89 | 16,125.76 | -154.13 |
| session-batch0 | text-mixed/1024 | 880.33 (873.76–881.79) | 878.22 (875.40–882.05) | -0.2% | overlap | 12,098.47 | 12,091.36 | -7.11 |
| session-batch0 | text-mixed/1048576 | 873,096.10 (868,425.40–875,464.73) | 872,897.72 (871,906.44–876,087.21) | -0.0% | overlap | 12,047,601.73 | 12,047,309.49 | -292.24 |
| session-batch0 | text-mixed/125 | 138.52 (137.99–140.56) | 139.56 (138.88–139.99) | +0.8% | overlap | 1,705.55 | 1,703.78 | -1.77 |
| session-batch0 | text-mixed/16 | 31.71 (31.55–32.48) | 30.35 (30.26–30.57) | -4.3% | apart, better | 387.42 | 384.31 | -3.11 |
| session-batch0 | text-mixed/16384 | 13,771.40 (13,717.51–14,181.06) | 13,815.18 (13,794.43–13,964.68) | +0.3% | overlap | 189,981.53 | 189,916.09 | -65.44 |
| session-batch0 | text-mixed/65536 | 53,999.35 (53,840.01–54,806.97) | 54,285.29 (53,886.03–54,668.99) | +0.5% | overlap | 755,360.73 | 755,206.87 | -153.86 |
| session-batch0 | text-unchecked/1024 | 87.76 (86.67–88.56) | 86.56 (85.77–87.95) | -1.4% | overlap | 513.77 | 504.92 | -8.85 |
| session-batch0 | text-unchecked/1048576 | 83,838.54 (83,511.69–85,013.14) | 83,758.07 (83,152.25–84,350.80) | -0.1% | overlap | 226,589.12 | 226,297.60 | -291.52 |
| session-batch0 | text-unchecked/125 | 25.94 (25.87–26.25) | 26.78 (26.62–26.97) | +3.2% | apart, worse | 254.51 | 250.77 | -3.74 |
| session-batch0 | text-unchecked/16 | 13.65 (13.56–13.73) | 12.92 (12.74–13.21) | -5.3% | apart, better | 162.84 | 159.73 | -3.11 |
| session-batch0 | text-unchecked/16384 | 1,317.54 (1,304.97–1,346.11) | 1,325.29 (1,310.74–1,339.38) | +0.6% | overlap | 5,042.33 | 4,976.91 | -65.42 |
| session-batch0 | text-unchecked/65536 | 4,602.40 (4,552.45–4,673.05) | 4,608.40 (4,581.48–4,623.05) | +0.1% | overlap | 16,279.88 | 16,125.76 | -154.12 |
| session-batch0 | text/1024 | 95.87 (94.93–96.37) | 95.87 (95.66–97.96) | +0.0% | overlap | 680.86 | 673.63 | -7.23 |
| session-batch0 | text/1048576 | 85,958.23 (85,869.96–86,523.61) | 86,116.29 (85,159.92–86,389.19) | +0.2% | overlap | 349,669.06 | 349,373.08 | -295.98 |
| session-batch0 | text/125 | 33.33 (33.25–33.71) | 32.97 (32.83–33.03) | -1.1% | apart, better | 382.63 | 380.85 | -1.78 |
| session-batch0 | text/16 | 14.93 (14.90–15.07) | 15.24 (15.21–15.42) | +2.1% | apart, worse | 195.89 | 192.78 | -3.11 |
| session-batch0 | text/16384 | 1,353.82 (1,344.46–1,364.78) | 1,347.70 (1,345.15–1,362.53) | -0.5% | overlap | 7,100.22 | 7,032.81 | -67.41 |
| session-batch0 | text/65536 | 4,658.54 (4,646.50–4,695.27) | 4,650.31 (4,588.03–4,696.67) | -0.2% | overlap | 24,100.94 | 23,944.81 | -156.13 |
| session-batch0-read16384 | binary-kept/1048576 | 117,385.90 (115,537.99–117,710.73) | 118,669.83 (116,300.22–118,741.21) | +1.1% | overlap | – | – | – |
| session-batch0-read16384 | binary-kept/16384 | 1,731.33 (1,726.33–1,737.74) | 1,736.97 (1,724.26–1,783.40) | +0.3% | overlap | – | – | – |
| session-batch0-read16384 | binary-kept/65536 | 8,311.32 (8,167.35–8,518.30) | 8,320.00 (8,114.99–8,574.52) | +0.1% | overlap | – | – | – |
| session-batch0-read16384 | binary/1048576 | 86,933.47 (86,787.73–87,140.75) | 87,569.03 (87,379.91–89,559.37) | +0.7% | apart, worse | – | – | – |
| session-batch0-read16384 | binary/16384 | 1,323.36 (1,320.69–1,335.47) | 1,317.16 (1,307.91–1,327.75) | -0.5% | overlap | – | – | – |
| session-batch0-read16384 | binary/65536 | 6,263.33 (6,181.10–6,337.65) | 6,202.75 (6,171.89–6,512.28) | -1.0% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/1048576 | 127,343.36 (126,630.59–127,471.47) | 127,013.19 (126,445.64–127,963.96) | -0.3% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/16384 | 1,532.19 (1,528.87–1,562.96) | 1,532.21 (1,525.03–1,539.99) | +0.0% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/65536 | 6,743.93 (6,638.51–7,034.13) | 6,814.30 (6,743.99–6,971.98) | +1.0% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/1048576 | 125,965.53 (125,737.50–127,048.41) | 126,090.61 (125,484.35–126,999.27) | +0.1% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/16384 | 1,439.24 (1,427.38–1,455.58) | 1,429.03 (1,422.27–1,451.15) | -0.7% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/65536 | 6,558.91 (6,441.36–6,716.55) | 6,518.96 (6,460.33–6,600.98) | -0.6% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/1048576 | 118,605.93 (117,846.61–120,215.73) | 118,042.11 (117,216.29–118,717.81) | -0.5% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/16384 | 1,778.91 (1,744.15–1,809.75) | 1,772.87 (1,738.44–1,797.78) | -0.3% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/65536 | 8,382.23 (8,245.67–8,608.55) | 8,380.97 (8,163.58–8,553.37) | -0.0% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/1048576 | 87,618.59 (87,058.00–89,271.92) | 87,603.55 (87,121.26–87,947.81) | -0.0% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/16384 | 1,333.01 (1,315.13–1,364.37) | 1,321.55 (1,315.21–1,333.45) | -0.9% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/65536 | 6,300.83 (6,247.49–6,405.98) | 6,238.94 (6,068.15–6,341.52) | -1.0% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/1048576 | 880,858.22 (880,130.32–884,306.23) | 883,176.45 (882,287.72–891,723.50) | +0.3% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/16384 | 13,767.73 (13,750.03–13,824.69) | 13,805.29 (13,754.49–13,882.90) | +0.3% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/65536 | 56,262.55 (56,101.65–56,594.04) | 56,225.65 (55,910.14–56,547.50) | -0.1% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/1048576 | 86,805.67 (86,166.51–87,572.27) | 87,891.83 (87,428.25–88,768.58) | +1.3% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/16384 | 1,317.32 (1,308.79–1,335.22) | 1,322.62 (1,311.21–1,334.45) | +0.4% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/65536 | 6,252.96 (6,164.93–6,431.53) | 6,228.23 (6,135.07–6,311.21) | -0.4% | overlap | – | – | – |
| session-batch0-read16384 | text/1048576 | 88,379.60 (87,321.62–89,333.32) | 88,876.12 (88,498.98–89,413.15) | +0.6% | overlap | – | – | – |
| session-batch0-read16384 | text/16384 | 1,351.36 (1,340.64–1,356.80) | 1,349.26 (1,340.36–1,355.28) | -0.2% | overlap | – | – | – |
| session-batch0-read16384 | text/65536 | 6,334.74 (6,236.95–6,353.08) | 6,370.19 (6,253.61–6,592.04) | +0.6% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/1048576 | 155,376.91 (154,191.13–157,664.38) | 157,874.54 (156,845.56–159,312.32) | +1.6% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/16384 | 1,990.70 (1,964.92–2,016.69) | 1,994.91 (1,983.68–2,016.12) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/65536 | 9,058.39 (8,948.67–9,326.09) | 9,088.32 (8,935.87–9,367.35) | +0.3% | overlap | – | – | – |
| session-batch0-read4096 | binary/1048576 | 106,392.91 (105,982.50–107,051.68) | 106,863.30 (106,482.49–109,753.96) | +0.4% | overlap | – | – | – |
| session-batch0-read4096 | binary/16384 | 1,587.59 (1,558.94–1,600.96) | 1,613.80 (1,603.90–1,623.34) | +1.7% | apart, worse | – | – | – |
| session-batch0-read4096 | binary/65536 | 7,222.57 (7,054.87–7,484.52) | 7,338.48 (7,143.40–7,633.07) | +1.6% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/1048576 | 146,961.60 (146,205.61–147,586.46) | 146,915.95 (146,777.40–148,253.30) | -0.0% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/16384 | 1,949.20 (1,947.05–1,970.67) | 1,935.80 (1,927.63–2,020.74) | -0.7% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/65536 | 7,910.11 (7,817.19–8,128.12) | 7,922.92 (7,824.61–8,103.80) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/1048576 | 144,553.13 (144,233.29–145,925.76) | 145,458.20 (144,735.83–146,741.34) | +0.6% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/16384 | 1,825.15 (1,812.60–1,835.43) | 1,829.56 (1,821.44–1,837.59) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/65536 | 7,709.63 (7,677.27–7,919.71) | 7,806.23 (7,759.84–7,854.38) | +1.3% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/1048576 | 158,451.71 (157,300.98–159,469.14) | 159,645.44 (157,895.78–162,433.41) | +0.8% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/16384 | 2,025.67 (2,016.28–2,036.71) | 2,019.47 (2,013.91–2,032.69) | -0.3% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/65536 | 9,292.56 (9,061.48–9,572.62) | 9,201.17 (9,050.93–9,371.48) | -1.0% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/1048576 | 106,452.79 (106,400.90–108,359.90) | 107,637.51 (107,511.63–108,572.33) | +1.1% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/16384 | 1,598.22 (1,591.37–1,613.11) | 1,617.17 (1,590.19–1,652.81) | +1.2% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/65536 | 7,146.83 (6,992.87–7,364.80) | 7,254.43 (7,216.17–7,419.66) | +1.5% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/1048576 | 914,790.32 (912,756.66–926,009.80) | 916,558.49 (915,395.12–919,356.55) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/16384 | 14,278.02 (14,228.67–14,355.93) | 14,283.05 (14,230.15–14,402.94) | +0.0% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/65536 | 57,858.78 (57,643.34–58,183.25) | 57,925.78 (57,803.98–58,357.80) | +0.1% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/1048576 | 107,025.35 (105,975.49–107,751.26) | 108,008.61 (106,542.27–110,632.93) | +0.9% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/16384 | 1,584.23 (1,576.59–1,607.28) | 1,603.24 (1,587.62–1,650.01) | +1.2% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/65536 | 7,107.66 (7,058.74–7,163.78) | 7,266.54 (7,125.26–7,344.15) | +2.2% | overlap | – | – | – |
| session-batch0-read4096 | text/1048576 | 109,335.23 (109,030.52–111,359.37) | 110,620.42 (108,715.15–111,316.17) | +1.2% | overlap | – | – | – |
| session-batch0-read4096 | text/16384 | 1,630.83 (1,626.44–1,716.47) | 1,657.12 (1,635.00–1,668.05) | +1.6% | overlap | – | – | – |
| session-batch0-read4096 | text/65536 | 7,272.85 (7,191.33–7,341.63) | 7,286.36 (7,270.07–7,565.55) | +0.2% | overlap | – | – | – |
| session-batch1 | binary-kept/1024 | 121.44 (118.76–121.68) | 117.54 (116.44–119.56) | -3.2% | overlap | 780.03 | 770.42 | -9.61 |
| session-batch1 | binary-kept/1048576 | 114,539.01 (113,602.62–115,406.36) | 114,473.01 (113,453.66–115,590.20) | -0.1% | overlap | 227,655.38 | 227,337.67 | -317.71 |
| session-batch1 | binary-kept/125 | 39.91 (39.60–39.97) | 39.55 (38.71–40.06) | -0.9% | overlap | 404.72 | 398.92 | -5.80 |
| session-batch1 | binary-kept/16 | 26.73 (26.49–27.41) | 25.22 (25.14–25.38) | -5.6% | apart, better | 300.16 | 295.04 | -5.12 |
| session-batch1 | binary-kept/16384 | 1,735.63 (1,720.83–1,747.78) | 1,738.96 (1,732.37–1,745.36) | +0.2% | overlap | 5,477.74 | 5,420.32 | -57.42 |
| session-batch1 | binary-kept/65536 | 6,555.46 (6,527.37–6,582.43) | 6,535.34 (6,513.85–6,636.07) | -0.3% | overlap | 17,109.43 | 16,941.30 | -168.13 |
| session-batch1 | binary/1024 | 83.24 (81.78–84.24) | 82.58 (82.08–84.14) | -0.8% | overlap | 461.65 | 455.35 | -6.30 |
| session-batch1 | binary/1048576 | 83,704.10 (83,570.13–84,598.51) | 83,747.09 (82,800.76–85,032.55) | +0.1% | overlap | 226,899.35 | 226,602.43 | -296.92 |
| session-batch1 | binary/125 | 20.81 (20.70–20.99) | 22.04 (21.90–22.25) | +5.9% | apart, worse | 191.72 | 190.93 | -0.79 |
| session-batch1 | binary/16 | 7.86 (7.81–7.90) | 9.32 (9.30–9.39) | +18.6% | apart, worse | 98.16 | 98.04 | -0.12 |
| session-batch1 | binary/16384 | 1,328.82 (1,319.92–1,347.38) | 1,329.25 (1,317.18–1,335.56) | +0.0% | overlap | 5,077.50 | 5,012.08 | -65.42 |
| session-batch1 | binary/65536 | 4,633.41 (4,608.73–4,664.19) | 4,609.41 (4,574.11–4,667.29) | -0.5% | overlap | 16,450.04 | 16,293.92 | -156.12 |
| session-batch1 | fragmented-text/1024 | 169.43 (168.69–169.82) | 164.33 (163.29–166.93) | -3.0% | apart, better | 1,526.09 | 1,516.33 | -9.76 |
| session-batch1 | fragmented-text/1048576 | 100,928.40 (100,588.51–101,629.06) | 101,560.11 (100,255.09–102,750.94) | +0.6% | overlap | 354,298.45 | 353,841.95 | -456.50 |
| session-batch1 | fragmented-text/125 | 88.04 (87.56–89.19) | 85.48 (85.25–86.31) | -2.9% | apart, better | 1,033.98 | 1,029.18 | -4.80 |
| session-batch1 | fragmented-text/16 | 63.51 (63.37–64.02) | 62.97 (62.61–63.68) | -0.9% | overlap | 803.87 | 799.65 | -4.22 |
| session-batch1 | fragmented-text/16384 | 1,537.98 (1,530.43–1,572.65) | 1,544.07 (1,536.61–1,563.39) | +0.4% | overlap | 9,382.36 | 9,314.89 | -67.47 |
| session-batch1 | fragmented-text/65536 | 6,801.89 (6,761.73–6,863.29) | 6,743.01 (6,711.00–6,833.25) | -0.9% | overlap | 29,292.42 | 29,026.09 | -266.33 |
| session-batch1 | fragmented/1024 | 140.39 (139.80–141.36) | 140.31 (139.48–141.45) | -0.1% | overlap | 1,227.09 | 1,217.44 | -9.65 |
| session-batch1 | fragmented/1048576 | 99,220.21 (98,140.10–100,463.69) | 98,904.06 (98,358.83–99,592.99) | -0.3% | overlap | 230,821.78 | 230,373.56 | -448.22 |
| session-batch1 | fragmented/125 | 74.31 (73.92–74.97) | 70.71 (70.34–72.61) | -4.8% | apart, better | 858.55 | 853.76 | -4.79 |
| session-batch1 | fragmented/16 | 56.93 (56.74–57.44) | 56.39 (56.33–56.66) | -0.9% | apart, better | 706.84 | 702.62 | -4.22 |
| session-batch1 | fragmented/16384 | 1,437.06 (1,433.50–1,492.48) | 1,439.49 (1,432.27–1,444.56) | +0.2% | overlap | 7,187.05 | 7,121.55 | -65.50 |
| session-batch1 | fragmented/65536 | 6,578.69 (6,530.01–6,672.29) | 6,602.79 (6,516.11–6,612.18) | +0.4% | overlap | 21,028.82 | 20,770.52 | -258.30 |
| session-batch1 | text-kept/1024 | 125.44 (124.57–126.79) | 124.10 (123.44–129.76) | -1.1% | overlap | 942.42 | 932.63 | -9.79 |
| session-batch1 | text-kept/1048576 | 115,320.97 (114,506.58–117,516.56) | 114,164.25 (113,608.71–114,894.87) | -1.0% | overlap | 350,758.33 | 350,435.52 | -322.81 |
| session-batch1 | text-kept/125 | 48.26 (48.18–48.42) | 45.17 (45.15–45.83) | -6.4% | apart, better | 527.88 | 522.06 | -5.82 |
| session-batch1 | text-kept/16 | 27.98 (27.85–28.24) | 26.76 (26.67–28.96) | -4.4% | overlap | 328.22 | 323.10 | -5.12 |
| session-batch1 | text-kept/16384 | 1,763.36 (1,751.86–1,783.10) | 1,768.22 (1,759.78–1,789.53) | +0.3% | overlap | 7,542.63 | 7,483.21 | -59.42 |
| session-batch1 | text-kept/65536 | 6,774.98 (6,731.62–6,803.68) | 6,745.55 (6,710.98–6,775.21) | -0.4% | overlap | 24,932.50 | 24,761.36 | -171.14 |
| session-batch1 | text-mixed-unchecked/1024 | 82.77 (82.35–84.27) | 82.49 (81.77–85.29) | -0.3% | overlap | 458.96 | 452.60 | -6.36 |
| session-batch1 | text-mixed-unchecked/1048576 | 83,694.86 (83,251.59–83,930.57) | 84,246.96 (83,928.06–84,848.26) | +0.7% | overlap | 226,924.20 | 226,626.98 | -297.22 |
| session-batch1 | text-mixed-unchecked/125 | 19.82 (19.74–20.05) | 21.76 (21.63–21.92) | +9.8% | apart, worse | 188.76 | 187.96 | -0.80 |
| session-batch1 | text-mixed-unchecked/16 | 7.13 (7.08–7.14) | 8.62 (8.53–8.75) | +20.9% | apart, worse | 95.16 | 95.05 | -0.11 |
| session-batch1 | text-mixed-unchecked/16384 | 1,329.44 (1,317.86–1,350.39) | 1,330.27 (1,314.93–1,332.33) | +0.1% | overlap | 5,086.50 | 5,021.07 | -65.43 |
| session-batch1 | text-mixed-unchecked/65536 | 4,626.27 (4,590.95–4,646.88) | 4,564.30 (4,552.99–4,586.38) | -1.3% | apart, better | 16,454.05 | 16,296.92 | -157.13 |
| session-batch1 | text-mixed/1024 | 875.82 (874.46–880.17) | 876.40 (873.62–878.94) | +0.1% | overlap | 12,045.12 | 12,038.76 | -6.36 |
| session-batch1 | text-mixed/1048576 | 871,794.49 (870,372.52–878,301.44) | 873,698.15 (871,814.66–874,852.77) | +0.2% | overlap | 12,047,934.01 | 12,047,638.77 | -295.24 |
| session-batch1 | text-mixed/125 | 130.26 (129.91–130.97) | 133.30 (132.67–134.66) | +2.3% | apart, worse | 1,641.69 | 1,640.90 | -0.79 |
| session-batch1 | text-mixed/16 | 22.88 (22.78–23.14) | 23.62 (23.55–23.72) | +3.2% | apart, worse | 317.71 | 317.59 | -0.12 |
| session-batch1 | text-mixed/16384 | 13,801.61 (13,745.14–13,809.30) | 13,848.50 (13,779.85–14,117.14) | +0.3% | overlap | 190,022.77 | 189,957.32 | -65.45 |
| session-batch1 | text-mixed/65536 | 53,880.03 (53,801.89–54,943.02) | 53,965.93 (53,887.98–54,329.76) | +0.2% | overlap | 755,531.87 | 755,374.55 | -157.32 |
| session-batch1 | text-unchecked/1024 | 83.06 (82.37–83.48) | 81.91 (80.96–82.43) | -1.4% | overlap | 458.96 | 452.60 | -6.36 |
| session-batch1 | text-unchecked/1048576 | 84,034.74 (83,200.57–84,576.28) | 83,596.22 (83,501.55–83,914.72) | -0.5% | overlap | 226,923.99 | 226,626.99 | -297.00 |
| session-batch1 | text-unchecked/125 | 19.83 (19.77–19.97) | 21.63 (21.59–21.79) | +9.1% | apart, worse | 188.76 | 187.96 | -0.80 |
| session-batch1 | text-unchecked/16 | 7.11 (7.08–7.13) | 8.55 (8.54–8.57) | +20.3% | apart, worse | 95.16 | 95.05 | -0.11 |
| session-batch1 | text-unchecked/16384 | 1,333.43 (1,327.58–1,341.14) | 1,320.34 (1,316.26–1,329.65) | -1.0% | overlap | 5,086.50 | 5,021.07 | -65.43 |
| session-batch1 | text-unchecked/65536 | 4,698.16 (4,586.74–4,737.19) | 4,652.14 (4,586.58–4,722.38) | -1.0% | overlap | 16,454.06 | 16,296.91 | -157.15 |
| session-batch1 | text/1024 | 92.41 (91.97–92.82) | 91.61 (91.37–92.72) | -0.9% | overlap | 623.17 | 616.69 | -6.48 |
| session-batch1 | text/1048576 | 86,658.76 (86,099.95–88,239.24) | 86,063.72 (85,261.47–87,304.34) | -0.7% | overlap | 350,001.50 | 349,699.18 | -302.32 |
| session-batch1 | text/125 | 27.96 (27.89–28.32) | 27.09 (26.95–27.63) | -3.1% | apart, better | 313.89 | 313.09 | -0.80 |
| session-batch1 | text/16 | 9.08 (9.08–9.18) | 9.42 (9.37–9.46) | +3.7% | apart, worse | 125.22 | 125.10 | -0.12 |
| session-batch1 | text/16384 | 1,364.11 (1,352.84–1,387.51) | 1,348.72 (1,346.72–1,369.32) | -1.1% | overlap | 7,141.39 | 7,073.97 | -67.42 |
| session-batch1 | text/65536 | 4,672.72 (4,657.42–5,008.66) | 4,667.06 (4,623.48–4,734.66) | -0.1% | overlap | 24,272.10 | 24,112.96 | -159.14 |

### aligned: every case

| family | case | main ns | step 3 ns | difference | ranges | main instructions | step 3 | difference |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| bodies-heap | channel-1024/1024 | 16,343,027.92 (16,278,237.65–16,546,189.62) | 16,258,254.74 (16,168,451.84–16,338,742.66) | -0.5% | overlap | 111,064,808.59 | 108,952,036.43 | -2,112,772.16 |
| bodies-heap | channel-16384/16384 | 4,294,581.84 (4,220,252.00–4,367,672.96) | 4,250,734.78 (4,248,797.53–4,445,600.84) | -1.0% | overlap | 12,021,252.57 | 11,653,135.04 | -368,117.53 |
| bodies-heap | channel-4096/4096 | 7,644,580.85 (7,547,202.41–7,800,566.60) | 7,524,372.20 (7,435,215.23–7,633,623.55) | -1.6% | overlap | 44,777,238.49 | 44,479,846.77 | -297,391.72 |
| bodies-heap | channel-64/64 | 194,838,277.17 (193,317,996.00–200,938,953.40) | 191,505,801.67 (191,075,403.00–193,016,241.00) | -1.7% | apart, better | 1,452,151,791.33 | 1,430,853,384.67 | -21,298,406.66 |
| bodies-heap | channel-8192/8192 | 5,528,615.81 (5,447,113.55–5,548,468.86) | 5,551,759.32 (5,506,588.72–5,554,190.94) | +0.4% | overlap | 24,328,593.83 | 23,766,239.27 | -562,354.56 |
| bodies-heap | forward-chunked-8k/0 | 6,721,560.35 (6,680,976.82–6,809,944.88) | 6,718,281.26 (6,673,536.10–6,755,740.87) | -0.0% | overlap | 18,036,705.98 | 18,106,218.83 | +69,512.85 |
| bodies-heap | forward-chunked/0 | 5,964,344.29 (5,943,163.99–6,000,788.78) | 5,943,713.23 (5,877,676.04–5,977,590.42) | -0.3% | overlap | 6,864,371.25 | 6,893,965.28 | +29,594.03 |
| bodies-heap | forward-length/0 | 5,459,682.70 (5,430,705.01–5,518,214.40) | 5,402,843.88 (5,388,955.52–5,485,768.79) | -1.0% | overlap | 4,786,978.29 | 4,815,548.71 | +28,570.42 |
| bodies-heap | read-chunked-64k/16384 | 3,821,327.65 (3,784,264.63–3,966,711.09) | 3,846,704.37 (3,781,695.94–3,871,408.15) | +0.7% | overlap | 3,293,868.57 | 3,257,996.04 | -35,872.53 |
| bodies-heap | read-chunked-64k/65536 | 3,762,198.02 (3,739,845.57–3,804,190.71) | 3,756,841.24 (3,707,812.00–3,797,420.40) | -0.1% | overlap | 1,655,289.56 | 1,645,037.43 | -10,252.13 |
| bodies-heap | read-chunked-8k/16384 | 4,818,451.96 (4,794,994.81–4,827,416.11) | 4,819,606.97 (4,782,481.18–4,860,429.33) | +0.0% | overlap | 14,631,021.44 | 14,573,625.65 | -57,395.79 |
| bodies-heap | read-chunked-8k/65536 | 4,748,453.59 (4,734,028.67–4,917,757.86) | 4,725,272.47 (4,706,850.15–4,744,591.30) | -0.5% | overlap | 14,619,086.00 | 14,561,737.02 | -57,348.98 |
| bodies-heap | read-length/16384 | 3,335,631.16 (3,317,674.69–3,364,887.86) | 3,288,514.29 (3,253,748.97–3,344,847.95) | -1.4% | overlap | 1,909,132.01 | 1,880,455.81 | -28,676.20 |
| bodies-heap | read-length/65536 | 3,202,543.74 (3,178,972.03–3,266,010.52) | 3,179,956.10 (3,159,034.69–3,212,471.27) | -0.7% | overlap | 480,539.86 | 473,359.19 | -7,180.67 |
| bodies-heap | respond-owned/1024 | 447.45 (442.01–458.49) | 456.86 (441.76–465.16) | +2.1% | overlap | 4,449.67 | 4,377.69 | -71.98 |
| bodies-heap | respond-owned/1048576 | 452,055.50 (450,482.38–453,788.24) | 451,475.27 (449,166.32–452,428.38) | -0.1% | overlap | 5,588.99 | 5,571.36 | -17.63 |
| bodies-heap | respond-owned/16777216 | 3,119,397.59 (3,111,343.42–3,124,447.96) | 3,120,897.99 (3,116,789.91–3,131,976.66) | +0.0% | overlap | 931,955.62 | 931,902.06 | -53.56 |
| bodies-heap | respond-owned/65536 | 2,985.92 (2,950.15–3,066.66) | 3,004.12 (2,972.50–3,062.77) | +0.6% | overlap | 4,662.89 | 4,629.00 | -33.89 |
| bodies-heap | respond-shared/1024 | 421.66 (419.55–430.48) | 422.18 (417.78–443.17) | +0.1% | overlap | 4,139.69 | 4,089.64 | -50.05 |
| bodies-heap | respond-shared/1048576 | 33,154.26 (33,059.24–33,485.07) | 32,895.34 (32,565.94–33,480.88) | -0.8% | overlap | 4,792.41 | 4,763.95 | -28.46 |
| bodies-heap | respond-shared/16777216 | 806,924.56 (796,773.88–825,056.38) | 812,704.92 (806,346.73–836,526.03) | +0.7% | overlap | 13,380.58 | 13,332.41 | -48.17 |
| bodies-heap | respond-shared/65536 | 1,898.73 (1,889.01–1,957.75) | 1,906.20 (1,879.57–1,982.36) | +0.4% | overlap | 4,195.01 | 4,166.76 | -28.25 |
| bodies-heap | respond-static/1024 | 418.34 (411.99–424.66) | 414.40 (410.24–429.18) | -0.9% | overlap | 4,123.73 | 4,067.67 | -56.06 |
| bodies-heap | respond-static/1048576 | 33,138.93 (32,620.28–33,280.66) | 32,816.27 (32,739.33–33,464.53) | -1.0% | overlap | 4,757.35 | 4,746.99 | -10.36 |
| bodies-heap | respond-static/16777216 | 809,190.81 (802,134.63–820,697.80) | 804,723.31 (801,177.52–809,882.29) | -0.6% | overlap | 13,360.33 | 13,328.77 | -31.56 |
| bodies-heap | respond-static/65536 | 1,888.80 (1,883.59–1,923.39) | 1,920.25 (1,867.13–1,948.91) | +1.7% | overlap | 4,175.92 | 4,169.83 | -6.09 |
| bodies-heap | small-chunked-each/1024 | 651.04 (641.82–667.13) | 654.98 (648.57–682.76) | +0.6% | overlap | 5,577.28 | 5,534.27 | -43.01 |
| bodies-heap | small-chunked-kept/1024 | 600.32 (590.59–617.25) | 593.61 (590.23–598.69) | -1.1% | overlap | 5,046.86 | 5,045.65 | -1.21 |
| bodies-heap | small-length-each/1024 | 525.63 (520.88–527.04) | 530.14 (518.52–540.61) | +0.9% | overlap | 4,416.73 | 4,370.94 | -45.79 |
| bodies-heap | small-length-kept/1024 | 470.66 (468.96–477.99) | 469.79 (466.08–472.90) | -0.2% | overlap | 3,894.20 | 3,862.16 | -32.04 |
| bodies-pooled | channel-1024/1024 | 16,517,630.05 (16,435,124.10–16,836,514.07) | 16,409,858.90 (16,369,661.42–16,574,958.02) | -0.7% | overlap | 110,652,242.29 | 108,550,204.31 | -2,102,037.98 |
| bodies-pooled | channel-16384/16384 | 4,159,906.36 (4,138,502.06–4,413,381.26) | 4,124,899.19 (4,114,906.50–4,166,025.41) | -0.8% | overlap | 11,316,942.75 | 11,379,454.71 | +62,511.96 |
| bodies-pooled | channel-4096/4096 | 7,440,482.63 (7,384,770.13–7,652,666.40) | 7,558,394.62 (7,499,775.44–7,869,406.99) | +1.6% | overlap | 44,572,653.05 | 44,279,335.11 | -293,317.94 |
| bodies-pooled | channel-64/64 | 194,352,619.00 (194,023,477.83–195,821,741.67) | 192,732,801.17 (191,090,727.50–193,821,827.00) | -0.8% | apart, better | 1,440,050,879.67 | 1,418,532,424.00 | -21,518,455.67 |
| bodies-pooled | channel-8192/8192 | 5,106,611.03 (5,086,656.19–5,215,090.06) | 5,079,635.41 (5,042,500.78–5,198,845.73) | -0.5% | overlap | 23,736,825.57 | 23,782,969.98 | +46,144.41 |
| bodies-pooled | forward-chunked-8k/0 | 6,736,255.24 (6,716,256.44–6,835,809.53) | 6,697,766.83 (6,688,251.82–6,768,264.07) | -0.6% | overlap | 18,036,712.38 | 18,106,259.72 | +69,547.34 |
| bodies-pooled | forward-chunked/0 | 5,957,067.77 (5,905,720.99–6,026,780.09) | 6,030,514.54 (5,962,930.14–6,649,091.06) | +1.2% | overlap | 6,864,350.87 | 6,893,947.33 | +29,596.46 |
| bodies-pooled | forward-length/0 | 5,386,716.18 (5,341,590.02–5,433,737.68) | 5,467,447.50 (5,391,082.38–5,505,619.54) | +1.5% | overlap | 4,786,983.47 | 4,815,566.94 | +28,583.47 |
| bodies-pooled | read-chunked-64k/16384 | 3,845,027.38 (3,756,408.90–3,859,413.41) | 3,846,769.75 (3,826,527.35–3,868,419.73) | +0.0% | overlap | 3,229,303.69 | 3,208,879.03 | -20,424.66 |
| bodies-pooled | read-chunked-64k/65536 | 3,683,378.14 (3,649,808.19–3,746,074.41) | 3,674,797.24 (3,652,225.49–3,697,055.33) | -0.2% | overlap | 1,628,887.21 | 1,624,884.20 | -4,003.01 |
| bodies-pooled | read-chunked-8k/16384 | 4,769,650.49 (4,723,114.25–4,845,546.44) | 4,794,967.57 (4,730,380.14–4,831,975.78) | +0.5% | overlap | 14,471,221.73 | 14,450,805.92 | -20,415.81 |
| bodies-pooled | read-chunked-8k/65536 | 4,794,329.52 (4,764,826.86–4,869,232.88) | 4,770,185.13 (4,754,550.66–4,811,080.51) | -0.5% | overlap | 14,471,214.73 | 14,450,779.14 | -20,435.59 |
| bodies-pooled | read-length/16384 | 3,356,025.34 (3,331,177.73–3,436,540.69) | 3,325,373.38 (3,317,106.65–3,390,931.27) | -0.9% | overlap | 1,856,093.72 | 1,839,784.19 | -16,309.53 |
| bodies-pooled | read-length/65536 | 3,235,337.37 (3,169,555.71–3,238,759.34) | 3,162,770.62 (3,152,206.72–3,217,418.65) | -2.2% | overlap | 467,429.42 | 463,431.28 | -3,998.14 |
| bodies-pooled | respond-owned/1024 | 450.98 (445.29–457.12) | 448.30 (444.84–470.83) | -0.6% | overlap | 4,461.65 | 4,377.72 | -83.93 |
| bodies-pooled | respond-owned/1048576 | 450,346.42 (449,956.28–451,215.03) | 450,154.50 (449,229.71–451,010.49) | -0.0% | overlap | 5,604.08 | 5,570.89 | -33.19 |
| bodies-pooled | respond-owned/16777216 | 3,128,705.96 (3,105,497.23–3,156,867.29) | 3,116,553.59 (3,110,849.70–3,134,347.24) | -0.4% | overlap | 931,931.88 | 931,883.81 | -48.07 |
| bodies-pooled | respond-owned/65536 | 3,001.18 (2,989.04–3,037.63) | 3,009.60 (2,968.90–3,024.12) | +0.3% | overlap | 4,647.03 | 4,608.96 | -38.07 |
| bodies-pooled | respond-shared/1024 | 424.04 (412.14–432.38) | 416.37 (411.63–419.72) | -1.8% | overlap | 4,135.64 | 4,089.64 | -46.00 |
| bodies-pooled | respond-shared/1048576 | 32,704.17 (32,553.22–32,968.46) | 33,077.74 (32,978.23–33,358.38) | +1.1% | apart, worse | 4,796.60 | 4,767.77 | -28.83 |
| bodies-pooled | respond-shared/16777216 | 800,658.01 (794,510.64–808,088.39) | 805,955.02 (797,513.06–814,626.01) | +0.7% | overlap | 13,383.94 | 13,349.99 | -33.95 |
| bodies-pooled | respond-shared/65536 | 1,916.55 (1,899.43–2,011.68) | 1,925.23 (1,896.16–1,958.94) | +0.5% | overlap | 4,210.86 | 4,182.84 | -28.02 |
| bodies-pooled | respond-static/1024 | 421.80 (412.09–426.68) | 419.38 (405.18–435.67) | -0.6% | overlap | 4,139.66 | 4,079.64 | -60.02 |
| bodies-pooled | respond-static/1048576 | 33,027.74 (32,736.17–34,204.77) | 33,437.30 (32,633.18–34,356.53) | +1.2% | overlap | 4,777.45 | 4,734.95 | -42.50 |
| bodies-pooled | respond-static/16777216 | 804,490.48 (795,793.80–807,444.04) | 805,593.34 (804,626.30–825,796.22) | +0.1% | overlap | 13,344.81 | 13,331.68 | -13.13 |
| bodies-pooled | respond-static/65536 | 1,897.08 (1,868.04–1,942.81) | 1,922.16 (1,867.14–1,932.91) | +1.3% | overlap | 4,195.92 | 4,165.84 | -30.08 |
| bodies-pooled | small-chunked-each/1024 | 6,755.18 (6,295.00–8,404.38) | 8,246.46 (6,400.09–8,796.44) | +22.1% | overlap | 7,389.38 | 7,454.68 | +65.30 |
| bodies-pooled | small-chunked-kept/1024 | 624.51 (621.52–642.95) | 629.76 (625.30–634.92) | +0.8% | overlap | 5,248.54 | 5,317.11 | +68.57 |
| bodies-pooled | small-length-each/1024 | 6,319.43 (6,132.71–8,052.20) | 6,062.20 (6,028.70–8,132.51) | -4.1% | overlap | 6,242.54 | 6,274.54 | +32.00 |
| bodies-pooled | small-length-kept/1024 | 494.65 (493.77–504.17) | 509.47 (501.67–516.23) | +3.0% | overlap | 4,099.65 | 4,149.37 | +49.72 |
| fanout | adopted/1024/1 | 32.11 (32.05–32.83) | 32.51 (32.42–33.51) | +1.2% | overlap | 416.00 | 411.00 | -5.00 |
| fanout | adopted/1024/16 | 38.31 (38.13–38.80) | 38.73 (38.49–39.56) | +1.1% | overlap | 359.75 | 356.63 | -3.12 |
| fanout | adopted/1024/256 | 53.78 (52.72–54.02) | 54.34 (53.88–54.82) | +1.0% | overlap | 356.11 | 353.11 | -3.00 |
| fanout | adopted/1048576/1 | 37.01 (36.87–37.30) | 41.58 (41.48–41.85) | +12.3% | apart, worse | 356.09 | 376.08 | +19.99 |
| fanout | adopted/1048576/16 | 33.02 (32.90–33.29) | 37.94 (37.79–38.10) | +14.9% | apart, worse | 299.84 | 321.70 | +21.86 |
| fanout | adopted/1048576/256 | 33.12 (32.92–33.73) | 37.68 (37.65–38.19) | +13.8% | apart, worse | 293.26 | 315.25 | +21.99 |
| fanout | adopted/125/1 | 27.40 (27.30–30.18) | 23.06 (22.91–23.10) | -15.8% | apart, better | 312.00 | 307.00 | -5.00 |
| fanout | adopted/125/16 | 23.06 (22.89–23.51) | 22.93 (22.29–24.08) | -0.6% | overlap | 255.75 | 252.63 | -3.12 |
| fanout | adopted/125/256 | 24.01 (23.84–24.56) | 25.49 (25.33–25.73) | +6.2% | apart, worse | 252.23 | 249.23 | -3.00 |
| fanout | adopted/16/1 | 21.90 (21.85–22.15) | 22.25 (22.16–23.05) | +1.6% | apart, worse | 301.00 | 296.00 | -5.00 |
| fanout | adopted/16/16 | 18.14 (17.84–18.46) | 18.41 (18.24–18.60) | +1.5% | overlap | 244.75 | 241.63 | -3.12 |
| fanout | adopted/16/256 | 19.19 (19.10–19.76) | 21.42 (20.92–21.88) | +11.6% | apart, worse | 241.23 | 238.23 | -3.00 |
| fanout | adopted/16384/1 | 35.93 (35.79–36.97) | 39.13 (39.01–40.47) | +8.9% | apart, worse | 348.06 | 368.06 | +20.00 |
| fanout | adopted/16384/16 | 32.19 (32.16–32.37) | 35.94 (35.60–36.28) | +11.6% | apart, worse | 291.81 | 313.69 | +21.88 |
| fanout | adopted/16384/256 | 31.85 (31.68–32.36) | 36.50 (35.90–38.33) | +14.6% | apart, worse | 288.30 | 310.29 | +21.99 |
| fanout | adopted/2049/1 | 36.85 (35.89–37.35) | 39.20 (39.06–40.68) | +6.4% | apart, worse | 348.01 | 368.01 | +20.00 |
| fanout | adopted/2049/16 | 31.83 (31.76–32.88) | 35.85 (35.74–36.79) | +12.6% | apart, worse | 291.76 | 313.63 | +21.87 |
| fanout | adopted/2049/256 | 32.00 (31.64–32.30) | 36.41 (36.07–37.64) | +13.8% | apart, worse | 288.24 | 310.23 | +21.99 |
| fanout | adopted/2050/1 | 35.79 (35.68–36.13) | 39.25 (39.00–39.52) | +9.7% | apart, worse | 348.01 | 368.01 | +20.00 |
| fanout | adopted/2050/16 | 31.95 (31.69–45.84) | 35.82 (35.65–37.11) | +12.1% | overlap | 291.76 | 313.63 | +21.87 |
| fanout | adopted/2050/256 | 31.56 (31.48–31.62) | 36.31 (35.92–36.88) | +15.1% | apart, worse | 288.24 | 310.23 | +21.99 |
| fanout | adopted/65536/1 | 36.82 (36.52–37.03) | 40.22 (39.90–40.51) | +9.2% | apart, worse | 352.26 | 372.25 | +19.99 |
| fanout | adopted/65536/16 | 33.31 (32.72–35.20) | 36.74 (36.31–37.94) | +10.3% | apart, worse | 296.01 | 317.88 | +21.87 |
| fanout | adopted/65536/256 | 32.84 (32.60–33.63) | 36.83 (36.66–37.43) | +12.1% | apart, worse | 292.49 | 314.48 | +21.99 |
| fanout | assembled/1024/1 | 32.69 (32.40–34.56) | 32.22 (32.11–32.83) | -1.4% | overlap | 416.00 | 411.00 | -5.00 |
| fanout | assembled/1024/16 | 38.57 (38.55–41.69) | 38.64 (38.56–39.39) | +0.2% | overlap | 359.75 | 356.63 | -3.12 |
| fanout | assembled/1024/256 | 53.46 (53.19–54.06) | 53.69 (53.44–53.89) | +0.4% | overlap | 356.11 | 353.11 | -3.00 |
| fanout | assembled/1048576/1 | 37.44 (36.91–38.42) | 41.52 (41.47–43.14) | +10.9% | apart, worse | 356.09 | 376.08 | +19.99 |
| fanout | assembled/1048576/16 | 33.17 (33.04–33.54) | 37.85 (37.66–38.28) | +14.1% | apart, worse | 299.84 | 321.70 | +21.86 |
| fanout | assembled/1048576/256 | 32.82 (32.66–33.15) | 37.99 (37.89–38.47) | +15.8% | apart, worse | 293.26 | 315.25 | +21.99 |
| fanout | assembled/125/1 | 22.51 (22.39–22.58) | 23.12 (22.91–23.24) | +2.7% | apart, worse | 312.00 | 307.00 | -5.00 |
| fanout | assembled/125/16 | 22.93 (22.04–23.71) | 22.95 (22.65–23.29) | +0.1% | overlap | 255.75 | 252.63 | -3.12 |
| fanout | assembled/125/256 | 23.99 (23.72–24.17) | 25.75 (25.27–26.43) | +7.3% | apart, worse | 252.23 | 249.23 | -3.00 |
| fanout | assembled/16/1 | 22.06 (21.86–22.76) | 22.23 (22.10–22.51) | +0.8% | overlap | 301.00 | 296.00 | -5.00 |
| fanout | assembled/16/16 | 17.81 (17.77–18.04) | 19.11 (18.97–19.20) | +7.3% | apart, worse | 244.75 | 241.63 | -3.12 |
| fanout | assembled/16/256 | 19.32 (19.20–19.39) | 21.15 (20.70–21.32) | +9.5% | apart, worse | 241.23 | 238.23 | -3.00 |
| fanout | assembled/16384/1 | 35.88 (35.80–36.14) | 39.16 (38.97–40.55) | +9.1% | apart, worse | 348.06 | 368.06 | +20.00 |
| fanout | assembled/16384/16 | 32.29 (32.09–32.59) | 35.72 (35.62–36.19) | +10.6% | apart, worse | 291.81 | 313.69 | +21.88 |
| fanout | assembled/16384/256 | 31.86 (31.60–32.01) | 36.54 (35.85–36.68) | +14.7% | apart, worse | 288.30 | 310.29 | +21.99 |
| fanout | assembled/2049/1 | 36.11 (35.95–37.76) | 38.91 (38.85–39.27) | +7.8% | apart, worse | 348.01 | 368.01 | +20.00 |
| fanout | assembled/2049/16 | 32.22 (31.75–33.08) | 36.14 (35.60–36.50) | +12.2% | apart, worse | 291.76 | 313.63 | +21.87 |
| fanout | assembled/2049/256 | 31.84 (31.63–32.16) | 36.40 (35.96–37.94) | +14.3% | apart, worse | 288.24 | 310.23 | +21.99 |
| fanout | assembled/2050/1 | 36.00 (35.61–36.86) | 39.27 (39.01–39.93) | +9.1% | apart, worse | 348.01 | 368.01 | +20.00 |
| fanout | assembled/2050/16 | 31.95 (31.73–32.41) | 36.04 (35.89–39.33) | +12.8% | apart, worse | 291.76 | 313.63 | +21.87 |
| fanout | assembled/2050/256 | 31.60 (31.57–32.49) | 36.37 (36.22–36.79) | +15.1% | apart, worse | 288.24 | 310.23 | +21.99 |
| fanout | assembled/65536/1 | 37.21 (36.49–38.91) | 39.94 (39.89–41.29) | +7.3% | apart, worse | 352.26 | 372.25 | +19.99 |
| fanout | assembled/65536/16 | 33.06 (32.87–33.15) | 36.50 (36.40–37.91) | +10.4% | apart, worse | 296.01 | 317.88 | +21.87 |
| fanout | assembled/65536/256 | 32.92 (32.53–33.16) | 36.93 (36.74–37.20) | +12.2% | apart, worse | 292.49 | 314.48 | +21.99 |
| fanout | built/1024/1 | 32.21 (32.08–32.55) | 32.49 (32.37–33.40) | +0.9% | overlap | 416.00 | 411.00 | -5.00 |
| fanout | built/1024/16 | 38.15 (37.62–38.75) | 38.84 (38.59–39.10) | +1.8% | overlap | 359.75 | 356.63 | -3.12 |
| fanout | built/1024/256 | 53.36 (52.79–53.63) | 53.84 (53.28–54.72) | +0.9% | overlap | 356.11 | 353.11 | -3.00 |
| fanout | built/1048576/1 | 37.69 (37.52–37.79) | 42.62 (41.54–42.70) | +13.1% | apart, worse | 362.09 | 382.08 | +19.99 |
| fanout | built/1048576/16 | 33.38 (33.31–40.11) | 37.78 (37.75–37.93) | +13.2% | overlap | 305.84 | 327.70 | +21.86 |
| fanout | built/1048576/256 | 33.87 (33.27–34.81) | 38.09 (37.86–39.05) | +12.5% | apart, worse | 299.26 | 321.25 | +21.99 |
| fanout | built/125/1 | 22.49 (22.36–22.81) | 22.99 (22.86–23.16) | +2.2% | apart, worse | 312.00 | 307.00 | -5.00 |
| fanout | built/125/16 | 23.69 (23.06–23.98) | 24.34 (24.10–25.12) | +2.7% | apart, worse | 255.75 | 252.63 | -3.12 |
| fanout | built/125/256 | 23.65 (23.59–24.16) | 25.29 (25.20–26.06) | +6.9% | apart, worse | 252.23 | 249.23 | -3.00 |
| fanout | built/16/1 | 21.95 (21.89–22.06) | 22.17 (22.14–22.26) | +1.0% | apart, worse | 301.00 | 296.00 | -5.00 |
| fanout | built/16/16 | 18.04 (17.72–18.26) | 18.48 (18.24–18.70) | +2.4% | overlap | 244.75 | 241.63 | -3.12 |
| fanout | built/16/256 | 19.39 (19.28–19.71) | 21.07 (20.88–21.21) | +8.7% | apart, worse | 241.23 | 238.23 | -3.00 |
| fanout | built/16384/1 | 36.39 (36.18–39.44) | 41.01 (40.95–41.49) | +12.7% | apart, worse | 354.06 | 374.06 | +20.00 |
| fanout | built/16384/16 | 32.91 (32.71–33.55) | 37.48 (37.40–37.95) | +13.9% | apart, worse | 297.81 | 319.69 | +21.88 |
| fanout | built/16384/256 | 32.83 (32.37–33.66) | 38.16 (37.79–38.58) | +16.2% | apart, worse | 294.30 | 316.29 | +21.99 |
| fanout | built/2049/1 | 36.21 (36.15–36.43) | 40.99 (40.95–41.67) | +13.2% | apart, worse | 354.01 | 374.01 | +20.00 |
| fanout | built/2049/16 | 33.11 (32.77–35.37) | 37.87 (37.58–38.10) | +14.4% | apart, worse | 297.76 | 319.63 | +21.87 |
| fanout | built/2049/256 | 32.68 (32.25–32.82) | 38.10 (37.74–38.72) | +16.6% | apart, worse | 294.24 | 316.23 | +21.99 |
| fanout | built/2050/1 | 36.62 (36.33–36.96) | 40.99 (40.77–42.02) | +11.9% | apart, worse | 354.01 | 374.01 | +20.00 |
| fanout | built/2050/16 | 33.05 (32.74–33.60) | 37.36 (37.34–37.39) | +13.0% | apart, worse | 297.76 | 319.63 | +21.87 |
| fanout | built/2050/256 | 32.72 (32.35–33.49) | 38.08 (37.85–39.55) | +16.4% | apart, worse | 294.24 | 316.23 | +21.99 |
| fanout | built/65536/1 | 37.43 (37.25–37.81) | 42.03 (41.77–42.55) | +12.3% | apart, worse | 358.26 | 378.25 | +19.99 |
| fanout | built/65536/16 | 33.31 (33.29–33.83) | 38.11 (38.06–38.48) | +14.4% | apart, worse | 302.01 | 323.88 | +21.87 |
| fanout | built/65536/256 | 33.35 (33.04–36.63) | 38.43 (37.97–38.70) | +15.2% | apart, worse | 298.49 | 320.48 | +21.99 |
| fanout | copy/1024/1 | 32.46 (32.21–32.60) | 32.86 (32.28–33.49) | +1.2% | overlap | 412.00 | 407.00 | -5.00 |
| fanout | copy/1024/16 | 39.01 (38.71–41.08) | 39.86 (39.07–41.44) | +2.2% | overlap | 352.94 | 349.82 | -3.12 |
| fanout | copy/1024/256 | 53.96 (53.54–54.57) | 54.51 (54.05–56.62) | +1.0% | overlap | 349.12 | 346.12 | -3.00 |
| fanout | copy/1048576/1 | 421,240.77 (419,702.76–428,314.70) | 422,229.66 (419,792.87–426,601.66) | +0.2% | overlap | 1,213.96 | 1,141.73 | -72.23 |
| fanout | copy/1048576/16 | 423,302.55 (421,861.87–425,513.76) | 425,435.43 (422,439.44–427,857.74) | +0.5% | overlap | 1,154.11 | 1,083.85 | -70.26 |
| fanout | copy/1048576/256 | 426,768.10 (425,135.70–427,362.09) | 428,800.04 (424,638.69–432,708.87) | +0.5% | overlap | 1,148.93 | 1,078.98 | -69.95 |
| fanout | copy/125/1 | 22.45 (22.37–24.33) | 35.57 (34.62–37.26) | +58.4% | apart, worse | 308.00 | 303.00 | -5.00 |
| fanout | copy/125/16 | 21.22 (21.00–21.64) | 23.64 (23.45–24.61) | +11.4% | apart, worse | 248.94 | 245.81 | -3.13 |
| fanout | copy/125/256 | 23.62 (23.52–23.79) | 25.53 (25.10–25.97) | +8.1% | apart, worse | 245.25 | 242.24 | -3.01 |
| fanout | copy/16/1 | 21.93 (21.88–22.21) | 22.42 (22.37–23.71) | +2.2% | apart, worse | 297.00 | 292.00 | -5.00 |
| fanout | copy/16/16 | 17.87 (17.70–17.94) | 18.76 (18.46–19.61) | +5.0% | apart, worse | 237.94 | 234.81 | -3.13 |
| fanout | copy/16/256 | 19.71 (19.09–19.97) | 21.44 (21.18–21.91) | +8.8% | apart, worse | 234.25 | 231.24 | -3.01 |
| fanout | copy/16384/1 | 315.87 (307.62–323.04) | 290.33 (287.77–297.97) | -8.1% | apart, better | 319.06 | 314.06 | -5.00 |
| fanout | copy/16384/16 | 362.57 (359.99–364.27) | 361.25 (357.28–367.58) | -0.4% | overlap | 260.00 | 256.88 | -3.12 |
| fanout | copy/16384/256 | 384.88 (378.37–391.56) | 384.36 (379.23–398.23) | -0.1% | overlap | 256.31 | 253.30 | -3.01 |
| fanout | copy/2049/1 | 40.42 (40.24–41.89) | 40.10 (39.93–40.75) | -0.8% | overlap | 508.01 | 503.01 | -5.00 |
| fanout | copy/2049/16 | 58.97 (57.70–59.77) | 59.32 (58.55–60.59) | +0.6% | overlap | 448.95 | 445.82 | -3.13 |
| fanout | copy/2049/256 | 81.28 (80.55–82.23) | 84.95 (83.95–85.53) | +4.5% | apart, worse | 445.13 | 442.12 | -3.01 |
| fanout | copy/2050/1 | 40.31 (40.21–40.82) | 40.09 (39.97–40.44) | -0.5% | overlap | 508.01 | 503.01 | -5.00 |
| fanout | copy/2050/16 | 59.27 (59.05–62.09) | 59.10 (57.81–59.58) | -0.3% | overlap | 448.95 | 445.82 | -3.13 |
| fanout | copy/2050/256 | 81.42 (81.03–82.35) | 84.85 (84.56–85.15) | +4.2% | apart, worse | 445.13 | 442.12 | -3.01 |
| fanout | copy/65536/1 | 1,572.35 (1,526.06–2,411.99) | 1,522.19 (1,503.62–1,605.96) | -3.2% | overlap | 972.26 | 899.26 | -73.00 |
| fanout | copy/65536/16 | 1,728.77 (1,716.01–1,738.13) | 1,736.40 (1,722.77–1,748.64) | +0.4% | overlap | 1,078.20 | 1,007.07 | -71.13 |
| fanout | copy/65536/256 | 2,858.39 (2,833.67–2,913.33) | 2,864.21 (2,855.56–2,908.46) | +0.2% | overlap | 1,234.22 | 1,164.00 | -70.22 |
| fanout | direct/1024/1 | 32.22 (32.16–32.30) | 32.49 (32.48–32.93) | +0.8% | apart, worse | 424.00 | 419.00 | -5.00 |
| fanout | direct/1024/16 | 38.85 (38.07–40.08) | 39.13 (38.82–40.47) | +0.7% | overlap | 361.19 | 358.07 | -3.12 |
| fanout | direct/1024/256 | 53.82 (52.16–54.16) | 53.86 (53.47–54.68) | +0.1% | overlap | 357.14 | 354.13 | -3.01 |
| fanout | direct/1048576/1 | 416,532.58 (415,720.40–420,232.55) | 417,586.27 (416,241.81–419,953.07) | +0.3% | overlap | 1,225.12 | 1,151.95 | -73.17 |
| fanout | direct/1048576/16 | 419,302.73 (416,636.61–426,482.69) | 418,183.94 (417,245.15–420,231.82) | -0.3% | overlap | 1,162.57 | 1,091.09 | -71.48 |
| fanout | direct/1048576/256 | 423,725.91 (423,481.66–425,148.34) | 423,600.62 (422,381.32–424,379.26) | -0.0% | overlap | 1,154.87 | 1,084.54 | -70.33 |
| fanout | direct/125/1 | 27.40 (27.32–27.78) | 22.94 (22.91–23.95) | -16.3% | apart, better | 320.00 | 315.00 | -5.00 |
| fanout | direct/125/16 | 23.39 (23.15–24.11) | 22.59 (22.40–22.82) | -3.4% | apart, better | 257.19 | 254.06 | -3.13 |
| fanout | direct/125/256 | 23.95 (23.73–24.22) | 25.70 (25.65–25.89) | +7.3% | apart, worse | 253.26 | 250.25 | -3.01 |
| fanout | direct/16/1 | 21.92 (21.89–22.42) | 22.40 (22.35–23.04) | +2.2% | overlap | 309.00 | 304.00 | -5.00 |
| fanout | direct/16/16 | 18.12 (17.96–18.77) | 18.90 (18.65–19.25) | +4.3% | overlap | 246.19 | 243.06 | -3.13 |
| fanout | direct/16/256 | 19.65 (19.45–20.34) | 21.19 (20.98–21.30) | +7.8% | apart, worse | 242.26 | 239.25 | -3.01 |
| fanout | direct/16384/1 | 317.42 (309.49–322.71) | 317.39 (306.89–320.61) | -0.0% | overlap | 331.06 | 326.06 | -5.00 |
| fanout | direct/16384/16 | 369.67 (361.31–381.09) | 369.50 (365.71–398.58) | -0.0% | overlap | 268.25 | 265.13 | -3.12 |
| fanout | direct/16384/256 | 387.86 (385.29–397.06) | 386.51 (383.53–401.09) | -0.3% | overlap | 264.33 | 261.32 | -3.01 |
| fanout | direct/2049/1 | 40.61 (40.28–41.08) | 40.58 (40.04–41.32) | -0.1% | overlap | 520.01 | 515.01 | -5.00 |
| fanout | direct/2049/16 | 56.76 (54.85–58.93) | 59.27 (58.02–60.63) | +4.4% | overlap | 457.20 | 454.07 | -3.13 |
| fanout | direct/2049/256 | 82.07 (81.40–82.42) | 84.93 (84.39–85.08) | +3.5% | apart, worse | 453.14 | 450.14 | -3.00 |
| fanout | direct/2050/1 | 40.50 (40.32–40.85) | 40.31 (40.06–41.47) | -0.5% | overlap | 520.01 | 515.01 | -5.00 |
| fanout | direct/2050/16 | 57.19 (54.23–58.04) | 58.43 (58.20–60.01) | +2.2% | apart, worse | 457.20 | 454.07 | -3.13 |
| fanout | direct/2050/256 | 81.59 (81.43–82.34) | 84.89 (84.57–86.50) | +4.0% | apart, worse | 453.15 | 450.14 | -3.01 |
| fanout | direct/65536/1 | 1,543.84 (1,532.21–1,613.33) | 1,557.77 (1,529.45–1,684.71) | +0.9% | overlap | 1,029.25 | 956.26 | -72.99 |
| fanout | direct/65536/16 | 1,735.95 (1,722.69–1,813.34) | 1,722.67 (1,717.78–1,734.49) | -0.8% | overlap | 1,085.44 | 1,014.32 | -71.12 |
| fanout | direct/65536/256 | 2,880.74 (2,857.62–2,898.98) | 2,906.46 (2,856.49–2,924.20) | +0.9% | overlap | 1,241.58 | 1,170.66 | -70.92 |
| fanout | shared/1024/1 | 32.13 (32.07–32.50) | 32.78 (32.38–33.20) | +2.0% | overlap | 423.00 | 418.00 | -5.00 |
| fanout | shared/1024/16 | 38.40 (37.94–39.15) | 38.73 (38.33–39.75) | +0.9% | overlap | 360.19 | 357.07 | -3.12 |
| fanout | shared/1024/256 | 53.36 (53.22–53.72) | 53.55 (53.37–53.96) | +0.4% | overlap | 356.14 | 353.13 | -3.01 |
| fanout | shared/1048576/1 | 37.73 (37.26–38.11) | 42.47 (41.90–42.97) | +12.6% | apart, worse | 363.09 | 383.08 | +19.99 |
| fanout | shared/1048576/16 | 33.87 (33.22–36.79) | 37.71 (37.65–38.71) | +11.3% | apart, worse | 300.28 | 322.14 | +21.86 |
| fanout | shared/1048576/256 | 33.07 (32.56–33.94) | 38.01 (37.69–38.19) | +14.9% | apart, worse | 293.29 | 315.27 | +21.98 |
| fanout | shared/125/1 | 27.40 (27.29–28.16) | 22.93 (22.86–23.41) | -16.3% | apart, better | 319.00 | 314.00 | -5.00 |
| fanout | shared/125/16 | 23.19 (23.01–23.59) | 22.41 (22.20–23.41) | -3.4% | overlap | 256.19 | 253.06 | -3.13 |
| fanout | shared/125/256 | 23.72 (23.60–24.24) | 25.45 (25.32–26.70) | +7.3% | apart, worse | 252.26 | 249.25 | -3.01 |
| fanout | shared/16/1 | 21.99 (21.96–22.26) | 22.46 (22.18–22.67) | +2.1% | overlap | 308.00 | 303.00 | -5.00 |
| fanout | shared/16/16 | 17.80 (17.69–18.24) | 18.36 (18.21–18.73) | +3.1% | overlap | 245.19 | 242.06 | -3.13 |
| fanout | shared/16/256 | 19.49 (19.47–19.52) | 20.93 (20.46–20.99) | +7.4% | apart, worse | 241.26 | 238.25 | -3.01 |
| fanout | shared/16384/1 | 36.05 (35.97–36.21) | 39.57 (39.19–39.88) | +9.8% | apart, worse | 355.06 | 375.06 | +20.00 |
| fanout | shared/16384/16 | 32.21 (32.15–32.99) | 35.81 (35.67–36.20) | +11.2% | apart, worse | 292.25 | 314.13 | +21.88 |
| fanout | shared/16384/256 | 32.01 (31.61–32.45) | 36.52 (36.46–36.73) | +14.1% | apart, worse | 288.33 | 310.32 | +21.99 |
| fanout | shared/2049/1 | 35.82 (35.74–36.03) | 39.20 (38.25–39.69) | +9.4% | apart, worse | 355.01 | 375.01 | +20.00 |
| fanout | shared/2049/16 | 31.81 (31.63–32.20) | 35.87 (35.66–36.69) | +12.8% | apart, worse | 292.20 | 314.07 | +21.87 |
| fanout | shared/2049/256 | 32.00 (31.67–32.57) | 36.56 (35.95–36.73) | +14.3% | apart, worse | 288.27 | 310.26 | +21.99 |
| fanout | shared/2050/1 | 36.11 (35.82–36.63) | 39.38 (39.13–39.97) | +9.1% | apart, worse | 355.01 | 375.01 | +20.00 |
| fanout | shared/2050/16 | 32.21 (31.64–33.40) | 35.75 (35.67–36.23) | +11.0% | apart, worse | 292.20 | 314.07 | +21.87 |
| fanout | shared/2050/256 | 31.93 (31.70–32.19) | 36.53 (36.12–36.64) | +14.4% | apart, worse | 288.27 | 310.26 | +21.99 |
| fanout | shared/65536/1 | 36.90 (36.41–37.12) | 40.30 (39.96–40.71) | +9.2% | apart, worse | 359.26 | 379.25 | +19.99 |
| fanout | shared/65536/16 | 32.81 (32.65–33.70) | 36.76 (36.27–37.03) | +12.0% | apart, worse | 296.44 | 318.32 | +21.88 |
| fanout | shared/65536/256 | 32.70 (32.67–32.86) | 37.01 (36.83–39.65) | +13.2% | apart, worse | 292.52 | 314.51 | +21.99 |
| fanout-http1 | adopted/1048576/1 | 90.43 (90.20–95.10) | 93.95 (93.01–96.45) | +3.9% | overlap | – | – | – |
| fanout-http1 | adopted/1048576/16 | 86.68 (86.10–87.13) | 90.29 (89.96–91.46) | +4.2% | apart, worse | – | – | – |
| fanout-http1 | adopted/1048576/256 | 88.09 (87.92–88.74) | 92.03 (91.48–93.13) | +4.5% | apart, worse | – | – | – |
| fanout-http1 | adopted/16384/1 | 89.87 (89.63–91.38) | 93.22 (92.42–95.60) | +3.7% | apart, worse | – | – | – |
| fanout-http1 | adopted/16384/16 | 87.06 (86.40–88.42) | 89.75 (89.52–90.21) | +3.1% | apart, worse | – | – | – |
| fanout-http1 | adopted/16384/256 | 88.02 (87.58–89.44) | 92.42 (91.83–93.44) | +5.0% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/1 | 91.59 (89.67–92.18) | 94.51 (92.69–96.14) | +3.2% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/16 | 87.18 (85.77–88.28) | 89.98 (89.33–93.53) | +3.2% | apart, worse | – | – | – |
| fanout-http1 | adopted/2049/256 | 87.91 (87.65–89.12) | 92.48 (91.76–94.02) | +5.2% | apart, worse | – | – | – |
| fanout-http1 | adopted/2050/1 | 91.47 (90.19–91.70) | 94.32 (92.46–96.64) | +3.1% | apart, worse | – | – | – |
| fanout-http1 | adopted/2050/16 | 87.18 (85.59–88.22) | 90.03 (89.35–92.50) | +3.3% | apart, worse | – | – | – |
| fanout-http1 | adopted/2050/256 | 88.68 (87.32–89.79) | 92.07 (91.81–93.41) | +3.8% | apart, worse | – | – | – |
| fanout-http1 | adopted/65536/1 | 90.30 (90.02–92.10) | 94.18 (92.97–96.56) | +4.3% | apart, worse | – | – | – |
| fanout-http1 | adopted/65536/16 | 87.03 (86.01–94.82) | 90.48 (90.11–92.23) | +4.0% | overlap | – | – | – |
| fanout-http1 | adopted/65536/256 | 88.51 (87.85–91.62) | 92.96 (92.38–94.05) | +5.0% | apart, worse | – | – | – |
| fanout-http1 | assembled/1048576/1 | 92.92 (91.05–94.29) | 94.53 (93.49–96.72) | +1.7% | overlap | – | – | – |
| fanout-http1 | assembled/1048576/16 | 87.90 (87.39–90.00) | 90.43 (90.02–91.69) | +2.9% | apart, worse | – | – | – |
| fanout-http1 | assembled/1048576/256 | 88.34 (87.50–91.80) | 92.41 (91.53–94.07) | +4.6% | overlap | – | – | – |
| fanout-http1 | assembled/16384/1 | 92.65 (89.97–94.59) | 92.75 (92.56–96.12) | +0.1% | overlap | – | – | – |
| fanout-http1 | assembled/16384/16 | 86.68 (86.13–93.72) | 90.71 (89.41–91.17) | +4.6% | overlap | – | – | – |
| fanout-http1 | assembled/16384/256 | 87.57 (87.40–89.05) | 92.78 (91.65–98.80) | +5.9% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/1 | 91.25 (89.80–98.74) | 92.83 (92.36–96.63) | +1.7% | overlap | – | – | – |
| fanout-http1 | assembled/2049/16 | 86.33 (86.19–88.19) | 92.58 (89.46–93.21) | +7.2% | apart, worse | – | – | – |
| fanout-http1 | assembled/2049/256 | 87.99 (87.19–92.00) | 91.88 (91.72–92.21) | +4.4% | overlap | – | – | – |
| fanout-http1 | assembled/2050/1 | 90.86 (89.62–93.77) | 92.62 (92.29–96.40) | +1.9% | overlap | – | – | – |
| fanout-http1 | assembled/2050/16 | 87.12 (86.09–88.40) | 90.02 (89.54–91.42) | +3.3% | apart, worse | – | – | – |
| fanout-http1 | assembled/2050/256 | 87.79 (87.33–89.00) | 92.03 (91.72–92.79) | +4.8% | apart, worse | – | – | – |
| fanout-http1 | assembled/65536/1 | 90.90 (90.04–94.75) | 93.03 (92.73–96.44) | +2.3% | overlap | – | – | – |
| fanout-http1 | assembled/65536/16 | 86.51 (86.27–87.71) | 90.45 (89.86–92.56) | +4.6% | apart, worse | – | – | – |
| fanout-http1 | assembled/65536/256 | 87.96 (87.48–88.95) | 92.83 (92.30–93.73) | +5.5% | apart, worse | – | – | – |
| fanout-http1 | built/1048576/1 | 92.85 (92.61–98.60) | 93.33 (93.07–94.15) | +0.5% | overlap | – | – | – |
| fanout-http1 | built/1048576/16 | 89.13 (88.82–91.78) | 90.41 (89.95–91.32) | +1.4% | overlap | – | – | – |
| fanout-http1 | built/1048576/256 | 91.90 (89.66–92.90) | 92.69 (91.76–93.20) | +0.9% | overlap | – | – | – |
| fanout-http1 | built/16384/1 | 91.15 (90.94–91.64) | 93.50 (92.55–93.79) | +2.6% | apart, worse | – | – | – |
| fanout-http1 | built/16384/16 | 88.06 (87.56–88.62) | 89.98 (89.62–91.03) | +2.2% | apart, worse | – | – | – |
| fanout-http1 | built/16384/256 | 89.46 (88.95–89.99) | 92.46 (92.18–92.89) | +3.4% | apart, worse | – | – | – |
| fanout-http1 | built/2049/1 | 92.26 (91.15–93.33) | 92.78 (92.53–94.11) | +0.6% | overlap | – | – | – |
| fanout-http1 | built/2049/16 | 87.89 (87.35–89.09) | 89.89 (89.68–90.25) | +2.3% | apart, worse | – | – | – |
| fanout-http1 | built/2049/256 | 89.69 (89.17–91.87) | 92.46 (91.94–92.94) | +3.1% | apart, worse | – | – | – |
| fanout-http1 | built/2050/1 | 93.45 (91.12–93.87) | 92.99 (92.77–93.79) | -0.5% | overlap | – | – | – |
| fanout-http1 | built/2050/16 | 88.07 (87.38–90.12) | 90.20 (89.53–90.55) | +2.4% | overlap | – | – | – |
| fanout-http1 | built/2050/256 | 89.47 (89.19–90.65) | 93.15 (92.35–95.33) | +4.1% | apart, worse | – | – | – |
| fanout-http1 | built/65536/1 | 92.50 (91.93–94.33) | 93.31 (92.91–95.77) | +0.9% | overlap | – | – | – |
| fanout-http1 | built/65536/16 | 88.50 (88.21–89.19) | 90.45 (89.70–91.40) | +2.2% | apart, worse | – | – | – |
| fanout-http1 | built/65536/256 | 91.29 (89.59–94.04) | 93.27 (92.82–95.72) | +2.2% | overlap | – | – | – |
| fanout-http1 | copy/1048576/1 | 421,756.99 (420,195.71–425,679.31) | 422,328.00 (421,239.74–422,854.91) | +0.1% | overlap | – | – | – |
| fanout-http1 | copy/1048576/16 | 424,914.56 (422,605.46–427,020.61) | 423,204.19 (421,537.98–428,749.08) | -0.4% | overlap | – | – | – |
| fanout-http1 | copy/1048576/256 | 427,117.49 (425,810.02–432,251.13) | 426,578.54 (425,089.29–428,948.79) | -0.1% | overlap | – | – | – |
| fanout-http1 | copy/16384/1 | 322.51 (319.18–327.94) | 306.83 (302.99–308.62) | -4.9% | apart, better | – | – | – |
| fanout-http1 | copy/16384/16 | 417.43 (412.52–421.52) | 389.72 (386.17–398.28) | -6.6% | apart, better | – | – | – |
| fanout-http1 | copy/16384/256 | 491.84 (485.94–495.18) | 494.96 (482.31–499.71) | +0.6% | overlap | – | – | – |
| fanout-http1 | copy/2049/1 | 99.80 (98.51–104.95) | 97.53 (97.19–100.51) | -2.3% | overlap | – | – | – |
| fanout-http1 | copy/2049/16 | 111.71 (110.93–113.03) | 109.70 (109.10–113.07) | -1.8% | overlap | – | – | – |
| fanout-http1 | copy/2049/256 | 142.72 (141.64–146.22) | 141.10 (139.61–141.90) | -1.1% | overlap | – | – | – |
| fanout-http1 | copy/2050/1 | 99.39 (98.64–100.68) | 97.81 (97.10–99.17) | -1.6% | overlap | – | – | – |
| fanout-http1 | copy/2050/16 | 111.87 (111.44–113.07) | 111.73 (109.40–115.54) | -0.1% | overlap | – | – | – |
| fanout-http1 | copy/2050/256 | 141.27 (140.88–141.84) | 142.21 (141.55–142.95) | +0.7% | overlap | – | – | – |
| fanout-http1 | copy/65536/1 | 1,537.69 (1,466.56–1,563.35) | 1,561.35 (1,549.72–1,625.14) | +1.5% | overlap | – | – | – |
| fanout-http1 | copy/65536/16 | 1,804.88 (1,791.02–1,815.89) | 1,728.55 (1,718.31–1,793.54) | -4.2% | overlap | – | – | – |
| fanout-http1 | copy/65536/256 | 2,980.54 (2,951.19–2,983.87) | 2,971.10 (2,960.66–2,999.32) | -0.3% | overlap | – | – | – |
| fanout-http1 | direct/1048576/1 | 417,251.44 (415,458.78–419,538.16) | 417,057.67 (415,282.53–419,481.71) | -0.0% | overlap | – | – | – |
| fanout-http1 | direct/1048576/16 | 418,909.15 (418,053.82–420,801.51) | 421,883.47 (417,987.61–424,320.84) | +0.7% | overlap | – | – | – |
| fanout-http1 | direct/1048576/256 | 423,655.73 (421,941.38–428,607.01) | 422,728.25 (420,605.54–425,672.37) | -0.2% | overlap | – | – | – |
| fanout-http1 | direct/16384/1 | 423.66 (415.96–432.26) | 415.53 (405.72–428.67) | -1.9% | overlap | – | – | – |
| fanout-http1 | direct/16384/16 | 466.12 (458.48–467.18) | 467.14 (463.12–483.24) | +0.2% | overlap | – | – | – |
| fanout-http1 | direct/16384/256 | 496.33 (486.54–498.52) | 497.77 (494.31–500.97) | +0.3% | overlap | – | – | – |
| fanout-http1 | direct/2049/1 | 98.54 (98.20–99.93) | 98.56 (97.31–99.26) | +0.0% | overlap | – | – | – |
| fanout-http1 | direct/2049/16 | 113.78 (113.34–114.43) | 112.77 (112.59–113.22) | -0.9% | apart, better | – | – | – |
| fanout-http1 | direct/2049/256 | 142.47 (140.85–144.65) | 142.90 (140.22–147.55) | +0.3% | overlap | – | – | – |
| fanout-http1 | direct/2050/1 | 99.51 (98.38–100.16) | 98.14 (97.50–100.65) | -1.4% | overlap | – | – | – |
| fanout-http1 | direct/2050/16 | 114.47 (111.86–116.34) | 112.91 (112.19–114.21) | -1.4% | overlap | – | – | – |
| fanout-http1 | direct/2050/256 | 141.54 (140.97–147.50) | 142.04 (141.85–143.62) | +0.4% | overlap | – | – | – |
| fanout-http1 | direct/65536/1 | 1,645.57 (1,632.33–1,677.59) | 1,620.07 (1,615.75–1,692.32) | -1.5% | overlap | – | – | – |
| fanout-http1 | direct/65536/16 | 1,820.35 (1,812.22–1,841.92) | 1,823.81 (1,806.64–1,833.89) | +0.2% | overlap | – | – | – |
| fanout-http1 | direct/65536/256 | 2,997.75 (2,951.98–3,009.73) | 2,979.91 (2,974.41–3,018.17) | -0.6% | overlap | – | – | – |
| fanout-http1 | shared/1048576/1 | 91.25 (90.25–92.69) | 93.20 (92.69–94.27) | +2.1% | overlap | – | – | – |
| fanout-http1 | shared/1048576/16 | 88.45 (86.49–90.70) | 91.97 (89.94–92.19) | +4.0% | overlap | – | – | – |
| fanout-http1 | shared/1048576/256 | 88.12 (87.62–88.97) | 92.75 (91.11–94.57) | +5.3% | apart, worse | – | – | – |
| fanout-http1 | shared/16384/1 | 90.71 (89.66–99.67) | 93.31 (92.25–94.90) | +2.9% | overlap | – | – | – |
| fanout-http1 | shared/16384/16 | 87.02 (86.39–87.90) | 89.89 (89.50–91.68) | +3.3% | apart, worse | – | – | – |
| fanout-http1 | shared/16384/256 | 87.94 (87.82–89.12) | 92.02 (91.84–97.33) | +4.6% | apart, worse | – | – | – |
| fanout-http1 | shared/2049/1 | 90.91 (89.83–92.49) | 92.88 (92.76–94.64) | +2.2% | apart, worse | – | – | – |
| fanout-http1 | shared/2049/16 | 86.25 (85.95–88.92) | 91.49 (89.29–91.49) | +6.1% | apart, worse | – | – | – |
| fanout-http1 | shared/2049/256 | 88.10 (87.65–90.84) | 93.36 (91.62–95.15) | +6.0% | apart, worse | – | – | – |
| fanout-http1 | shared/2050/1 | 89.92 (89.63–92.41) | 92.81 (92.17–93.46) | +3.2% | overlap | – | – | – |
| fanout-http1 | shared/2050/16 | 86.08 (85.83–86.23) | 90.70 (89.62–91.22) | +5.4% | apart, worse | – | – | – |
| fanout-http1 | shared/2050/256 | 87.64 (87.55–89.39) | 92.56 (91.74–93.42) | +5.6% | apart, worse | – | – | – |
| fanout-http1 | shared/65536/1 | 90.16 (89.82–90.21) | 92.79 (92.42–93.81) | +2.9% | apart, worse | – | – | – |
| fanout-http1 | shared/65536/16 | 87.72 (86.78–89.35) | 90.94 (90.09–97.10) | +3.7% | apart, worse | – | – | – |
| fanout-http1 | shared/65536/256 | 88.53 (87.86–89.97) | 92.31 (91.87–93.55) | +4.3% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/1 | 99.85 (98.81–102.75) | 100.05 (99.57–101.73) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | adopted/1048576/16 | 94.78 (94.47–96.00) | 97.83 (96.57–98.02) | +3.2% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/1048576/256 | 95.85 (94.84–97.35) | 97.95 (97.71–98.95) | +2.2% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/16384/1 | 97.26 (96.69–99.12) | 99.30 (98.03–105.82) | +2.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/16 | 93.72 (92.61–98.82) | 95.05 (94.77–95.12) | +1.4% | overlap | – | – | – |
| fanout-http1-chunked | adopted/16384/256 | 93.82 (93.30–95.01) | 97.43 (96.80–102.90) | +3.8% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/2049/1 | 96.42 (95.98–99.11) | 97.51 (96.91–98.77) | +1.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/16 | 94.30 (92.05–94.78) | 95.10 (94.09–105.69) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2049/256 | 93.29 (92.77–94.37) | 96.50 (96.23–96.96) | +3.4% | apart, worse | – | – | – |
| fanout-http1-chunked | adopted/2050/1 | 96.74 (96.30–98.37) | 99.02 (97.30–104.43) | +2.4% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/16 | 92.19 (92.10–95.32) | 95.03 (94.22–96.20) | +3.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/2050/256 | 93.63 (93.43–97.11) | 96.99 (96.50–98.55) | +3.6% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/1 | 98.57 (97.60–100.95) | 100.14 (98.55–100.17) | +1.6% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/16 | 94.06 (93.27–97.73) | 96.08 (95.31–97.06) | +2.1% | overlap | – | – | – |
| fanout-http1-chunked | adopted/65536/256 | 94.77 (94.37–95.91) | 98.35 (97.50–99.94) | +3.8% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/1048576/1 | 99.54 (98.76–103.71) | 102.05 (99.87–105.67) | +2.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/16 | 95.53 (94.59–97.87) | 97.72 (96.78–102.24) | +2.3% | overlap | – | – | – |
| fanout-http1-chunked | assembled/1048576/256 | 95.55 (94.53–95.99) | 98.03 (97.45–99.08) | +2.6% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/16384/1 | 97.19 (97.05–103.78) | 98.61 (98.33–102.98) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/16 | 93.36 (92.80–94.45) | 95.10 (94.42–96.29) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/16384/256 | 93.82 (93.54–94.62) | 97.92 (96.95–99.14) | +4.4% | apart, worse | – | – | – |
| fanout-http1-chunked | assembled/2049/1 | 97.57 (96.66–97.95) | 97.80 (97.15–102.87) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/16 | 93.81 (93.52–95.19) | 95.56 (94.22–103.19) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2049/256 | 93.30 (92.85–97.47) | 97.40 (96.30–97.56) | +4.4% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/1 | 96.50 (95.91–100.54) | 97.80 (97.03–100.45) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/16 | 92.10 (92.02–94.47) | 96.63 (94.34–102.35) | +4.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/2050/256 | 93.08 (92.77–97.21) | 97.07 (96.43–104.09) | +4.3% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/1 | 98.55 (97.89–100.91) | 99.17 (98.54–100.95) | +0.6% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/16 | 93.97 (93.33–95.73) | 95.78 (95.47–107.88) | +1.9% | overlap | – | – | – |
| fanout-http1-chunked | assembled/65536/256 | 94.46 (93.78–95.28) | 97.90 (97.47–97.93) | +3.6% | apart, worse | – | – | – |
| fanout-http1-chunked | built/1048576/1 | 102.44 (100.20–103.12) | 101.35 (100.61–108.91) | -1.1% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/16 | 96.68 (96.40–98.11) | 98.14 (97.65–98.55) | +1.5% | overlap | – | – | – |
| fanout-http1-chunked | built/1048576/256 | 98.47 (96.53–99.56) | 99.30 (97.96–100.30) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/1 | 98.70 (97.67–100.52) | 99.48 (98.48–101.01) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/16 | 95.12 (94.29–97.33) | 96.20 (95.92–96.71) | +1.1% | overlap | – | – | – |
| fanout-http1-chunked | built/16384/256 | 94.58 (94.48–97.31) | 97.34 (97.22–98.82) | +2.9% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/1 | 97.96 (97.18–100.40) | 99.61 (98.03–101.64) | +1.7% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/16 | 94.09 (93.05–99.64) | 95.42 (94.99–96.95) | +1.4% | overlap | – | – | – |
| fanout-http1-chunked | built/2049/256 | 94.56 (94.14–95.66) | 97.76 (96.65–98.12) | +3.4% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2050/1 | 97.48 (96.77–98.23) | 98.86 (98.80–100.04) | +1.4% | apart, worse | – | – | – |
| fanout-http1-chunked | built/2050/16 | 93.53 (93.28–95.08) | 96.90 (94.90–97.26) | +3.6% | overlap | – | – | – |
| fanout-http1-chunked | built/2050/256 | 95.32 (94.02–95.65) | 97.56 (96.70–98.85) | +2.3% | apart, worse | – | – | – |
| fanout-http1-chunked | built/65536/1 | 99.74 (99.21–101.92) | 99.76 (99.62–105.21) | +0.0% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/16 | 96.06 (95.33–97.58) | 96.16 (95.81–96.88) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | built/65536/256 | 96.85 (95.34–98.26) | 97.97 (97.59–101.17) | +1.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/1 | 421,805.74 (420,154.00–423,718.13) | 423,401.51 (419,785.93–426,117.19) | +0.4% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/16 | 424,191.53 (423,538.34–424,835.11) | 423,524.26 (422,478.35–427,556.71) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/1048576/256 | 427,654.22 (426,525.91–428,874.66) | 427,690.36 (426,709.09–429,986.98) | +0.0% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/1 | 318.31 (313.56–329.40) | 302.88 (300.55–309.57) | -4.8% | apart, better | – | – | – |
| fanout-http1-chunked | copy/16384/16 | 430.22 (426.74–438.24) | 433.34 (430.66–439.84) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | copy/16384/256 | 486.40 (480.95–514.97) | 488.84 (479.74–496.69) | +0.5% | overlap | – | – | – |
| fanout-http1-chunked | copy/2049/1 | 101.83 (101.75–102.65) | 98.63 (98.32–100.64) | -3.1% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2049/16 | 116.02 (114.46–117.61) | 112.68 (111.99–113.62) | -2.9% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2049/256 | 141.25 (140.96–143.66) | 141.48 (140.08–146.33) | +0.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/1 | 101.86 (101.66–104.40) | 98.68 (98.23–104.52) | -3.1% | overlap | – | – | – |
| fanout-http1-chunked | copy/2050/16 | 115.87 (115.21–116.86) | 112.84 (112.45–114.25) | -2.6% | apart, better | – | – | – |
| fanout-http1-chunked | copy/2050/256 | 142.37 (140.44–146.51) | 140.51 (139.85–141.87) | -1.3% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/1 | 1,506.43 (1,473.55–1,574.37) | 1,555.19 (1,507.06–1,661.10) | +3.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/16 | 1,810.04 (1,804.25–1,828.78) | 1,807.01 (1,800.64–1,826.44) | -0.2% | overlap | – | – | – |
| fanout-http1-chunked | copy/65536/256 | 2,996.37 (2,952.49–3,005.98) | 2,972.74 (2,954.45–3,014.61) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/1 | 419,257.72 (417,753.19–425,504.84) | 419,597.45 (417,504.93–423,839.28) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/16 | 421,768.94 (419,559.63–423,329.17) | 420,062.77 (418,565.21–422,240.83) | -0.4% | overlap | – | – | – |
| fanout-http1-chunked | direct/1048576/256 | 424,176.16 (424,052.53–430,881.02) | 424,421.00 (421,368.85–429,780.60) | +0.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/1 | 421.47 (411.29–864.72) | 417.97 (413.50–439.24) | -0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/16 | 466.33 (460.37–469.77) | 469.51 (461.51–474.51) | +0.7% | overlap | – | – | – |
| fanout-http1-chunked | direct/16384/256 | 491.98 (487.86–498.98) | 493.54 (488.94–496.11) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/1 | 101.13 (100.71–102.18) | 99.16 (98.82–99.75) | -1.9% | apart, better | – | – | – |
| fanout-http1-chunked | direct/2049/16 | 111.25 (110.85–116.88) | 111.12 (109.85–113.01) | -0.1% | overlap | – | – | – |
| fanout-http1-chunked | direct/2049/256 | 141.03 (140.79–142.44) | 142.18 (140.12–146.02) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/1 | 101.29 (100.81–102.16) | 100.10 (99.16–105.52) | -1.2% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/16 | 111.14 (110.49–112.59) | 112.03 (111.06–121.73) | +0.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/2050/256 | 142.28 (140.21–145.15) | 142.68 (140.00–143.92) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/1 | 1,670.46 (1,631.61–2,133.67) | 1,640.30 (1,610.63–2,140.84) | -1.8% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/16 | 1,819.21 (1,809.19–1,861.22) | 1,818.79 (1,810.22–1,891.92) | -0.0% | overlap | – | – | – |
| fanout-http1-chunked | direct/65536/256 | 3,034.89 (2,983.41–3,056.46) | 3,000.79 (2,974.62–3,062.03) | -1.1% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/1 | 99.77 (99.13–101.41) | 101.05 (100.26–102.86) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/16 | 95.00 (94.73–97.10) | 97.82 (96.66–104.28) | +3.0% | overlap | – | – | – |
| fanout-http1-chunked | shared/1048576/256 | 95.38 (94.85–101.33) | 99.01 (97.72–104.48) | +3.8% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/1 | 96.99 (96.83–98.95) | 98.28 (97.52–98.73) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/16 | 93.64 (93.13–94.77) | 95.97 (94.77–100.26) | +2.5% | overlap | – | – | – |
| fanout-http1-chunked | shared/16384/256 | 94.35 (93.52–95.68) | 97.04 (96.52–98.14) | +2.9% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2049/1 | 97.95 (96.65–99.87) | 98.20 (97.04–98.50) | +0.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/2049/16 | 92.55 (92.11–93.46) | 95.06 (93.88–97.78) | +2.7% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2049/256 | 94.23 (93.28–94.79) | 96.59 (96.06–96.94) | +2.5% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2050/1 | 96.77 (96.48–102.05) | 100.00 (97.30–102.78) | +3.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/2050/16 | 92.22 (91.99–93.45) | 94.47 (94.26–100.35) | +2.4% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/2050/256 | 93.68 (93.22–94.72) | 97.41 (96.51–98.61) | +4.0% | apart, worse | – | – | – |
| fanout-http1-chunked | shared/65536/1 | 97.97 (97.87–98.78) | 99.20 (98.66–100.99) | +1.3% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/16 | 94.56 (93.36–97.04) | 96.21 (95.46–98.86) | +1.7% | overlap | – | – | – |
| fanout-http1-chunked | shared/65536/256 | 94.29 (93.75–94.54) | 97.96 (97.57–98.95) | +3.9% | apart, worse | – | – | – |
| session-batch0 | binary-kept/1024 | 124.29 (122.76–124.45) | 123.58 (123.19–127.23) | -0.6% | overlap | 872.54 | 865.93 | -6.61 |
| session-batch0 | binary-kept/1048576 | 114,299.25 (113,716.78–114,593.85) | 114,904.49 (113,529.18–115,371.58) | +0.5% | overlap | 227,480.21 | 227,122.78 | -357.43 |
| session-batch0 | binary-kept/125 | 44.43 (44.36–44.89) | 43.22 (43.00–43.68) | -2.7% | apart, better | 487.83 | 473.99 | -13.84 |
| session-batch0 | binary-kept/16 | 30.69 (30.47–31.45) | 30.70 (30.28–30.99) | +0.0% | overlap | 382.89 | 370.76 | -12.13 |
| session-batch0 | binary-kept/16384 | 1,726.50 (1,722.79–1,747.16) | 1,730.90 (1,707.83–1,763.01) | +0.3% | overlap | 5,487.02 | 5,413.92 | -73.10 |
| session-batch0 | binary-kept/65536 | 6,670.64 (6,649.34–6,711.91) | 6,656.09 (6,629.65–6,694.67) | -0.2% | overlap | 17,016.68 | 16,831.52 | -185.16 |
| session-batch0 | binary/1024 | 88.27 (86.88–88.80) | 86.13 (85.65–86.46) | -2.4% | apart, better | 524.42 | 511.81 | -12.61 |
| session-batch0 | binary/1048576 | 83,761.52 (82,930.65–84,146.64) | 83,993.05 (83,749.89–84,850.69) | +0.3% | overlap | 226,707.87 | 226,371.62 | -336.25 |
| session-batch0 | binary/125 | 24.92 (24.58–25.17) | 24.03 (23.91–24.13) | -3.6% | apart, better | 262.82 | 255.98 | -6.84 |
| session-batch0 | binary/16 | 12.94 (12.30–12.96) | 12.09 (11.91–12.72) | -6.6% | overlap | 168.88 | 163.76 | -5.12 |
| session-batch0 | binary/16384 | 1,320.06 (1,303.78–1,326.70) | 1,316.74 (1,311.82–1,324.97) | -0.3% | overlap | 5,074.78 | 4,995.69 | -79.09 |
| session-batch0 | binary/65536 | 4,611.61 (4,563.74–4,663.43) | 4,613.66 (4,591.87–4,616.86) | +0.0% | overlap | 16,341.27 | 16,167.13 | -174.14 |
| session-batch0 | fragmented-text/1024 | 150.75 (149.28–151.62) | 149.43 (148.68–151.51) | -0.9% | overlap | 1,578.30 | 1,564.49 | -13.81 |
| session-batch0 | fragmented-text/1048576 | 101,653.82 (100,429.69–101,962.72) | 100,745.17 (100,456.98–101,222.91) | -0.9% | overlap | 354,103.06 | 353,572.35 | -530.71 |
| session-batch0 | fragmented-text/125 | 74.13 (73.99–75.53) | 74.04 (73.37–74.65) | -0.1% | overlap | 1,092.80 | 1,084.87 | -7.93 |
| session-batch0 | fragmented-text/16 | 50.96 (50.26–52.81) | 51.37 (50.67–53.40) | +0.8% | overlap | 859.79 | 852.55 | -7.24 |
| session-batch0 | fragmented-text/16384 | 1,533.91 (1,527.55–1,551.85) | 1,519.95 (1,516.61–1,534.61) | -0.9% | overlap | 9,423.25 | 9,336.59 | -86.66 |
| session-batch0 | fragmented-text/65536 | 6,758.24 (6,724.69–6,891.53) | 6,721.79 (6,702.80–6,856.93) | -0.5% | overlap | 29,283.73 | 28,951.43 | -332.30 |
| session-batch0 | fragmented/1024 | 133.80 (131.43–144.39) | 131.48 (129.58–136.14) | -1.7% | overlap | 1,274.14 | 1,261.55 | -12.59 |
| session-batch0 | fragmented/1048576 | 99,075.82 (98,301.44–100,192.40) | 99,468.99 (98,706.04–99,562.62) | +0.4% | overlap | 230,610.35 | 230,095.97 | -514.38 |
| session-batch0 | fragmented/125 | 63.25 (63.16–64.46) | 63.30 (62.90–64.66) | +0.1% | overlap | 904.37 | 897.46 | -6.91 |
| session-batch0 | fragmented/16 | 44.75 (44.63–45.40) | 45.03 (44.75–45.28) | +0.6% | overlap | 749.76 | 743.52 | -6.24 |
| session-batch0 | fragmented/16384 | 1,434.34 (1,414.32–1,440.48) | 1,431.59 (1,424.60–1,451.07) | -0.2% | overlap | 7,220.19 | 7,138.27 | -81.92 |
| session-batch0 | fragmented/65536 | 6,489.34 (6,452.32–6,709.57) | 6,564.56 (6,443.44–6,701.68) | +1.2% | overlap | 21,004.15 | 20,687.85 | -316.30 |
| session-batch0 | text-kept/1024 | 128.60 (127.76–129.38) | 129.71 (127.05–131.70) | +0.9% | overlap | 1,034.12 | 1,030.77 | -3.35 |
| session-batch0 | text-kept/1048576 | 114,206.17 (113,289.10–115,864.42) | 114,892.78 (114,123.43–115,729.61) | +0.6% | overlap | 350,589.11 | 350,225.75 | -363.36 |
| session-batch0 | text-kept/125 | 50.52 (50.38–51.08) | 49.99 (49.59–50.66) | -1.0% | overlap | 610.01 | 600.08 | -9.93 |
| session-batch0 | text-kept/16 | 32.64 (32.43–33.34) | 32.07 (31.79–32.38) | -1.7% | apart, better | 411.95 | 403.81 | -8.14 |
| session-batch0 | text-kept/16384 | 1,758.94 (1,754.37–1,760.76) | 1,749.22 (1,736.85–1,763.39) | -0.6% | overlap | 7,552.91 | 7,476.83 | -76.08 |
| session-batch0 | text-kept/65536 | 6,850.20 (6,751.68–6,870.90) | 6,794.98 (6,782.21–6,848.80) | -0.8% | overlap | 24,842.73 | 24,654.57 | -188.16 |
| session-batch0 | text-mixed-unchecked/1024 | 88.53 (87.49–89.00) | 86.36 (85.23–87.43) | -2.5% | apart, better | 529.92 | 515.19 | -14.73 |
| session-batch0 | text-mixed-unchecked/1048576 | 84,128.60 (83,783.94–84,768.61) | 84,151.98 (82,853.47–84,426.11) | +0.0% | overlap | 226,746.75 | 226,403.57 | -343.18 |
| session-batch0 | text-mixed-unchecked/125 | 24.96 (24.79–25.11) | 24.54 (24.32–24.60) | -1.7% | apart, better | 267.87 | 259.02 | -8.85 |
| session-batch0 | text-mixed-unchecked/16 | 13.11 (12.99–13.24) | 12.38 (12.16–13.21) | -5.6% | overlap | 173.89 | 166.76 | -7.13 |
| session-batch0 | text-mixed-unchecked/16384 | 1,317.42 (1,304.86–1,335.09) | 1,317.41 (1,313.21–1,336.09) | -0.0% | overlap | 5,093.02 | 5,009.92 | -83.10 |
| session-batch0 | text-mixed-unchecked/65536 | 4,618.82 (4,559.23–4,658.06) | 4,601.87 (4,573.17–4,680.35) | -0.4% | overlap | 16,356.27 | 16,178.11 | -178.16 |
| session-batch0 | text-mixed/1024 | 965.84 (964.32–974.76) | 961.53 (957.06–971.87) | -0.4% | overlap | 12,115.47 | 12,103.63 | -11.84 |
| session-batch0 | text-mixed/1048576 | 955,242.32 (953,522.45–960,637.32) | 954,309.78 (952,173.63–959,134.98) | -0.1% | overlap | 12,047,762.68 | 12,047,424.83 | -337.85 |
| session-batch0 | text-mixed/125 | 145.37 (145.20–149.88) | 144.14 (143.58–145.07) | -0.8% | apart, better | 1,719.88 | 1,714.04 | -5.84 |
| session-batch0 | text-mixed/16 | 29.77 (29.74–30.10) | 28.37 (28.28–28.51) | -4.7% | apart, better | 399.48 | 394.39 | -5.09 |
| session-batch0 | text-mixed/16384 | 15,170.09 (15,112.42–15,242.09) | 15,102.88 (15,073.02–15,174.50) | -0.4% | overlap | 190,034.18 | 189,954.04 | -80.14 |
| session-batch0 | text-mixed/65536 | 59,541.80 (59,199.54–59,734.66) | 59,229.20 (59,208.43–59,663.48) | -0.5% | overlap | 755,439.30 | 755,264.57 | -174.73 |
| session-batch0 | text-unchecked/1024 | 87.18 (86.68–89.11) | 86.15 (85.87–87.15) | -1.2% | overlap | 529.85 | 515.12 | -14.73 |
| session-batch0 | text-unchecked/1048576 | 83,750.18 (83,319.71–84,682.66) | 83,482.75 (83,171.93–84,077.30) | -0.3% | overlap | 226,746.31 | 226,403.45 | -342.86 |
| session-batch0 | text-unchecked/125 | 24.80 (24.72–25.10) | 24.32 (24.05–24.53) | -1.9% | apart, better | 267.87 | 259.02 | -8.85 |
| session-batch0 | text-unchecked/16 | 12.98 (12.36–13.12) | 12.40 (12.15–12.98) | -4.5% | overlap | 173.89 | 166.76 | -7.13 |
| session-batch0 | text-unchecked/16384 | 1,324.77 (1,322.61–1,336.46) | 1,314.39 (1,314.25–1,336.75) | -0.8% | overlap | 5,092.78 | 5,009.68 | -83.10 |
| session-batch0 | text-unchecked/65536 | 4,639.69 (4,584.29–4,735.82) | 4,618.31 (4,596.91–4,716.90) | -0.5% | overlap | 16,356.28 | 16,178.13 | -178.15 |
| session-batch0 | text/1024 | 94.95 (94.18–95.92) | 93.35 (92.92–93.86) | -1.7% | apart, better | 696.00 | 685.64 | -10.36 |
| session-batch0 | text/1048576 | 85,993.62 (85,879.91–86,487.48) | 85,764.11 (85,329.01–86,265.69) | -0.3% | overlap | 349,827.02 | 349,483.77 | -343.25 |
| session-batch0 | text/125 | 31.34 (31.08–31.50) | 31.01 (30.66–31.26) | -1.1% | overlap | 395.00 | 391.07 | -3.93 |
| session-batch0 | text/16 | 13.96 (13.91–14.11) | 13.82 (13.72–13.86) | -1.0% | apart, better | 207.95 | 205.81 | -2.14 |
| session-batch0 | text/16384 | 1,357.57 (1,346.34–1,376.63) | 1,348.43 (1,339.23–1,363.73) | -0.7% | overlap | 7,150.67 | 7,067.59 | -83.08 |
| session-batch0 | text/65536 | 4,705.26 (4,611.51–4,723.69) | 4,671.74 (4,660.20–4,792.75) | -0.7% | overlap | 24,177.30 | 23,999.18 | -178.12 |
| session-batch0-read16384 | binary-kept/1048576 | 117,211.69 (116,588.56–118,988.64) | 117,699.54 (116,816.07–118,663.42) | +0.4% | overlap | – | – | – |
| session-batch0-read16384 | binary-kept/16384 | 1,724.93 (1,723.94–1,768.08) | 1,728.13 (1,723.58–1,752.11) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | binary-kept/65536 | 8,228.17 (8,058.05–8,446.29) | 8,257.47 (8,095.77–8,351.70) | +0.4% | overlap | – | – | – |
| session-batch0-read16384 | binary/1048576 | 87,535.94 (86,545.23–88,366.90) | 87,468.61 (86,964.83–88,210.02) | -0.1% | overlap | – | – | – |
| session-batch0-read16384 | binary/16384 | 1,324.85 (1,306.22–1,342.65) | 1,317.57 (1,315.58–1,340.64) | -0.5% | overlap | – | – | – |
| session-batch0-read16384 | binary/65536 | 6,239.02 (6,154.38–6,294.23) | 6,277.87 (6,171.80–6,330.29) | +0.6% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/1048576 | 127,120.34 (125,986.83–127,982.83) | 126,396.32 (126,072.60–128,166.38) | -0.6% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/16384 | 1,525.42 (1,515.28–1,539.23) | 1,529.23 (1,523.94–1,532.35) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | fragmented-text/65536 | 6,788.26 (6,708.13–7,032.57) | 6,801.95 (6,647.98–6,866.65) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/1048576 | 126,057.18 (125,034.75–127,171.33) | 126,269.47 (125,176.04–126,419.46) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/16384 | 1,438.96 (1,423.97–1,443.26) | 1,427.84 (1,424.34–1,437.11) | -0.8% | overlap | – | – | – |
| session-batch0-read16384 | fragmented/65536 | 6,494.71 (6,457.47–6,638.58) | 6,583.15 (6,521.11–6,601.92) | +1.4% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/1048576 | 118,349.24 (117,648.19–118,954.68) | 118,311.17 (117,398.39–119,314.88) | -0.0% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/16384 | 1,755.52 (1,744.40–1,764.33) | 1,752.01 (1,739.36–1,760.38) | -0.2% | overlap | – | – | – |
| session-batch0-read16384 | text-kept/65536 | 8,303.54 (8,273.57–8,469.31) | 8,318.77 (8,120.22–8,466.79) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/1048576 | 87,022.77 (86,542.87–87,688.05) | 87,875.72 (87,266.96–93,011.38) | +1.0% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/16384 | 1,324.71 (1,313.54–1,333.60) | 1,316.93 (1,309.23–1,325.90) | -0.6% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed-unchecked/65536 | 6,195.73 (6,074.12–6,316.13) | 6,290.49 (6,202.91–6,374.92) | +1.5% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/1048576 | 966,111.39 (964,242.18–972,999.31) | 967,003.37 (964,395.10–971,470.33) | +0.1% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/16384 | 15,173.00 (15,055.33–15,242.22) | 15,137.40 (15,072.85–15,579.19) | -0.2% | overlap | – | – | – |
| session-batch0-read16384 | text-mixed/65536 | 61,593.02 (61,206.09–61,853.62) | 61,306.11 (61,172.51–61,969.63) | -0.5% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/1048576 | 86,671.18 (86,270.84–87,469.63) | 87,506.38 (86,843.19–88,276.91) | +1.0% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/16384 | 1,320.41 (1,309.93–1,331.19) | 1,323.38 (1,320.23–1,334.96) | +0.2% | overlap | – | – | – |
| session-batch0-read16384 | text-unchecked/65536 | 6,204.03 (6,136.79–6,348.44) | 6,260.45 (6,127.15–6,314.06) | +0.9% | overlap | – | – | – |
| session-batch0-read16384 | text/1048576 | 88,534.92 (88,471.83–88,609.38) | 89,071.56 (88,264.65–90,100.62) | +0.6% | overlap | – | – | – |
| session-batch0-read16384 | text/16384 | 1,356.47 (1,334.61–1,365.16) | 1,347.38 (1,345.30–1,350.19) | -0.7% | overlap | – | – | – |
| session-batch0-read16384 | text/65536 | 6,346.69 (6,193.82–6,441.23) | 6,265.68 (6,155.33–6,358.30) | -1.3% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/1048576 | 155,806.36 (154,708.87–158,638.12) | 157,224.30 (155,486.76–159,802.34) | +0.9% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/16384 | 1,981.63 (1,969.92–2,004.28) | 2,010.35 (1,999.64–2,034.27) | +1.4% | overlap | – | – | – |
| session-batch0-read4096 | binary-kept/65536 | 8,995.36 (8,929.20–9,218.08) | 9,045.65 (8,944.78–9,102.58) | +0.6% | overlap | – | – | – |
| session-batch0-read4096 | binary/1048576 | 107,260.56 (105,667.33–109,095.92) | 107,279.97 (106,608.70–108,076.01) | +0.0% | overlap | – | – | – |
| session-batch0-read4096 | binary/16384 | 1,591.40 (1,577.91–1,597.58) | 1,603.80 (1,598.94–1,617.76) | +0.8% | apart, worse | – | – | – |
| session-batch0-read4096 | binary/65536 | 7,152.82 (7,090.73–7,165.73) | 7,223.59 (7,119.75–7,354.08) | +1.0% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/1048576 | 147,268.48 (147,035.70–148,708.65) | 147,631.37 (146,673.52–150,716.24) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/16384 | 1,950.71 (1,916.07–1,956.72) | 1,944.58 (1,922.77–1,973.66) | -0.3% | overlap | – | – | – |
| session-batch0-read4096 | fragmented-text/65536 | 8,049.77 (7,793.50–8,371.58) | 7,919.00 (7,875.69–8,055.64) | -1.6% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/1048576 | 146,034.28 (144,688.17–147,752.16) | 145,070.10 (144,518.61–146,116.39) | -0.7% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/16384 | 1,819.10 (1,799.61–1,835.08) | 1,807.07 (1,800.39–1,826.62) | -0.7% | overlap | – | – | – |
| session-batch0-read4096 | fragmented/65536 | 7,686.86 (7,593.72–7,752.61) | 7,757.72 (7,702.73–7,891.27) | +0.9% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/1048576 | 158,806.49 (157,694.02–159,718.31) | 159,398.43 (158,289.28–160,349.45) | +0.4% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/16384 | 2,029.08 (2,002.48–2,032.70) | 2,036.45 (2,020.89–2,057.20) | +0.4% | overlap | – | – | – |
| session-batch0-read4096 | text-kept/65536 | 9,110.98 (9,057.78–9,424.38) | 9,224.93 (9,082.10–9,478.90) | +1.3% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/1048576 | 107,090.47 (104,386.21–108,769.30) | 107,755.13 (107,432.87–108,393.05) | +0.6% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/16384 | 1,593.05 (1,558.38–1,612.26) | 1,609.91 (1,596.92–1,623.06) | +1.1% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed-unchecked/65536 | 7,157.06 (7,046.98–7,276.90) | 7,311.88 (7,247.69–7,390.19) | +2.2% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/1048576 | 1,001,084.40 (1,000,230.97–1,002,618.64) | 1,003,186.93 (1,001,658.73–1,009,043.84) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/16384 | 15,625.30 (15,597.88–15,659.69) | 15,658.28 (15,589.10–15,730.25) | +0.2% | overlap | – | – | – |
| session-batch0-read4096 | text-mixed/65536 | 63,566.33 (63,420.73–63,650.06) | 63,632.53 (63,092.71–63,685.34) | +0.1% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/1048576 | 107,266.54 (106,803.39–108,169.51) | 107,620.47 (106,378.16–108,471.77) | +0.3% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/16384 | 1,577.42 (1,573.39–1,615.69) | 1,615.11 (1,605.07–1,627.24) | +2.4% | overlap | – | – | – |
| session-batch0-read4096 | text-unchecked/65536 | 7,131.91 (7,079.27–7,310.40) | 7,259.14 (7,146.49–7,475.83) | +1.8% | overlap | – | – | – |
| session-batch0-read4096 | text/1048576 | 110,247.93 (107,509.75–110,293.14) | 111,551.15 (109,827.83–112,919.23) | +1.2% | overlap | – | – | – |
| session-batch0-read4096 | text/16384 | 1,623.82 (1,619.27–1,683.11) | 1,658.19 (1,639.83–1,674.24) | +2.1% | overlap | – | – | – |
| session-batch0-read4096 | text/65536 | 7,237.90 (7,169.26–7,292.39) | 7,385.11 (7,331.92–7,397.30) | +2.0% | apart, worse | – | – | – |
| session-batch1 | binary-kept/1024 | 120.18 (120.02–121.33) | 118.06 (117.61–119.53) | -1.8% | apart, better | 790.23 | 780.37 | -9.86 |
| session-batch1 | binary-kept/1048576 | 114,194.82 (113,880.35–115,002.06) | 114,765.32 (113,671.23–114,968.19) | +0.5% | overlap | 227,825.58 | 227,468.95 | -356.63 |
| session-batch1 | binary-kept/125 | 39.10 (38.88–39.29) | 38.42 (38.28–39.73) | -1.7% | overlap | 411.22 | 406.28 | -4.94 |
| session-batch1 | binary-kept/16 | 25.91 (25.71–26.01) | 25.29 (25.25–26.12) | -2.4% | overlap | 305.23 | 301.09 | -4.14 |
| session-batch1 | binary-kept/16384 | 1,755.93 (1,732.78–1,757.40) | 1,724.37 (1,717.76–1,746.08) | -1.8% | overlap | 5,526.19 | 5,457.11 | -69.08 |
| session-batch1 | binary-kept/65536 | 6,680.50 (6,667.79–6,732.43) | 6,699.41 (6,628.48–6,737.25) | +0.3% | overlap | 17,194.84 | 17,013.69 | -181.15 |
| session-batch1 | binary/1024 | 82.68 (81.94–84.19) | 82.83 (82.14–82.99) | +0.2% | overlap | 471.61 | 464.37 | -7.24 |
| session-batch1 | binary/1048576 | 83,883.25 (83,775.56–84,503.85) | 84,545.60 (83,824.46–84,904.24) | +0.8% | overlap | 227,063.29 | 226,728.30 | -334.99 |
| session-batch1 | binary/125 | 19.23 (19.15–19.48) | 18.88 (18.86–19.20) | -1.8% | overlap | 198.21 | 197.29 | -0.92 |
| session-batch1 | binary/16 | 7.13 (7.09–7.14) | 6.89 (6.88–6.96) | -3.4% | apart, better | 103.23 | 103.10 | -0.13 |
| session-batch1 | binary/16384 | 1,326.95 (1,322.05–1,332.66) | 1,330.97 (1,321.51–1,333.06) | +0.3% | overlap | 5,123.95 | 5,048.87 | -75.08 |
| session-batch1 | binary/65536 | 4,615.46 (4,603.04–4,730.60) | 4,616.91 (4,595.51–4,637.48) | +0.0% | overlap | 16,529.40 | 16,359.29 | -170.11 |
| session-batch1 | fragmented-text/1024 | 151.06 (150.42–152.74) | 149.38 (148.47–150.18) | -1.1% | apart, better | 1,564.85 | 1,555.98 | -8.87 |
| session-batch1 | fragmented-text/1048576 | 101,279.71 (100,314.35–101,621.78) | 101,139.92 (99,732.79–101,549.27) | -0.1% | overlap | 354,584.42 | 354,051.18 | -533.24 |
| session-batch1 | fragmented-text/125 | 73.67 (73.22–75.57) | 73.45 (73.41–76.79) | -0.3% | overlap | 1,077.32 | 1,075.38 | -1.94 |
| session-batch1 | fragmented-text/16 | 49.89 (49.71–50.61) | 50.61 (50.44–51.01) | +1.4% | overlap | 843.95 | 842.71 | -1.24 |
| session-batch1 | fragmented-text/16384 | 1,531.39 (1,525.74–1,541.09) | 1,526.17 (1,515.85–1,542.71) | -0.3% | overlap | 9,461.45 | 9,378.80 | -82.65 |
| session-batch1 | fragmented-text/65536 | 6,788.97 (6,722.03–6,915.51) | 6,731.32 (6,676.68–6,881.77) | -0.8% | overlap | 29,488.23 | 29,156.91 | -331.32 |
| session-batch1 | fragmented/1024 | 131.57 (131.34–134.91) | 132.69 (131.03–133.31) | +0.9% | overlap | 1,271.69 | 1,264.03 | -7.66 |
| session-batch1 | fragmented/1048576 | 98,615.55 (98,383.30–98,905.40) | 99,038.05 (98,025.60–100,082.01) | +0.4% | overlap | 231,102.85 | 230,585.70 | -517.15 |
| session-batch1 | fragmented/125 | 63.86 (63.34–63.96) | 64.11 (63.26–64.66) | +0.4% | overlap | 899.89 | 898.97 | -0.92 |
| session-batch1 | fragmented/16 | 44.55 (44.44–44.87) | 45.02 (45.00–45.73) | +1.1% | apart, worse | 744.92 | 744.68 | -0.24 |
| session-batch1 | fragmented/16384 | 1,438.63 (1,421.65–1,453.13) | 1,435.31 (1,426.43–1,446.15) | -0.2% | overlap | 7,269.39 | 7,191.47 | -77.92 |
| session-batch1 | fragmented/65536 | 6,552.28 (6,452.00–6,614.13) | 6,504.58 (6,473.96–6,618.52) | -0.7% | overlap | 21,219.62 | 20,904.31 | -315.31 |
| session-batch1 | text-kept/1024 | 125.88 (124.61–127.35) | 123.30 (123.21–124.27) | -2.0% | apart, better | 952.56 | 940.52 | -12.04 |
| session-batch1 | text-kept/1048576 | 115,974.94 (114,146.54–117,046.60) | 115,102.97 (114,289.53–115,506.98) | -0.8% | overlap | 350,932.70 | 350,566.71 | -365.99 |
| session-batch1 | text-kept/125 | 46.63 (46.21–47.09) | 45.30 (45.09–45.64) | -2.9% | apart, better | 534.37 | 527.40 | -6.97 |
| session-batch1 | text-kept/16 | 27.34 (26.81–27.36) | 27.34 (26.93–27.84) | +0.0% | overlap | 334.30 | 332.15 | -2.15 |
| session-batch1 | text-kept/16384 | 1,781.69 (1,745.76–1,794.45) | 1,754.53 (1,752.63–1,784.63) | -1.5% | overlap | 7,592.08 | 7,519.99 | -72.09 |
| session-batch1 | text-kept/65536 | 6,838.62 (6,812.23–6,876.25) | 6,824.88 (6,816.05–6,951.26) | -0.2% | overlap | 25,018.85 | 24,831.74 | -187.11 |
| session-batch1 | text-mixed-unchecked/1024 | 82.51 (82.07–83.02) | 82.32 (82.06–82.63) | -0.2% | overlap | 468.99 | 460.56 | -8.43 |
| session-batch1 | text-mixed-unchecked/1048576 | 83,604.25 (83,261.02–84,175.35) | 83,878.53 (83,094.06–84,306.11) | +0.3% | overlap | 227,092.05 | 226,749.26 | -342.79 |
| session-batch1 | text-mixed-unchecked/125 | 19.20 (19.02–19.30) | 18.91 (18.88–19.09) | -1.5% | overlap | 195.24 | 193.31 | -1.93 |
| session-batch1 | text-mixed-unchecked/16 | 7.00 (6.96–7.16) | 6.66 (6.66–6.68) | -4.9% | apart, better | 100.23 | 99.10 | -1.13 |
| session-batch1 | text-mixed-unchecked/16384 | 1,326.02 (1,323.88–1,341.66) | 1,328.20 (1,315.91–1,335.01) | +0.2% | overlap | 5,134.19 | 5,057.10 | -77.09 |
| session-batch1 | text-mixed-unchecked/65536 | 4,635.68 (4,625.05–4,639.50) | 4,628.67 (4,580.72–4,655.13) | -0.2% | overlap | 16,534.43 | 16,359.29 | -175.14 |
| session-batch1 | text-mixed/1024 | 959.79 (955.00–964.64) | 957.29 (952.78–958.54) | -0.3% | overlap | 12,055.99 | 12,048.51 | -7.48 |
| session-batch1 | text-mixed/1048576 | 956,499.12 (952,050.18–960,271.47) | 955,210.81 (952,852.82–960,694.10) | -0.1% | overlap | 12,048,103.40 | 12,047,761.41 | -341.99 |
| session-batch1 | text-mixed/125 | 141.09 (140.74–142.11) | 140.54 (140.40–142.04) | -0.4% | overlap | 1,649.14 | 1,648.20 | -0.94 |
| session-batch1 | text-mixed/16 | 24.22 (24.18–24.38) | 24.53 (24.48–24.86) | +1.3% | apart, worse | 323.78 | 323.69 | -0.09 |
| session-batch1 | text-mixed/16384 | 15,157.12 (15,067.04–15,315.14) | 15,182.54 (15,090.73–15,254.63) | +0.2% | overlap | 190,072.32 | 189,996.24 | -76.08 |
| session-batch1 | text-mixed/65536 | 59,446.36 (59,339.16–59,622.95) | 59,241.79 (59,006.40–59,581.16) | -0.3% | overlap | 755,614.55 | 755,440.36 | -174.19 |
| session-batch1 | text-unchecked/1024 | 83.05 (82.66–83.52) | 82.04 (81.46–82.98) | -1.2% | overlap | 468.92 | 460.49 | -8.43 |
| session-batch1 | text-unchecked/1048576 | 83,561.73 (83,079.59–84,830.50) | 83,865.13 (83,632.80–84,250.07) | +0.4% | overlap | 227,092.18 | 226,749.56 | -342.62 |
| session-batch1 | text-unchecked/125 | 19.15 (19.04–19.36) | 18.86 (18.77–18.99) | -1.5% | apart, better | 195.24 | 193.31 | -1.93 |
| session-batch1 | text-unchecked/16 | 7.01 (6.99–7.05) | 6.68 (6.65–6.72) | -4.7% | apart, better | 100.23 | 99.10 | -1.13 |
| session-batch1 | text-unchecked/16384 | 1,328.53 (1,323.46–1,344.63) | 1,332.22 (1,315.55–1,342.60) | +0.3% | overlap | 5,133.95 | 5,056.86 | -77.09 |
| session-batch1 | text-unchecked/65536 | 4,676.83 (4,644.58–4,736.01) | 4,664.97 (4,649.00–4,740.14) | -0.3% | overlap | 16,534.43 | 16,359.29 | -175.14 |
| session-batch1 | text/1024 | 91.17 (90.85–92.33) | 90.38 (89.89–91.63) | -0.9% | overlap | 633.06 | 623.58 | -9.48 |
| session-batch1 | text/1048576 | 85,858.62 (85,358.25–87,029.84) | 85,935.45 (85,818.94–86,277.97) | +0.1% | overlap | 350,169.86 | 349,823.93 | -345.93 |
| session-batch1 | text/125 | 26.10 (25.96–26.31) | 25.77 (25.70–26.03) | -1.3% | overlap | 320.37 | 317.43 | -2.94 |
| session-batch1 | text/16 | 8.35 (8.33–8.39) | 8.39 (8.35–8.44) | +0.5% | overlap | 131.30 | 133.15 | +1.85 |
| session-batch1 | text/16384 | 1,358.37 (1,348.58–1,370.76) | 1,350.24 (1,342.58–1,359.61) | -0.6% | overlap | 7,188.84 | 7,109.76 | -79.08 |
| session-batch1 | text/65536 | 4,705.40 (4,658.46–4,781.38) | 4,685.75 (4,650.52–4,697.54) | -0.4% | overlap | 24,352.47 | 24,175.33 | -177.14 |

## The `adopted` bound (default build, back-end counters, each round)

| case | step 2's gap | step 3 − main, cycles a send, rounds 1–5 | all five above the gap | store-buffer-full stalls a send, main | step 3 | instructions a send, main | step 3 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| adopted/16384/16 | 5.27 | +20.77, +23.34, +20.46, +21.27, +20.08 | yes, widened | 7.34 (7.08–7.44) | 9.48 (9.39–9.65) | 282.77 (282.77–282.77) | 305.65 (305.65–305.65) |
| adopted/16384/256 | 4.16 | +22.60, +20.35, +27.89, +19.99, +24.97 | yes, widened | 8.69 (8.53–8.76) | 12.28 (11.52–16.61) | 279.32 (279.32–279.32) | 302.31 (302.31–302.31) |
| adopted/1048576/16 | 5.31 | +20.26, +22.26, +22.22, +21.97, +22.14 | yes, widened | 17.84 (17.55–17.91) | 9.62 (9.54–9.67) | 289.79 (289.79–289.79) | 312.67 (312.67–312.67) |
| adopted/1048576/256 | 4.56 | +24.08, +24.98, +24.88, +24.03, +24.22 | yes, widened | 19.96 (19.91–20.14) | 12.64 (11.93–13.50) | 283.28 (283.28–283.28) | 306.28 (306.28–306.28) |

## Fan-out of 1 KiB and less at eight heap placements (three rounds)

### default

| case | step 3 / main at each placement, median | placements apart and slower | apart and faster |
| --- | --- | --- | --- |
| adopted/1024/1 | 0.999, 1.000, 1.000, 1.004, 0.996, 0.997, 1.005, 1.015 | 0 | 0 |
| adopted/1024/16 | 1.027, 1.025, 1.035, 1.027, 1.037, 1.033, 1.042, 1.018 | 4 | 0 |
| adopted/1024/256 | 1.022, 1.026, 1.026, 1.012, 1.029, 1.023, 1.016, 1.002 | 6 | 0 |
| adopted/125/1 | 1.073, 1.083, 1.098, 1.091, 1.106, 1.087, 1.085, 1.102 | 8 | 0 |
| adopted/125/16 | 1.001, 1.015, 1.024, 1.067, 1.053, 1.023, 1.063, 1.015 | 6 | 0 |
| adopted/125/256 | 1.076, 1.045, 1.075, 1.062, 1.044, 1.068, 1.074, 1.095 | 8 | 0 |
| adopted/16/1 | 1.068, 1.059, 1.058, 1.076, 1.061, 1.066, 1.110, 1.067 | 7 | 0 |
| adopted/16/16 | 1.092, 1.080, 1.080, 1.072, 1.068, 1.037, 1.066, 1.091 | 8 | 0 |
| adopted/16/256 | 1.138, 1.133, 1.143, 1.146, 1.151, 1.153, 1.149, 1.169 | 8 | 0 |
| assembled/1024/1 | 0.965, 1.007, 1.009, 1.005, 1.005, 0.994, 0.999, 0.994 | 2 | 0 |
| assembled/1024/16 | 1.022, 1.017, 1.041, 1.020, 1.008, 0.991, 1.021, 1.032 | 4 | 0 |
| assembled/1024/256 | 1.016, 1.013, 1.030, 1.017, 1.021, 1.019, 1.005, 1.020 | 7 | 0 |
| assembled/125/1 | 1.087, 1.087, 1.090, 1.084, 1.089, 1.090, 1.113, 1.089 | 8 | 0 |
| assembled/125/16 | 1.016, 1.052, 1.046, 1.027, 1.067, 1.003, 1.055, 1.025 | 1 | 0 |
| assembled/125/256 | 1.098, 1.073, 1.070, 1.083, 1.072, 1.102, 1.083, 1.059 | 8 | 0 |
| assembled/16/1 | 1.083, 1.071, 1.055, 1.067, 1.068, 1.059, 1.091, 1.067 | 7 | 0 |
| assembled/16/16 | 1.073, 1.088, 1.074, 1.076, 1.082, 1.072, 1.071, 1.082 | 8 | 0 |
| assembled/16/256 | 1.162, 1.143, 1.152, 1.164, 1.158, 1.150, 1.137, 1.146 | 8 | 0 |
| built/1024/1 | 1.001, 1.001, 1.005, 1.001, 0.991, 0.998, 0.997, 1.003 | 1 | 0 |
| built/1024/16 | 1.013, 1.020, 1.058, 1.019, 1.047, 1.035, 1.027, 1.013 | 5 | 0 |
| built/1024/256 | 1.023, 1.026, 1.013, 1.021, 1.021, 1.020, 1.009, 1.033 | 4 | 0 |
| built/125/1 | 1.093, 1.102, 1.085, 1.080, 1.093, 1.077, 1.079, 1.066 | 8 | 0 |
| built/125/16 | 1.037, 1.018, 1.051, 1.052, 1.050, 1.090, 1.049, 1.044 | 3 | 0 |
| built/125/256 | 1.060, 1.069, 1.084, 1.039, 1.099, 1.070, 1.076, 1.071 | 8 | 0 |
| built/16/1 | 1.079, 1.069, 1.078, 1.062, 1.068, 1.064, 1.064, 1.076 | 8 | 0 |
| built/16/16 | 1.064, 1.065, 1.065, 1.066, 1.077, 1.064, 1.064, 1.075 | 7 | 0 |
| built/16/256 | 1.150, 1.128, 1.153, 1.157, 1.148, 1.134, 1.130, 1.149 | 8 | 0 |
| copy/1024/1 | 1.018, 0.996, 0.992, 1.006, 0.995, 1.001, 1.003, 0.984 | 0 | 1 |
| copy/1024/16 | 1.018, 1.011, 1.018, 0.945, 1.012, 1.021, 1.021, 1.027 | 1 | 0 |
| copy/1024/256 | 1.038, 1.031, 1.021, 1.019, 1.024, 1.031, 1.035, 1.035 | 8 | 0 |
| copy/125/1 | 1.207, 1.223, 1.213, 1.324, 1.204, 1.176, 1.210, 1.192 | 8 | 0 |
| copy/125/16 | 1.010, 1.008, 0.992, 1.019, 1.008, 1.075, 1.039, 1.017 | 2 | 0 |
| copy/125/256 | 1.057, 1.049, 1.046, 1.076, 1.035, 1.079, 1.059, 1.072 | 8 | 0 |
| copy/16/1 | 1.074, 1.077, 1.080, 1.076, 1.078, 1.073, 1.091, 1.105 | 8 | 0 |
| copy/16/16 | 1.066, 1.042, 1.045, 1.066, 1.067, 1.069, 1.036, 1.050 | 8 | 0 |
| copy/16/256 | 1.115, 1.142, 1.125, 1.130, 1.158, 1.140, 1.125, 1.154 | 8 | 0 |
| direct/1024/1 | 1.019, 1.013, 1.045, 1.013, 1.002, 1.011, 1.002, 1.000 | 2 | 0 |
| direct/1024/16 | 1.039, 0.990, 1.046, 1.040, 1.040, 1.042, 1.064, 1.038 | 5 | 0 |
| direct/1024/256 | 1.041, 1.037, 1.040, 1.028, 1.044, 1.035, 1.041, 1.042 | 8 | 0 |
| direct/125/1 | 1.126, 1.128, 1.152, 1.143, 1.128, 1.161, 1.137, 1.142 | 8 | 0 |
| direct/125/16 | 1.032, 1.022, 0.999, 1.009, 1.014, 1.032, 1.002, 1.010 | 0 | 0 |
| direct/125/256 | 1.037, 1.087, 1.071, 1.057, 1.085, 1.076, 1.059, 1.077 | 8 | 0 |
| direct/16/1 | 1.147, 1.127, 1.133, 1.109, 1.135, 1.126, 1.096, 1.149 | 8 | 0 |
| direct/16/16 | 1.118, 1.119, 1.153, 1.131, 1.098, 1.138, 1.115, 1.133 | 7 | 0 |
| direct/16/256 | 1.128, 1.070, 1.151, 1.108, 1.146, 1.165, 1.120, 1.156 | 8 | 0 |
| shared/1024/1 | 0.977, 1.001, 0.998, 1.000, 0.999, 1.008, 1.020, 1.001 | 0 | 0 |
| shared/1024/16 | 1.019, 1.013, 1.034, 1.028, 1.041, 1.029, 1.010, 0.995 | 4 | 0 |
| shared/1024/256 | 1.020, 1.003, 1.009, 1.014, 1.026, 0.992, 1.002, 1.013 | 3 | 0 |
| shared/125/1 | 1.090, 1.087, 1.086, 1.101, 1.090, 1.110, 1.097, 1.095 | 8 | 0 |
| shared/125/16 | 1.034, 1.007, 1.029, 1.018, 1.029, 1.003, 1.080, 1.044 | 3 | 0 |
| shared/125/256 | 1.070, 1.051, 1.068, 1.071, 1.058, 1.073, 1.095, 1.088 | 8 | 0 |
| shared/16/1 | 1.068, 1.062, 1.056, 1.053, 1.060, 1.080, 1.059, 1.061 | 7 | 0 |
| shared/16/16 | 1.067, 1.074, 1.073, 1.068, 1.068, 1.080, 1.089, 1.097 | 8 | 0 |
| shared/16/256 | 1.137, 1.139, 1.155, 1.150, 1.147, 1.149, 1.157, 1.149 | 8 | 0 |

### aligned

| case | step 3 / main at each placement, median | placements apart and slower | apart and faster |
| --- | --- | --- | --- |
| adopted/1024/1 | 0.986, 1.010, 0.969, 0.987, 0.992, 0.987, 0.976, 0.978 | 0 | 5 |
| adopted/1024/16 | 1.046, 1.040, 1.015, 1.032, 1.010, 1.013, 1.025, 1.043 | 6 | 0 |
| adopted/1024/256 | 0.989, 1.003, 1.000, 1.012, 1.012, 1.013, 1.016, 0.999 | 3 | 0 |
| adopted/125/1 | 1.014, 1.021, 1.024, 1.022, 1.009, 1.039, 1.051, 1.038 | 6 | 0 |
| adopted/125/16 | 1.077, 0.997, 1.048, 1.053, 1.086, 1.086, 1.123, 1.079 | 7 | 0 |
| adopted/125/256 | 1.051, 1.042, 1.066, 1.096, 1.072, 1.088, 1.071, 1.068 | 8 | 0 |
| adopted/16/1 | 1.027, 1.012, 1.011, 1.010, 1.010, 1.000, 1.017, 1.027 | 4 | 0 |
| adopted/16/16 | 1.034, 1.024, 1.033, 1.014, 1.030, 1.035, 1.017, 1.041 | 4 | 0 |
| adopted/16/256 | 1.086, 1.076, 1.085, 1.082, 1.083, 1.070, 1.093, 1.102 | 8 | 0 |
| assembled/1024/1 | 1.003, 1.006, 1.010, 1.011, 0.994, 1.019, 0.989, 1.017 | 2 | 0 |
| assembled/1024/16 | 0.980, 0.978, 0.996, 0.988, 1.007, 0.996, 1.009, 1.019 | 0 | 0 |
| assembled/1024/256 | 1.003, 0.997, 1.000, 1.013, 1.012, 1.028, 1.007, 1.014 | 1 | 0 |
| assembled/125/1 | 1.021, 1.023, 1.022, 1.024, 1.038, 1.011, 1.028, 1.036 | 3 | 0 |
| assembled/125/16 | 1.059, 1.040, 1.032, 1.059, 1.048, 1.018, 1.026, 1.082 | 7 | 0 |
| assembled/125/256 | 1.057, 1.085, 1.066, 1.075, 1.076, 1.062, 1.056, 1.083 | 8 | 0 |
| assembled/16/1 | 1.012, 1.011, 1.012, 1.013, 1.015, 1.011, 1.008, 1.026 | 4 | 0 |
| assembled/16/16 | 1.026, 1.014, 1.039, 1.033, 1.033, 1.033, 1.013, 1.022 | 3 | 0 |
| assembled/16/256 | 1.103, 1.087, 1.099, 1.079, 1.088, 1.103, 1.054, 1.093 | 8 | 0 |
| built/1024/1 | 0.992, 0.991, 0.992, 0.991, 0.987, 0.977, 0.979, 0.984 | 0 | 3 |
| built/1024/16 | 1.029, 0.990, 1.014, 1.023, 1.036, 1.013, 1.036, 1.031 | 6 | 0 |
| built/1024/256 | 1.005, 1.021, 1.011, 1.010, 1.012, 1.024, 1.010, 1.014 | 5 | 0 |
| built/125/1 | 1.030, 0.974, 1.025, 1.018, 1.023, 1.024, 1.030, 1.040 | 6 | 0 |
| built/125/16 | 1.056, 1.081, 1.078, 1.075, 1.040, 1.061, 1.057, 1.074 | 6 | 0 |
| built/125/256 | 1.068, 1.062, 1.073, 1.071, 1.085, 1.092, 1.046, 1.081 | 8 | 0 |
| built/16/1 | 1.023, 1.018, 1.004, 1.051, 1.010, 0.993, 1.030, 1.017 | 4 | 0 |
| built/16/16 | 0.989, 0.984, 0.981, 0.992, 0.989, 0.977, 0.991, 0.999 | 0 | 3 |
| built/16/256 | 1.099, 1.106, 1.086, 1.077, 1.073, 1.129, 1.070, 1.064 | 8 | 0 |
| copy/1024/1 | 1.031, 0.993, 0.990, 0.998, 0.990, 0.988, 1.009, 1.003 | 0 | 0 |
| copy/1024/16 | 0.997, 0.999, 0.994, 1.006, 0.992, 1.011, 1.009, 1.003 | 0 | 0 |
| copy/1024/256 | 1.002, 1.023, 1.012, 0.998, 1.006, 1.011, 1.006, 0.996 | 0 | 0 |
| copy/125/1 | 1.245, 1.242, 1.240, 1.232, 1.243, 1.226, 1.251, 1.210 | 8 | 0 |
| copy/125/16 | 1.060, 1.011, 1.050, 1.088, 1.044, 1.070, 1.059, 1.067 | 7 | 0 |
| copy/125/256 | 1.093, 1.050, 1.108, 1.064, 1.085, 1.048, 1.056, 1.058 | 8 | 0 |
| copy/16/1 | 1.038, 1.020, 1.019, 1.020, 1.034, 1.022, 1.018, 1.018 | 6 | 0 |
| copy/16/16 | 1.008, 1.015, 1.008, 1.027, 1.013, 1.018, 1.020, 1.024 | 2 | 0 |
| copy/16/256 | 1.119, 1.080, 1.103, 1.108, 1.116, 1.085, 1.097, 1.086 | 8 | 0 |
| direct/1024/1 | 0.992, 0.988, 0.992, 0.991, 0.988, 0.995, 1.016, 1.005 | 0 | 4 |
| direct/1024/16 | 1.030, 1.045, 1.047, 1.019, 1.021, 1.033, 1.040, 1.051 | 7 | 0 |
| direct/1024/256 | 0.997, 1.022, 1.013, 1.012, 1.015, 1.022, 1.024, 1.030 | 4 | 0 |
| direct/125/1 | 1.020, 1.018, 1.015, 1.038, 1.024, 1.029, 1.018, 1.031 | 7 | 0 |
| direct/125/16 | 1.062, 1.039, 1.062, 1.074, 1.069, 1.077, 1.025, 1.046 | 8 | 0 |
| direct/125/256 | 1.067, 1.076, 1.065, 1.073, 1.083, 1.072, 1.084, 1.059 | 8 | 0 |
| direct/16/1 | 1.030, 1.027, 1.025, 1.016, 1.023, 1.006, 1.004, 1.024 | 7 | 0 |
| direct/16/16 | 1.018, 1.045, 1.046, 1.039, 1.034, 1.033, 1.011, 1.029 | 7 | 0 |
| direct/16/256 | 1.087, 1.085, 1.090, 1.090, 1.096, 1.099, 1.076, 1.128 | 6 | 0 |
| shared/1024/1 | 0.976, 0.990, 0.992, 0.976, 1.033, 0.974, 0.981, 1.009 | 0 | 1 |
| shared/1024/16 | 1.024, 1.032, 1.015, 1.035, 1.038, 1.040, 1.040, 1.019 | 5 | 0 |
| shared/1024/256 | 1.009, 1.000, 1.015, 1.005, 0.992, 1.010, 1.005, 1.009 | 3 | 0 |
| shared/125/1 | 1.017, 1.024, 1.020, 1.018, 1.023, 1.009, 1.036, 1.005 | 4 | 0 |
| shared/125/16 | 1.039, 1.060, 1.053, 1.071, 1.045, 1.032, 1.040, 1.031 | 7 | 0 |
| shared/125/256 | 1.063, 1.090, 1.074, 1.068, 1.073, 1.095, 1.054, 1.058 | 8 | 0 |
| shared/16/1 | 0.986, 0.997, 1.010, 1.007, 1.010, 1.012, 1.032, 0.992 | 2 | 0 |
| shared/16/16 | 1.046, 1.031, 1.027, 1.043, 1.028, 1.019, 1.015, 1.024 | 6 | 0 |
| shared/16/256 | 1.087, 1.087, 1.071, 1.104, 1.067, 1.076, 1.065, 1.090 | 8 | 0 |

