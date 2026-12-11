#!/usr/bin/env bash
# Step 3: scroll the 10,000-row list, then change a visible row and an
# off-screen row, and report which components re-rendered.
# Run the demo with DX_TRACE_RENDERS=1 (and LIVEDB_TRACE=1 for query tracing).
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
L=/tmp/dx-session/demo.log
dxa=tools/dxa
$dxa click tab-big; sleep 0.4
dev/input.sh move 900 400
for _ in $(seq "${1:-2}"); do dev/input.sh scroll 600; sleep 0.1; done
sleep 0.5
echo "after scrolling: $($dxa get big-summary | jq -r .name)"
for which in bump-first-visible bump-offscreen; do
  n0=$(wc -l < "$L")
  $dxa click "$which"; sleep 0.4
  echo "--- $which:"
  tail -n +$((n0 + 1)) "$L" | grep -v '^frame' | sed 's/SELECT id, label, value FROM items//' | cut -c1-160 || true
done
