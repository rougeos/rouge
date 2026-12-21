#!/usr/bin/env bash
# T356 probe (never merged): the canvas's switches as conformance times them (tests/bench/switch.py
# over apps/canvas, two rounds), R times, with the native module built with `frame-profile` so each
# switch carries its frames by stage. Prints the Panning switches of both rounds whole, and the
# median of every entry's round 0 and round 1. Optional CORES (e.g. 0-3): the canvas held to them.
set -uo pipefail
R=${1:-6}
CORES=${2:-}
cd /src/kit
# The probe's renderer (apply.sh: the pin with the fallback patch, its option off here).
cargo build --release -p kit-node-host --features frame-profile 2>&1 | tail -2
cp target/release/libkit_node_host.so target/addon/kit_node_host.node.new && mv -f target/addon/kit_node_host.node.new target/addon/kit_node_host.node
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
for i in $(seq 1 "$R"); do
  run=/tmp/t356-switch-$i
  rm -rf "$run"; mkdir -p "$run"
  KIT_TRACE=1 KIT_TRACE_NATIVE=1 KIT_CANVAS_DARK=0 KIT_INSPECT=$run/inspect.sock XDG_STATE_HOME=$run/state \
    KIT_CANVAS_CONTROL=$run/control.sock RUNE_FRAME_LOG=$run/frames.jsonl \
    ${CORES:+taskset -c $CORES} node packages/canvas/node/cli.mjs dev apps/canvas > "$run/canvas.log" 2>&1 &
  pid=$!
  for _ in $(seq 1 300); do grep -q '"first-frame"' "$run/canvas.log" 2>/dev/null && break; sleep 0.1; done
  python3 tests/bench/switch.py "$run" --rounds 2 > "$run/switch.jsonl" 2>&1
  kill $pid 2>/dev/null; sleep 1; pkill -f "cli.mjs dev apps/canvas" 2>/dev/null
  echo "=== run $i"
  grep '"event": "switch"' "$run/switch.jsonl" | grep 'Panning' | sed 's/^/PANNING /'
  grep '"event": "summary"' "$run/switch.jsonl"
  python3 - "$run/switch.jsonl" <<'PY'
import json, sys
recs = [json.loads(l) for l in open(sys.argv[1]) if l.startswith('{"event": "switch"')]
by = {}
for r in recs:
    by.setdefault(r["entry"].split("#")[-1], {})[r["round"]] = r.get("toPresentedFrames")
late = sorted(((v.get(1) or 0) - (v.get(0) or 0), k, v.get(0), v.get(1)) for k, v in by.items())
print("ROUND1-MINUS-ROUND0 (frames), the five most slowed by a revisit:", [(k, a, b) for _, k, a, b in late[-5:]])
PY
done
