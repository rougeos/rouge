#!/usr/bin/env bash
# The shared resolver conformance test: the same class lists resolved by the TypeScript resolver
# (packages/style) and the Rust one (crates/style-resolve) must give the same style, or both be
# rejected. Needs node with the workspace's node_modules installed, and cargo.
#   tests/style-conformance/run.sh          the list: classes.txt, the demo's classes, the design tokens
#   tests/style-conformance/run.sh wide     every class Tailwind's engine lists (a report; exits 0)
# Results go to $KIT_RESULTS (default build/style-conformance under the kit folder). Prints a PASS
# or FAIL line for the class list and one for the components (the workflow's unit job runs it).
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
code=0
python3 "$here/compare.py" "$out/ts-$mode.json" "$out/rust-$mode.json" "$out/compare-$mode.json" >"$out/compare-$mode.txt" || code=$?
head -c 20000 "$out/compare-$mode.txt"
[ "$mode" = wide ] && exit 0
# One line per comparison, in the suites' form (PASS or FAIL and a name), for the CI summary.
summary=$(head -1 "$out/compare-$mode.txt")
if [ "$code" = 0 ]; then echo "PASS style-conformance.classes: $summary"; else echo "FAIL style-conformance.classes: $summary"; status=1; fi
# Components: the same components declared with Tiwi (components.tsx) and with tiwi!
# (crates/kit-macros/tests/ts_equality.rs) must give the same style, case by case.
node "$here/components.mjs" >"$out/ts-components.json"
code=0
result=$(KIT_TS_COMPONENTS="$out/ts-components.json" cargo test -q --manifest-path "$kit/Cargo.toml" -p kit-macros --test ts_equality -- --nocapture 2>&1) || code=$?
printf '%s\n' "$result" | grep -E "cases|differ|test result|panicked" || true
if [ "$code" = 0 ] && printf '%s\n' "$result" | grep -q "all equal to the TypeScript compiler's"; then
  echo "PASS style-conformance.components: $(printf '%s\n' "$result" | grep -m1 "all equal")"
else
  echo "FAIL style-conformance.components: the tiwi! components and the Tiwi ones differ, or the comparison did not run"; status=1
fi
exit $status
