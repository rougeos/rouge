#!/usr/bin/env bash
# Synthetic trackpad trace through Rune's inspect socket, Rune as shipped and with its own bounce:
# results/scroll/trace-{rune,bounce}.json (see dev/scroll_trace.py).
set -euo pipefail
source "$(dirname "$0")/env.sh"
mkdir -p "$SPIKE_DIR/results/scroll" "$SPIKE_BUILD/run"
for m in ${1:-rune bounce}; do
  timeout 120 python3 "$SPIKE_DIR/dev/scroll_trace.py" "$m" "$SPIKE_DIR/results/scroll/trace-$m.json" || echo "trace $m failed"
done
