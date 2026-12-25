#!/usr/bin/env bash
# Instructions per unit, by the difference between a short and a long run, for
# the kept sessions and a control, fan-out sends, lease cycles and provbench,
# for each NAME=DIR given, default and aligned. Writes kind, family, case, name, value.
X=/tmp/opencode/step2/fix2; OUT=$X/counts.tsv
run() { local field=$1 e=$2; shift 2; env $e perf stat -e instructions:u -x, -o $X/p.txt taskset -c 3 "$@" > $X/o.json 2>/dev/null
  echo "$(grep instructions $X/p.txt | cut -d, -f1) $(python3 -c "import json;print(json.load(open('$X/o.json')).get('$field',0))")"; }
emit() { python3 -c "print('$1\t$2\t$3\t$4\t%.2f' % (($6-$5)/($8-$7)))" >> $OUT; }
for k in default aligned; do for spec in "$@"; do n=${spec%%=*}; T=${spec#*=}/t-$k/release
  for c in binary-kept/16 binary-kept/125 binary-kept/1024 text-kept/16 text-kept/125 binary/16; do
    read i1 u1 < <(run messages SESSION_CASE=$c $T/session 0.2); read i2 u2 < <(run messages SESSION_CASE=$c $T/session 0.8); emit $k session $c $n $i1 $i2 $u1 $u2; done
  for c in shared/16/1 shared/16/16 built/125/16 direct/16/1 direct/125/16 adopted/1024/16 assembled/1024/16 shared/16384/16; do
    read i1 u1 < <(run sent FANOUT_CASE=$c $T/fanout 0.2); read i2 u2 < <(run sent FANOUT_CASE=$c $T/fanout 0.8); emit $k fanout $c $n $i1 $i2 $u1 $u2; done
  for c in plain frozen; do
    read i1 u1 < <(run iterations X=1 $T/leases 1 1000000 shared $c); read i2 u2 < <(run iterations X=1 $T/leases 1 3000000 shared $c); emit $k leases $c $n $i1 $i2 $u1 $u2; done
  for c in acquire read take_front fence; do
    read i1 u1 < <(run iterations X=1 $T/provbench $c 1000000); read i2 u2 < <(run iterations X=1 $T/provbench $c 3000000); emit $k micro $c $n $i1 $i2 $u1 $u2; done
  echo "$k $n $(date +%T)"
done; done
