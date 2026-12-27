#!/usr/bin/env bash
# copy/125/1 with FANOUT_PREALLOC moving the heap before the connections:
# the data's page offset and ns a send (minimum of 3), both builds.
set -euo pipefail
X=$1; CASE=${2:-copy/125/1}
exec 9</tmp/base-benchmark-host.lock; flock 9
for n in 0 64 128 192 256 512 768 1024 1536 2048 2560 3072 3584 3840 3904 3968 4032; do
	for b in ${BUILDS:-main r2}; do
		best=999; off=
		for r in 1 2 3; do
			out=$(FANOUT_PREALLOC=$n FANOUT_CASE=$CASE taskset -c 5 $X/t-$b/release/fanout 0.3 2>&1)
			off=$(echo "$out" | grep -o "0x[0-9a-f]*" | head -1)
			ns=$(echo "$out" | grep '^{' | python3 -I -c 'import json,sys;print(json.load(sys.stdin)["ns_per_send"])')
			best=$(python3 -I -c "print(min($best,$ns))")
		done
		printf '%s prealloc=%-5s data_page_offset=%-6s ns=%s\n' $b $n $off $best
	done
done
