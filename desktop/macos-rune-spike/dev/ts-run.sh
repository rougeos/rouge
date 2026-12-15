#!/usr/bin/env bash
# Runs the Linux proof's TypeScript prototype (ts/app.ts, unchanged) on macOS under Node and Bun.
set -euo pipefail
source "$(dirname "$0")/env.sh"
for rt in ${*:-node bun}; do
  timeout 60 python3 "$SPIKE_DIR/dev/ts_probe.py" "$rt" "$SPIKE_DIR/results/ts-$rt.json" || echo "$rt failed"
  sleep 0.5
done
