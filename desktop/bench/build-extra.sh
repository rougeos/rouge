#!/usr/bin/env bash
# Builds the benchmark's extra minimal binaries inside a copy of each spike's source, reusing
# the spike's existing release build cache in its OrbStack machine so only the spike's own crate
# and the new binary compile.
#
#   desktop/bench/fetch-sources.sh            # on the host: extract the spike branches
#   desktop/bench/build-extra.sh xilem        # inside the Xilem machine
#   desktop/bench/build-extra.sh dioxus       # inside the Dioxus machine
#
# BENCH_BUILD (default <repo>/build/bench) holds the extracted sources and receives the binaries
# in $BENCH_BUILD/bin. SPIKE_TARGET is the spike's existing cargo target directory.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
out=${BENCH_BUILD:-$repo/build/bench}
export PATH=$HOME/.cargo/bin:$PATH
export CARGO_BUILD_JOBS=3
mkdir -p "$out/bin"
case "${1:?xilem|dioxus}" in
xilem)
  src=$out/src/xilem/desktop/kit-spike
  export CARGO_TARGET_DIR=${SPIKE_TARGET:-$HOME/kit-spike-target}
  cp "$here/apps/xilem-min.rs" "$src/src/bin/kit-min.rs"
  cd "$src"
  timeout 3600 cargo build --release --bin kit-min
  cp "$CARGO_TARGET_DIR/release/kit-min" "$out/bin/xilem-min"
  ;;
dioxus)
  src=$out/src/dioxus/desktop/kit-spike-dioxus
  export CARGO_TARGET_DIR=${SPIKE_TARGET:-$HOME/target/kit-spike-dioxus}
  cp "$here/apps/dioxus-min.rs" "$src/crates/minimal/src/main.rs"
  cd "$src"
  timeout 3600 cargo build --release -p minimal
  cp "$CARGO_TARGET_DIR/release/rouge-dx-minimal" "$out/bin/dioxus-min"
  ;;
esac
echo "built into $out/bin"
