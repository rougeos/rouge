#!/usr/bin/env bash
# The shared resolver conformance test: the same class lists resolved by the TypeScript resolver
# (packages/style) and the Rust one (crates/style-resolve) must give the same style, or both be
# rejected. Needs node with the workspace's node_modules installed, and cargo.
#   tests/style-conformance/run.sh          the list: classes.txt, the demo's classes, the design tokens
#   tests/style-conformance/run.sh wide     every class Tailwind's engine lists (a report; exits 0)
# Results go to $KIT_RESULTS (default build/style-conformance under the kit folder).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
kit=$(cd "$here/../.." && pwd)
out=${KIT_RESULTS:-$kit/build/style-conformance}
mkdir -p "$out"
mode=${1:-list}
if [ "$mode" = wide ]; then
  node "$here/ts.mjs" wide "$out/lines-wide.txt"
  lines=$out/lines-wide.txt
else
  node "$here/ts.mjs" lines "$here/classes.txt" "$out/lines.txt"
  lines=$out/lines.txt
fi
node "$here/ts.mjs" resolve "$lines" >"$out/ts-$mode.json"
cargo run -q --release --manifest-path "$kit/Cargo.toml" -p kit-style-resolve --bin style-resolve-json -- "$lines" >"$out/rust-$mode.json"
status=0
python3 "$here/compare.py" "$out/ts-$mode.json" "$out/rust-$mode.json" "$out/compare-$mode.json" >"$out/compare-$mode.txt" || status=$?
head -c 20000 "$out/compare-$mode.txt"
[ "$mode" = wide ] && exit 0
# Components: the same components declared with Tiwi (components.tsx) and with tiwi!
# (crates/kit-macros/tests/ts_equality.rs) must give the same style, case by case.
node "$here/components.mjs" >"$out/ts-components.json"
KIT_TS_COMPONENTS="$out/ts-components.json" cargo test -q --manifest-path "$kit/Cargo.toml" -p kit-macros --test ts_equality -- --nocapture 2>&1 | grep -E "cases|differ|test result|panicked" || status=1
exit $status
