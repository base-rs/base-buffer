#!/usr/bin/env bash
# Buffer model step 2 on hana: main (base-buffer 0.3.0, base-scheduler
# cfa7cf3, base-http ceba6e31), the bottom-crate branch (branch), and the
# branch without #[inline] on Slab::release (release), default and aligned
# builds. Five alternating rounds, each case in a process of its own, the
# builds alternating within each case: base-scheduler's pool hot paths
# (leases, one thread on CPU 3, two sharing a pool on CPUs 2 and 3) and pooled
# receives (sockets, files, pipeline, on CPUs 2 and 3); pooled StreamBuffer
# paths through with_pool or with_provider (provbench); base-http's bodies,
# pooled and not, its WebSocket session, and fan-out, on CPU 3. Then small
# gathered sends with their storage at eight places, aligned, and instruction
# counts once for the pool's paths. Built under the lock; falcon and jellyfin
# are stopped only while measuring, and restarted however it exits.
set -euo pipefail
HERE=$HOME/Developer/claude-bench/step2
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
BUILDS="main branch release"
for build in $BUILDS; do
	for kind in default aligned; do
		flags=""; target=target
		if [ $kind = aligned ]; then flags="$JCC"; target=target-jcc; fi
		export RUSTFLAGS="$flags" CARGO_TARGET_DIR=$target
		(cd $HERE/bs-$build && cargo build -q --release -p base-scheduler-benchmark-buffers --bin leases --bin sockets --bin files --bin pipeline)
		(cd $HERE/bh-$build/benchmarks/websocket && cargo build -q --release --bin session --bin fanout)
		(cd $HERE/bh-$build/benchmarks/bodies && cargo build -q --release)
		(cd $HERE/provbench/$build && cargo build -q --release)
		unset RUSTFLAGS CARGO_TARGET_DIR
	done
done
echo "built $(date +%T)"
mkdir -p results/sched results/micro results/bodies results/session results/fanout results/shift results/counts
sudo -n systemctl stop falcon.service
sudo -n systemctl stop jellyfin.service
stopped=1
echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
sleep 30
uptime
sb() { echo $HERE/bs-$1/$2/release/$3; }
tag() { sed "s|^{|{\"build\":\"$1\",\"label\":\"$2\",|"; }
LEASES="1:20000000:shared:plain:3 1:20000000:shared:frozen:3 2:10000000:shared:plain:2,3 2:10000000:shared:frozen:2,3"
MICRO="acquire:20000000 read:100000000 take_front:20000000 fence:100000000"
SESSION_CASES=""
for k in binary binary-kept text text-unchecked text-mixed text-mixed-unchecked fragmented text-kept fragmented-text; do
	for s in 16 125 1024 16384 65536 1048576; do SESSION_CASES="$SESSION_CASES $k/$s"; done
done
BODIES_CASES=""
for f in length chunked-8k chunked-64k; do for s in 16384 65536; do BODIES_CASES="$BODIES_CASES read-$f/$s"; done; done
for f in length chunked chunked-8k; do BODIES_CASES="$BODIES_CASES forward-$f/0"; done
for f in length chunked; do for k in kept each; do BODIES_CASES="$BODIES_CASES small-$f-$k/1024"; done; done
for s in 1024 65536 1048576 16777216; do for k in respond-owned respond-shared respond-static; do BODIES_CASES="$BODIES_CASES $k/$s"; done; done
for p in 64 1024 4096 8192 16384; do BODIES_CASES="$BODIES_CASES channel-$p/$p"; done
FANOUT_CASES=""
for m in shared built adopted assembled direct; do
	for s in 16 125 1024 2049 2050 16384 65536 1048576; do
		for r in 1 16 256; do FANOUT_CASES="$FANOUT_CASES $m/$s/$r"; done
	done
