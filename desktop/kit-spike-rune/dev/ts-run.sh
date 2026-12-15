#!/usr/bin/env bash
# Run inside the Linux machine: the TypeScript prototype under Node and Bun at scale 1.5.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
eval "$("$here/dev/session.sh" start 1.5)"
for rt in ${*:-node bun}; do
  timeout 40 python3 "$here/dev/ts_probe.py" "$rt" "$here/results/ts-$rt.json" || echo "$rt failed"
  sleep 0.5
done
"$here/dev/session.sh" stop
