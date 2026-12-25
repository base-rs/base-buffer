#!/usr/bin/env bash
# Build the fan-out, session, bodies, leases and provbench binaries for each
# variant, default and aligned, each variant and kind in a target of its own.
set -eu
X=/tmp/opencode/step2/fix; export RUSTC_WRAPPER= TMPDIR=/tmp/opencode
for v in "$@"; do for k in default aligned; do
  f=""; [ $k = aligned ] && f="-C llvm-args=-x86-branches-within-32B-boundaries"
  export RUSTFLAGS="$f" CARGO_TARGET_DIR=$X/$v/t-$k
  b=branch; [ $v = main ] && b=main
  (cd $X/$v/bh-$b/benchmarks/websocket && cargo build -q --release --bin fanout --bin session)
  (cd $X/$v/bh-$b/benchmarks/bodies && cargo build -q --release)
  (cd $X/$v/bs-$b && cargo build -q --release -p base-scheduler-benchmark-buffers --bin leases)
  (cd $X/$v/provbench/$b && cargo build -q --release)
done; echo "built $v"; done
