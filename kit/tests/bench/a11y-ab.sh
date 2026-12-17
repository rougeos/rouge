#!/usr/bin/env bash
# T075, throwaway (branch kit/t075-ab, never merged): the accessibility A/B (tests/bench/a11y_ab.py)
# on the canvas built as a production bundle.   tests/bench/a11y-ab.sh [ROUNDS]   (from kit/)
set -euo pipefail
rounds=${1:-5}
out=${A11Y_AB_OUT:-$PWD/build/a11y-ab}
rm -rf "$out"; mkdir -p "$out/tmp"
TMPDIR=$out/tmp timeout 600 node packages/canvas/node/cli.mjs snapshot apps/canvas --out "$out/snap" --only Radii --keep > "$out/snap.log" 2>&1 || { tail -20 "$out/snap.log"; exit 1; }
bundle=$(ls -d "$out"/tmp/kit-canvas-snap-*/ | head -1)canvas.mjs
cp "$bundle" "$out/canvas-prod.mjs"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 1500 python3 tests/bench/a11y_ab.py "$out/canvas-prod.mjs" "$out" "$rounds"
