#!/usr/bin/env bash
# Step 2's block fix on hana: main (base-buffer 0.3.0, base-scheduler cfa7cf3,
# base-http ceba6e31) against the bottom-crate branch with the block's header
# stepped to in units, default and aligned builds.
# 1. Timing, five rounds alternating which build runs first, each case in a
#    process of its own, on CPU 3: the kept sessions, the small unkept ones,
#    and the fan-out cases that were slower with fewer instructions.
# 2. Placement: the kept sessions with their storage at eight places in the
#    heap, three rounds, both build kinds.
# 3. Front end: those fan-out cases, in the build kind each was slow in, and
#    binary/16 by default, under perf stat, cycles and instructions with three
#    events a group, two groups, three repeats.
# Built under the lock; falcon and jellyfin are stopped only while measuring,
# and restarted however it exits.
set -euo pipefail
HERE=$HOME/Developer/claude-bench/step2c
cd "$HERE"
echo $$ > run.pid
exec 9>/tmp/base-benchmark-host.lock
flock 9
stopped=0
restart() {
	if [ $stopped = 1 ]; then
		sudo -n systemctl start falcon.service
		sudo -n systemctl start jellyfin.service
		sleep 5
		systemctl is-active --quiet falcon.service || sudo -n systemctl start falcon.service
		systemctl is-active --quiet jellyfin.service || sudo -n systemctl start jellyfin.service
	fi
	echo "falcon: $(systemctl is-active falcon.service) jellyfin: $(systemctl is-active jellyfin.service)"
	rm -f "$HERE/run.pid"
}
trap restart EXIT
echo "lock held $(date +%T)"
JCC="-C llvm-args=-x86-branches-within-32B-boundaries"
BUILDS="main branch"
for build in $BUILDS; do
	for kind in default aligned; do
		flags=""; target=target
		if [ $kind = aligned ]; then flags="$JCC"; target=target-jcc; fi
		(cd $HERE/bh-$build/benchmarks/websocket && RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target cargo build -q --release --bin session --bin fanout)
	done
done
echo "built $(date +%T)"
mkdir -p results/session results/fanout results/session-shift results/frontend
sudo -n systemctl stop falcon.service
sudo -n systemctl stop jellyfin.service
stopped=1
echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
sleep 30
uptime
order() { if [ $(($1 % 2)) = 0 ]; then echo "branch main"; else echo "main branch"; fi; }
tag() { sed "s|^{|{\"build\":\"$1\",\"label\":\"$2\",|"; }
ws() { echo $HERE/bh-$1/benchmarks/websocket/$2/release/$3; }
SESSION_CASES=""
for k in binary-kept text-kept; do for s in 16 125 1024 16384 65536 1048576; do SESSION_CASES="$SESSION_CASES $k/$s"; done; done
for k in binary text; do for s in 16 125; do SESSION_CASES="$SESSION_CASES $k/$s"; done; done
SLOW_DEFAULT=""
for m in adopted shared assembled; do for s in 16384 1048576; do for r in 16 256; do SLOW_DEFAULT="$SLOW_DEFAULT $m/$s/$r"; done; done; done
SLOW_ALIGNED=""
for m in assembled built adopted shared; do for r in 16 256; do SLOW_ALIGNED="$SLOW_ALIGNED $m/1024/$r"; done; done
SHIFTS="0 528 1040 1552 2064 2576 3088 3600"
# 1. Timing.
for n in 1 2 3 4 5; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for case in $SESSION_CASES; do for build in $(order $n); do
			SESSION_CASE=$case taskset -c 3 $(ws $build $target session) 1 | tag $build "session $case" >> results/session/$kind-$n.jsonl
		done; done
		for case in $SLOW_DEFAULT $SLOW_ALIGNED; do for build in $(order $n); do
			FANOUT_CASE=$case taskset -c 3 $(ws $build $target fanout) 0.5 | tag $build "fanout $case" >> results/fanout/$kind-$n.jsonl
		done; done
	done
	echo "run $n $(date +%T)"
done
# 2. Placement.
for n in 1 2 3; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for case in binary-kept/16 binary-kept/125 binary-kept/1024 text-kept/16 text-kept/125 text-kept/1024; do
			for shift in $SHIFTS; do for build in $(order $n); do
				SESSION_SHIFT=$shift SESSION_CASE=$case taskset -c 3 $(ws $build $target session) 0.3 \
					| sed "s/^{/{\"shift\":$shift,/" | tag $build "session-shift $case $shift" >> results/session-shift/$kind-$n.jsonl
			done; done
		done
	done
	echo "shift $n $(date +%T)"
done
# 3. Front end.
GROUP1="cycles:u,instructions:u,idq.mite_uops:u,idq.dsb_uops:u,dsb2mite_switches.penalty_cycles:u"
GROUP2="cycles:u,instructions:u,frontend_retired.dsb_miss:u,dsb2mite_switches.count:u,idq_uops_not_delivered.core:u"
frontend() { # kind target bin env-name case
	local kind=$1 target=$2 bin=$3 var=$4 case=$5 name
	name=$(echo "$case" | tr / _)
	for build in $(order $n); do for g in 1 2; do
		events=$GROUP1; [ $g = 2 ] && events=$GROUP2
		env $var=$case perf stat -e "{$events}" -x, -o results/frontend/$kind-$build-$bin-$name-g$g-$n.txt \
			taskset -c 3 $(ws $build $target $bin) 1 > results/frontend/$kind-$build-$bin-$name-g$g-$n.json
	done; done
}
for n in 1 2 3; do
	for case in $SLOW_DEFAULT; do frontend default target fanout FANOUT_CASE $case; done
	for case in $SLOW_ALIGNED; do frontend aligned target-jcc fanout FANOUT_CASE $case; done
	frontend default target session SESSION_CASE binary/16
	echo "frontend $n $(date +%T)"
done
echo "all done $(date +%T)"
