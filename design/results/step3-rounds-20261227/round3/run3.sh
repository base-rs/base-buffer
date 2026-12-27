#!/usr/bin/env bash
# Round 3 on hana, by the user's decision of 2026-12-27 ("Let's try (a)"):
#  1. user instructions a request for the whole gate set, with builds of one
#     codegen unit (CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1) for main and the
#     candidate alike, default and aligned, five repeats a build (counts.py):
#     hello's server on every backend, scoped and spawned; the client
#     benchmark's client on its 20 paths; its proxy on the 20 cases, heap and
#     pooled;
#  2. the client benchmark's one timing miss of round 2, base-open over TCP at
#     32 connections, on the normal release builds, default and aligned, ten
#     invocations a build, alternating.
# Built under the lock; falcon and jellyfin are stopped only while measuring,
# and restarted however it exits.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
cd "$HERE"
SMOKE=${SMOKE:-}
if [ -n "$SMOKE" ]; then R10="1 2"; CS=0.5; CR=1; else R10="1 2 3 4 5 6 7 8 9 10"; CS=5; CR=5; fi
echo $$ > run.pid
if [ -z "$SMOKE" ]; then exec 9</tmp/base-benchmark-host.lock; flock 9; fi
stopped=0
restart() {
	if [ $stopped = 1 ]; then
		sudo -n systemctl start falcon.service
		sudo -n systemctl start jellyfin.service
		sleep 5
		systemctl is-active --quiet falcon.service || sudo -n systemctl start falcon.service
		systemctl is-active --quiet jellyfin.service || sudo -n systemctl start jellyfin.service
	fi
	[ -n "$SMOKE" ] || echo "falcon: $(systemctl is-active falcon.service) jellyfin: $(systemctl is-active jellyfin.service)"
	rm -f "$HERE/run.pid"
}
trap restart EXIT
echo "lock held $(date +%T)"
T=$HERE/trees
LOAD=${LOAD:-$HERE/tools/bin/base-benchmark-load}
JCC_CONFIG="build.rustflags=['-C','llvm-args=-x86-branches-within-32B-boundaries']"
C=${CANDIDATE:-simplify}
declare -A TREE=([main]=$T/base-http-gate [$C]=$T/base-http-$C)
# Kinds: default and aligned as in rounds 1 and 2; cg1 and cg1-aligned the
# same with one codegen unit.
config() { case $1 in aligned|cg1-aligned) echo --config "$JCC_CONFIG";; esac; }
units() { case $1 in cg1*) echo CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1;; *) echo CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16;; esac; }
bin() { echo $HERE/build/$1/$2/$3/release/$4; }
order() { if [ $(($1 % 2)) = 0 ]; then echo "$C main"; else echo "main $C"; fi; }
FROM=${FROM:-0}
for build in main $C; do
	for kind in default aligned cg1 cg1-aligned; do
		for b in hello client; do
			(cd ${TREE[$build]}/benchmarks/$b && env -u RUSTFLAGS $(units $kind) cargo build -q --release --locked $(config $kind) --target-dir $HERE/build/$build/$b/$kind)
		done
	done
done
echo "built $(date +%T)"
for t in $T/*; do [ -z "$(git -C $t status --porcelain)" ] || { echo "$t modified"; git -C $t status --porcelain; exit 1; }; done
mkdir -p results/counts results/client
if [ -z "$SMOKE" ]; then
	sudo -n systemctl stop falcon.service
	sudo -n systemctl stop jellyfin.service
	stopped=1
	echo "falcon: $(systemctl is-active falcon.service || true) jellyfin: $(systemctl is-active jellyfin.service || true)"
	sleep 30
fi
uptime

if [ $FROM -le 1 ]; then
# 1. Instructions a request, one codegen unit. The roles not measured are
# main's normal build of the same kind, as in rounds 1 and 2.
for kind in cg1 cg1-aligned; do
	normal=default; [ $kind = cg1-aligned ] && normal=aligned
	for w in hello client proxy; do
		b=client; [ $w = hello ] && b=hello
		python3 -I harness/counts.py $w main=$(bin main $b $kind base-http-$b-benchmark) \
			$C=$(bin $C $b $kind base-http-$b-benchmark) \
			--driver $(bin main client $normal base-http-client-benchmark) --load $LOAD \
			--out results/counts/$kind.jsonl --repeats $( [ -n "$SMOKE" ] && echo 1 || echo 5 ) --seconds $( [ -n "$SMOKE" ] && echo 0.5 || echo 4 ) --kind $kind \
			$( [ -n "$SMOKE" ] && [ $w = proxy ] && echo --only both-65536/1/base-open/False/True || true )
		echo "counts $kind $w $(date +%T)"
	done
done
fi

if [ $FROM -le 2 ]; then
# 2. The client path, normal builds, ten invocations a build, alternating.
for kind in default aligned; do
	for n in $R10; do
		for build in $(order $n); do
			(cd ${TREE[$build]}/benchmarks/client && python3 -I run.py --binary $(bin $build client $kind base-http-client-benchmark) \
				--toolchain '' $( [ $kind = aligned ] && echo --cargo-config "$JCC_CONFIG" ) \
				--output $HERE/results/client/$kind/$build-$n --transports tcp \
				--implementations base-open \
				--repeats 1 --seconds $CS --warmup 1 --concurrency 32 --client-cpus 1 --server-cpus 2,3) \
				> results/client/$kind-$build-$n.log 2>&1
		done
		echo "client $kind $n $(date +%T)"
	done
done
fi
echo "all done $(date +%T)"
