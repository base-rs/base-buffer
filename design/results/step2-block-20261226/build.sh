#!/usr/bin/env bash
set -eu
X=/tmp/opencode/step2/fix2; export RUSTC_WRAPPER= TMPDIR=/tmp/opencode
for v in "$@"; do for k in default aligned; do
  f=""; [ $k = aligned ] && f="-C llvm-args=-x86-branches-within-32B-boundaries"
  export RUSTFLAGS="$f" CARGO_TARGET_DIR=$X/$v/t-$k
  (cd $X/$v/bh-branch/benchmarks/websocket && cargo build -q --release --bin session --bin fanout)
  (cd $X/$v/bs-branch && cargo build -q --release -p base-scheduler-benchmark-buffers --bin leases)
  (cd $X/$v/provbench/branch && cargo build -q --release)
done; echo "built $v"; done
