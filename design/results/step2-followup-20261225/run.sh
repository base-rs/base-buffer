#!/usr/bin/env bash
# Step 2 follow-up on hana: main (base-buffer 0.3.0, base-scheduler cfa7cf3,
# base-http ceba6e31) against the bottom-crate branch with StreamBuffer::release
# left to the compiler to inline, default and aligned builds.
# 1. Fan-out, every mode, size and recipient count, and the WebSocket sessions
#    (kept, text-mixed, and their unkept controls): five alternating rounds,
#    each case in a process of its own, on CPU 3.
# 2. Placement: fan-out's small sends and the kept sessions with their storage
#    at eight places in the heap, both builds kinds, three rounds.
# 3. Front end: text-mixed under perf stat, cycles and instructions with three
#    events a group, two groups, three repeats.
# 4. files: the noisy cases, fifteen alternating rounds, on CPUs 2 and 3.
# Built under the lock; falcon and jellyfin are stopped only while measuring,
# and restarted however it exits.
set -euo pipefail
HERE=$HOME/Developer/claude-bench/step2b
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
		export RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target
		(cd $HERE/bs-$build && cargo build -q --release -p base-scheduler-benchmark-buffers --bin files)
		(cd $HERE/bh-$build/benchmarks/websocket && cargo build -q --release --bin session --bin fanout)
		unset RUSTFLAGS CARGO_TARGET_DIR
	done
done
echo "built $(date +%T)"
mkdir -p results/session results/fanout results/shift results/session-shift results/frontend results/files
sudo -n systemctl stop falcon.service
sudo -n systemctl stop jellyfin.service
stopped=1
echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
sleep 30
uptime
tag() { sed "s|^{|{\"build\":\"$1\",\"label\":\"$2\",|"; }
order() { if [ $(($1 % 2)) = 0 ]; then echo "branch main"; else echo "main branch"; fi; }
ws() { echo $HERE/bh-$1/benchmarks/websocket/$2/release/$3; }
SESSION_CASES=""
for k in binary-kept text-kept text-mixed binary text; do
	for s in 16 125 1024 16384 65536 1048576; do SESSION_CASES="$SESSION_CASES $k/$s"; done
done
FANOUT_CASES=""
for m in shared built adopted assembled direct; do
	for s in 16 125 1024 2049 2050 16384 65536 1048576; do
		for r in 1 16 256; do FANOUT_CASES="$FANOUT_CASES $m/$s/$r"; done
	done
done
SHIFTS="0 528 1040 1552 2064 2576 3088 3600"
# 1. Fan-out and sessions. Each round alternates which build runs first.
for n in 1 2 3 4 5; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for case in $SESSION_CASES; do for build in $(order $n); do
			SESSION_CASE=$case taskset -c 3 $(ws $build $target session) 1 | tag $build "session $case" >> results/session/$kind-$n.jsonl
		done; done
		for case in $FANOUT_CASES; do for build in $(order $n); do
			FANOUT_CASE=$case taskset -c 3 $(ws $build $target fanout) 0.5 | tag $build "fanout $case" >> results/fanout/$kind-$n.jsonl
		done; done
	done
	echo "run $n $(date +%T)"
done
# 2. Placement.
for n in 1 2 3; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for mode in shared direct built adopted assembled; do for size in 16 125 1024; do for recipients in 1 16; do
			for shift in $SHIFTS; do for build in $(order $n); do
				FANOUT_SHIFT=$shift FANOUT_CASE=$mode/$size/$recipients taskset -c 3 $(ws $build $target fanout) 0.3 \
					| sed "s/^{/{\"shift\":$shift,/" | tag $build "shift $mode/$size/$recipients $shift" >> results/shift/$kind-$n.jsonl
			done; done
		done; done; done
		for case in binary-kept/16 binary-kept/125 binary-kept/1024 text-kept/16 text-kept/125 text-kept/1024; do
			for shift in $SHIFTS; do for build in $(order $n); do
				SESSION_SHIFT=$shift SESSION_CASE=$case taskset -c 3 $(ws $build $target session) 0.3 \
					| sed "s/^{/{\"shift\":$shift,/" | tag $build "session-shift $case $shift" >> results/session-shift/$kind-$n.jsonl
			done; done
		done
	done
	echo "shift $n $(date +%T)"
done
# 3. Front end, text-mixed.
GROUP1="cycles:u,instructions:u,idq.mite_uops:u,idq.dsb_uops:u,dsb2mite_switches.penalty_cycles:u"
GROUP2="cycles:u,instructions:u,frontend_retired.dsb_miss:u,dsb2mite_switches.count:u,idq_uops_not_delivered.core:u"
for n in 1 2 3; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for size in 125 1024 16384 65536; do for build in $(order $n); do
			for g in 1 2; do
				events=$GROUP1; [ $g = 2 ] && events=$GROUP2
				SESSION_CASE=text-mixed/$size perf stat -e "{$events}" -x, -o results/frontend/$kind-$build-$size-g$g-$n.txt \
					taskset -c 3 $(ws $build $target session) 1 > results/frontend/$kind-$build-$size-g$g-$n.json
			done
		done; done
	done
	echo "frontend $n $(date +%T)"
done
# 4. files.
FILES="native:join:4096 tokio:join:4096 iouring:join:4096 native:submit:4096 tokio:submit:4096 iouring:submit:4096 native:submit:65536"
for n in $(seq 1 15); do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for spec in $FILES; do
			IFS=: read backend mode size <<< "$spec"
			for build in $(order $n); do
				taskset -c 2,3 $HERE/bs-$build/$target/release/files $backend $mode $size 268435456 1 | tag $build "files $backend $mode $size" >> results/files/$kind-$n.jsonl
			done
		done
	done
	echo "files $n $(date +%T)"
done
echo "all done $(date +%T)"
