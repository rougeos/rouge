#!/usr/bin/env bash
# The full measurement matrix, written to results/measurements.jsonl (one JSON line per sample).
# For each runtime and layer: RUNS single-instance runs (start-up median, idle memory), then one
# run with three instances (marginal memory of the 2nd and 3rd app). Run with no build running.
#   tools/measure-all.sh            (needs: npm run build:native, node tools/build.mjs [qjs])
set -uo pipefail
cd "$(dirname "$0")/.."
out="${OUT:-results/measurements.jsonl}"
RUNS="${RUNS:-5}"
RUNTIMES="${RUNTIMES:-node bun deno qjs llrt}"
: > "$out"
note() { echo "{\"note\":\"$1\",\"load\":\"$(cut -d' ' -f1-3 /proc/loadavg)\",\"at\":\"$(date -Is)\"}" | tee -a "$out"; }
one() { # runtime bundle layer instances
  timeout 120 tools/measure.sh "$1" "$2" "$4" | sed "s/^{/{\"layer\":\"$3\",/" | tee -a "$out"
}
note start
for rt in $RUNTIMES; do
  # LLRT's fs lacks existsSync, so it runs the stubbed bundles built for qjs-host.
  d=dist; { [ "$rt" = qjs ] || [ "$rt" = llrt ]; } && d=dist-qjs
  for layer in l0-bare l1-react-noop l2-window hello app; do
    # LLRT has no Node-API (no addon) and no SQLite: bare and React-only layers.
    if [ "$rt" = llrt ] && [ "$layer" != l0-bare ] && [ "$layer" != l1-react-noop ]; then continue; fi
    for r in $(seq "$RUNS"); do one "$rt" "$d/$layer.mjs" "$layer" 1 || true; done
  done
  for layer in hello app; do
    [ "$rt" = llrt ] && continue
    one "$rt" "$d/$layer.mjs" "$layer" 3 || true
  done
  note "done $rt"
done
