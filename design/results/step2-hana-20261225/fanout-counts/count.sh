#!/usr/bin/env bash
# Instructions per send for fan-out cases, main, branch and release, by the
# difference between a short and a long run, each in its own process.
F=/tmp/opencode/step2/fan; OUT=$F/counts.tsv; : > $OUT
one() { FANOUT_CASE=$2 perf stat -e instructions:u -x, -o $F/p.txt taskset -c 3 $1 $3 > $F/o.json 2>/dev/null
  echo "$(grep instructions $F/p.txt | cut -d, -f1) $(python3 -c "import json;print(json.load(open('$F/o.json'))['sent'])")"; }
for k in default aligned; do for c in shared/16/1 built/16/1 assembled/16/1 adopted/16/1 direct/16/1 shared/125/16 built/125/16 direct/125/16 shared/1024/16 built/1024/256 adopted/1024/16 built/16384/256; do for v in main branch release; do
  b=$F/t-$v-$k/release/fanout; read i1 s1 < <(one $b $c 0.2); read i2 s2 < <(one $b $c 0.8)
  python3 -c "print('$k\t$c\t$v\t%.2f' % (($i2-$i1)/($s2-$s1)))" >> $OUT
done; done; done