done
for n in 1 2 3 4 5; do
	for kind in default aligned; do
		target=target; [ $kind = aligned ] && target=target-jcc
		out=results/sched/$kind-$n.jsonl
		for spec in $LEASES; do
			IFS=: read threads iterations sharing frozen cpus <<< "$spec"
			for build in $BUILDS; do
				taskset -c $cpus $(sb $build $target leases) $threads $iterations $sharing $frozen | tag $build "leases ${threads}t $frozen" >> $out
			done
		done
		for backend in tokio native iouring; do
			modes="pool shared"; [ $backend = iouring ] && modes="pool shared multi multi-retain"
			for mode in $modes; do for size in 64 65536; do for build in $BUILDS; do
				taskset -c 2,3 $(sb $build $target sockets) $backend $mode $size 100000 1 tcp | tag $build "sockets $backend $mode $size" >> $out
			done; done; done
			for mode in serial join submit; do for size in 4096 65536; do for build in $BUILDS; do
				taskset -c 2,3 $(sb $build $target files) $backend $mode $size 268435456 1 | tag $build "files $backend $mode $size" >> $out
			done; done; done
		done
		for mode in copy registered-copy zc fixed-zc; do for size in 4096 65536; do for build in $BUILDS; do
			taskset -c 2,3 $(sb $build $target pipeline) $mode tcp $size 1 20000 pooled local | tag $build "pipeline $mode $size" >> $out
		done; done; done
		for spec in $MICRO; do for build in $BUILDS; do
			taskset -c 3 $HERE/provbench/$build/$target/release/provbench ${spec%%:*} ${spec#*:} | tag $build "micro ${spec%%:*}" >> results/micro/$kind-$n.jsonl
		done; done
		for case in $BODIES_CASES; do for pool in 0 1; do for build in $BUILDS; do
			b=$HERE/bh-$build/benchmarks/bodies/$target/release/base-http-bodies-benchmark
			if [ $pool = 1 ]; then e="BODIES_POOL=1"; else e="X=1"; fi
			env $e BODIES_CASE=$case taskset -c 3 $b 1 | tag $build "bodies pool=$pool $case" >> results/bodies/$kind-$n.jsonl
		done; done; done
		for case in $SESSION_CASES; do for build in $BUILDS; do
			SESSION_CASE=$case taskset -c 3 $HERE/bh-$build/benchmarks/websocket/$target/release/session 1 | tag $build "session $case" >> results/session/$kind-$n.jsonl
		done; done
		for case in $FANOUT_CASES; do for build in $BUILDS; do
			FANOUT_CASE=$case taskset -c 3 $HERE/bh-$build/benchmarks/websocket/$target/release/fanout 0.5 | tag $build "fanout $case" >> results/fanout/$kind-$n.jsonl
		done; done
	done
	echo "run $n $(date +%T)"
done
# Small sends, gathered, aligned, with their storage at eight places.
for n in 1 2 3; do
	for mode in shared direct built; do for size in 16 125 1024; do for recipients in 1 16; do
		for shift in 0 528 1040 1552 2064 2576 3088 3600; do for build in $BUILDS; do
			FANOUT_SHIFT=$shift FANOUT_CASE=$mode/$size/$recipients taskset -c 3 $HERE/bh-$build/benchmarks/websocket/target-jcc/release/fanout 0.3 \
				| sed "s/^{/{\"shift\":$shift,/" | tag $build "shift $mode/$size/$recipients $shift" >> results/shift/$n.jsonl
		done; done
	done; done; done
	echo "shift $n $(date +%T)"
done
# Instructions once for the pool's paths, by the difference of two run lengths.
for kind in default aligned; do
	target=target; [ $kind = aligned ] && target=target-jcc
	for build in $BUILDS; do
		for frozen in plain frozen; do for iterations in 1000000 3000000; do
			perf stat -e instructions:u,cycles:u -x, -o results/counts/leases-$kind-$build-$frozen-$iterations.txt taskset -c 3 $(sb $build $target leases) 1 $iterations shared $frozen > /dev/null
		done; done
		for spec in $MICRO; do for iterations in 1000000 3000000; do
			perf stat -e instructions:u,cycles:u -x, -o results/counts/micro-$kind-$build-${spec%%:*}-$iterations.txt taskset -c 3 $HERE/provbench/$build/$target/release/provbench ${spec%%:*} $iterations > /dev/null
		done; done
	done
done
echo "all done $(date +%T)"
