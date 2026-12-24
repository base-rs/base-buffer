#!/usr/bin/env bash
# The form of base-buffer's Provider on hana: base-buffer 0.3.0 with
# base-scheduler's HeapBufferPool (main), the concrete SlotPool handle (concrete),
# the same with #[inline] on the take_front and fence paths (inline), and
# StreamBuffer generic over its provider (generic). Pooled StreamBuffer paths,
# timed by the harness, and base-http's pooled channel and small bodies, aligned
# and default builds, five alternating runs, each case in a process of its own,
# pinned to CPU 3; then instruction counts once per case. Built under the lock;
# falcon and jellyfin are stopped only while measuring and restarted however it
# exits.
set -euo pipefail
HERE=$HOME/Developer/claude-bench/provider-forms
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
BUILDS="main concrete inline generic"
for build in $BUILDS; do
	for kind in default aligned; do
		flags=""; target=target
		if [ $kind = aligned ]; then flags="$JCC"; target=target-jcc; fi
		(cd $HERE/provbench/$build && RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target cargo build -q --release)
		(cd $HERE/http-$build/benchmarks/bodies && RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target cargo build -q --release)
	done
done
echo "built $(date +%T)"
mkdir -p results/micro results/bodies results/counts
sudo -n systemctl stop falcon.service
sudo -n systemctl stop jellyfin.service
stopped=1
echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
sleep 30
uptime
MICRO="acquire:20000000 read:100000000 take_front:20000000 fence:100000000"
BODIES="channel-64/64 channel-1024/1024 channel-4096/4096 channel-8192/8192 channel-16384/16384 small-length-kept/1024 small-length-each/1024 small-chunked-kept/1024 small-chunked-each/1024"
micro() { echo $HERE/provbench/$1/$2/release/provbench; }
bodies() { echo $HERE/http-$1/benchmarks/bodies/$2/release/base-http-bodies-benchmark; }
for n in 1 2 3 4 5; do
	for kind in aligned default; do
		target=target; [ $kind = aligned ] && target=target-jcc
		for spec in $MICRO; do
			for build in $BUILDS; do
				taskset -c 3 $(micro $build $target) ${spec%%:*} ${spec#*:} >> results/micro/$kind-$build-$n.jsonl
			done
		done
		for case in $BODIES; do
			for build in $BUILDS; do
				BODIES_POOL=1 BODIES_CASE=$case taskset -c 3 $(bodies $build $target) 1 >> results/bodies/$kind-$build-$n.jsonl
			done
		done
	done
	echo "run $n $(date +%T)"
done
# Instructions once per case: the microbenchmark's by the difference of two
# run lengths, the bodies' over the units each reports.
for kind in aligned default; do
	target=target; [ $kind = aligned ] && target=target-jcc
	for build in $BUILDS; do
		for spec in $MICRO; do
			case=${spec%%:*}
			for iterations in 1000000 3000000; do
				perf stat -e instructions:u,cycles:u -x, -o results/counts/micro-$kind-$build-$case-$iterations.txt taskset -c 3 $(micro $build $target) $case $iterations > /dev/null
			done
		done
		for case in $BODIES; do
			name=${case%%/*}-${case#*/}
			BODIES_POOL=1 BODIES_CASE=$case perf stat -e instructions:u,cycles:u -x, -o results/counts/bodies-$kind-$build-$name.txt taskset -c 3 $(bodies $build $target) 1 > results/counts/bodies-$kind-$build-$name.jsonl
		done
	done
done
echo "all done $(date +%T)"
