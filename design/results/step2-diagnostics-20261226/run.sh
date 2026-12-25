#!/usr/bin/env bash
# Step 2 diagnostics on hana: main (base-buffer 0.3.0, base-scheduler cfa7cf3,
# base-http ceba6e31), the bottom-crate branch before the block fix (prefix,
# base-buffer 111474c) and after it (fixed, ff22da1), default and aligned
# builds, each case in a process of its own, on CPU 3.
# 1. The small kept sessions, timed in five rounds, alternating the builds'
#    order, in both build kinds.
# 2. The same cases by default under perf stat, the two front-end groups,
#    three repeats, all three builds.
# 3. Fan-out's slower cases, main against fixed, in the build kind each was
#    slower in, under four back-end groups, three repeats.
# Every group counts cycles and instructions with three events. Built under
# the lock; falcon and jellyfin are stopped only while measuring, and
# restarted however it exits.
set -euo pipefail
HERE=$HOME/Developer/claude-bench/step2d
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
BUILDS="main prefix fixed"
for build in $BUILDS; do
	for kind in default aligned; do
		flags=""; target=target
		if [ $kind = aligned ]; then flags="$JCC"; target=target-jcc; fi
		(cd $HERE/bh-$build/benchmarks/websocket && RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target cargo build -q --release --bin session --bin fanout)
	done
done
echo "built $(date +%T)"
mkdir -p results/session results/frontend results/backend
sudo -n systemctl stop falcon.service
sudo -n systemctl stop jellyfin.service
stopped=1
echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
sleep 30
uptime
# The builds in a different order each round.
order() { case $(($1 % 3)) in 0) echo "main prefix fixed";; 1) echo "prefix fixed main";; *) echo "fixed main prefix";; esac; }
tag() { sed "s|^{|{\"build\":\"$1\",\"label\":\"$2\",|"; }
ws() { echo $HERE/bh-$1/benchmarks/websocket/$2/release/$3; }
KEPT="binary-kept/16 binary-kept/125 text-kept/16 text-kept/125"
# 1. Timing.
for n in 1 2 3 4 5; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for case in $KEPT; do for build in $(order $n); do
			SESSION_CASE=$case taskset -c 3 $(ws $build $target session) 1 | tag $build "session $case" >> results/session/$kind-$n.jsonl
		done; done
	done
	echo "run $n $(date +%T)"
done
count() { # dir kind target bin var case build group events n
	local dir=$1 kind=$2 target=$3 bin=$4 var=$5 case=$6 build=$7 group=$8 events=$9 n=${10} name
	name=$(echo "$case" | tr / _)
	env $var=$case perf stat -e "{cycles:u,instructions:u,$events}" -x, -o results/$dir/$kind-$build-$bin-$name-$group-$n.txt \
		taskset -c 3 $(ws $build $target $bin) 1 > results/$dir/$kind-$build-$bin-$name-$group-$n.json
}
# 2. Front end, the small kept sessions, by default.
F1="idq.mite_uops:u,idq.dsb_uops:u,dsb2mite_switches.penalty_cycles:u"
F2="frontend_retired.dsb_miss:u,dsb2mite_switches.count:u,idq_uops_not_delivered.core:u"
for n in 1 2 3; do
	for case in $KEPT; do for build in $(order $n); do
		count frontend default target session SESSION_CASE $case $build g1 $F1 $n
		count frontend default target session SESSION_CASE $case $build g2 $F2 $n
	done; done
	echo "frontend $n $(date +%T)"
done
# 3. Back end, fan-out's slower cases, main against fixed.
B1="ld_blocks_partial.address_alias:u,l1d.replacement:u,mem_load_retired.l1_miss:u"
B2="resource_stalls.any:u,resource_stalls.sb:u,cycle_activity.stalls_total:u"
B3="cycle_activity.stalls_mem_any:u,cycle_activity.stalls_l1d_miss:u,ld_blocks.store_forward:u"
B4="machine_clears.count:u,uops_issued.any:u,cycle_activity.stalls_l2_miss:u"
SLOW_DEFAULT=""
for m in adopted shared assembled; do for s in 16384 1048576; do for r in 16 256; do SLOW_DEFAULT="$SLOW_DEFAULT $m/$s/$r"; done; done; done
SLOW_ALIGNED=""
for m in assembled built adopted shared; do for r in 16 256; do SLOW_ALIGNED="$SLOW_ALIGNED $m/1024/$r"; done; done
for n in 1 2 3; do
	for spec in default:target:"$SLOW_DEFAULT" aligned:target-jcc:"$SLOW_ALIGNED"; do
		IFS=: read kind target cases <<< "$spec"
		for case in $cases; do
			builds="main fixed"; [ $((n % 2)) = 0 ] && builds="fixed main"
			for build in $builds; do
				count backend $kind $target fanout FANOUT_CASE $case $build b1 $B1 $n
				count backend $kind $target fanout FANOUT_CASE $case $build b2 $B2 $n
				count backend $kind $target fanout FANOUT_CASE $case $build b3 $B3 $n
				count backend $kind $target fanout FANOUT_CASE $case $build b4 $B4 $n
			done
		done
	done
	echo "backend $n $(date +%T)"
done
echo "all done $(date +%T)"
