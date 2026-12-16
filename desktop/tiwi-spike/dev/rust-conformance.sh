#!/usr/bin/env bash
# Run inside the Linux machine: the conformance test between the TypeScript resolver (the React
# layer's tailwind-rune, Tailwind's own engine) and the Rust one (tw-resolve), over
# rust/conformance/classes.txt. REACT_LAYER points at a copy of desktop/react-rune-spike with its
# node_modules (only tailwindcss and packages/tailwind-rune are used).
#   dev/rust-conformance.sh [REACT_LAYER]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
layer=${1:-$HOME/tiwi-spike/rust/tsref}
export PATH=/opt/node-v26.15.0/bin:$PATH CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/tiwi-spike/rust/target-tools}
work=$(mktemp -d)
timeout 600 nice cargo run -q --release --manifest-path "$here/rust/Cargo.toml" -p tw-resolve --bin tw-resolve-json -- \
  "$layer/app/src/app.css" "$here/rust/conformance/classes.txt" >"$work/rust.json"
timeout 120 node "$here/dev/conformance-ts.mjs" "$layer" "$here/rust/conformance/classes.txt" >"$work/ts.json"
python3 "$here/dev/conformance-compare.py" "$work/ts.json" "$work/rust.json" "$here/results/rust-conformance.json"
rm -rf "$work"
