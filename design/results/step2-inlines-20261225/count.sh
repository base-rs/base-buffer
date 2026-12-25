#!/usr/bin/env bash
# Instructions per unit for each variant, default and aligned, by the
# difference between a short and a long run, each in its own process:
# fan-out per send, session per message, bodies per unit, lease cycles and
# provbench per operation. Writes kind, family, case, variant, value.
set -u
X=/tmp/opencode/step2/fix; OUT=$X/counts.tsv; VARIANTS="$*"
W=$X/w; mkdir -p $W
run() { # name units-field env bin args... -> "instructions units"
  local field=$1 e=$2; shift 2
  env $e perf stat -e instructions:u -x, -o $W/p.txt taskset -c 3 "$@" > $W/o.json 2>/dev/null
  echo "$(grep instructions $W/p.txt | cut -d, -f1) $(python3 -c "import json;d=json.load(open('$W/o.json'));print(d.get('$field', 0))")"
}
pair() { # family case field env bin short long [rest]
  local fam=$1 case=$2 field=$3 e=$4 bin=$5 a=$6 b=$7; shift 7
  read i1 u1 < <(run $field "$e" $bin $a); read i2 u2 < <(run $field "$e" $bin $b)
  python3 -c "print('$k\t$fam\t$case\t$v\t%.2f' % (($i2-$i1)/($u2-$u1)))" >> $OUT
}
for k in default aligned; do for v in $VARIANTS; do
  T=$X/$v/t-$k/release
  for m in shared built assembled adopted direct; do for s in 16 125 1024 16384; do for r in 1 16; do
    pair fanout $m/$s/$r sent FANOUT_CASE=$m/$s/$r $T/fanout 0.2 0.8
  done; done; done
  for c in binary-kept/16 binary-kept/125 binary-kept/1024 text-kept/16 text-kept/125 text-kept/1024 binary/16 text/1024; do
    pair session $c messages SESSION_CASE=$c $T/session 0.2 0.8
  done
  for c in channel-64/64 channel-1024/1024 channel-4096/4096 channel-8192/8192 small-length-kept/1024 respond-static/1024; do
    pair bodies $c units "BODIES_POOL=1 BODIES_CASE=$c" $T/base-http-bodies-benchmark 0.2 0.8
  done
  for c in plain frozen; do
    read i1 u1 < <(run iterations X=1 $T/leases 1 1000000 shared $c); read i2 u2 < <(run iterations X=1 $T/leases 1 3000000 shared $c)
    python3 -c "print('$k\tleases\t$c\t$v\t%.2f' % (($i2-$i1)/($u2-$u1)))" >> $OUT
  done
  for c in acquire read take_front fence; do
    read i1 u1 < <(run iterations X=1 $T/provbench $c 1000000); read i2 u2 < <(run iterations X=1 $T/provbench $c 3000000)
    python3 -c "print('$k\tmicro\t$c\t$v\t%.2f' % (($i2-$i1)/($u2-$u1)))" >> $OUT
  done
  echo "$k $v $(date +%T)"
done; done
