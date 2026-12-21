#!/usr/bin/env bash
# T356 probe (never merged): the canvas's switches as conformance times them, R times, the canvas
# held to CORES (as a 4-core runner) with Node's --trace-gc, so each switch's garbage collections
# are read from the canvas's log between its trace and the one before. Prints Panning's two rounds
# with their GC pauses, and every switch over 4 frames with its own.
set -uo pipefail
R=${1:-4}
CORES=${2:-0-3}
cd /src/kit
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
for i in $(seq 1 "$R"); do
  run=/tmp/t356-gc-$i
  rm -rf "$run"; mkdir -p "$run"
  KIT_TRACE=1 KIT_TRACE_NATIVE=1 KIT_CANVAS_DARK=0 KIT_INSPECT=$run/inspect.sock XDG_STATE_HOME=$run/state \
    KIT_CANVAS_CONTROL=$run/control.sock NODE_OPTIONS=--trace-gc \
    taskset -c "$CORES" node packages/canvas/node/cli.mjs dev apps/canvas > "$run/canvas.log" 2>&1 &
  for _ in $(seq 1 300); do grep -q '"first-frame"' "$run/canvas.log" 2>/dev/null && break; sleep 0.1; done
  python3 tests/bench/switch.py "$run" --rounds 2 > "$run/switch.jsonl" 2>&1
  pkill -f "cli.mjs dev apps/canvas" 2>/dev/null; sleep 1
  echo "=== run $i"
  [ -s "$run/switch.jsonl" ] && grep -q '"event": "switch"' "$run/switch.jsonl" || { echo "no switches; switch.jsonl:"; tail -5 "$run/switch.jsonl"; echo "canvas.log:"; grep -v "Scavenge\|Mark-Compact" "$run/canvas.log" | tail -15; }
  python3 - "$run" <<'PY'
import json, re, sys
run = sys.argv[1]
recs = [json.loads(l) for l in open(f"{run}/switch.jsonl") if l.startswith('{"event": "switch"')]
# The canvas's log in order: GC lines, and the reconciler's trace of each switch.
gcs, per_trace = [], []
for line in open(f"{run}/canvas.log", errors="replace"):
    i = line.find('{"event":"trace"')
    if i >= 0:
        try:
            t = json.loads(line[i:])
        except Exception:
            continue
        per_trace.append((t.get("at", 0), gcs))
        gcs = []
    elif "Mark-Compact" in line or "Scavenge" in line or "Minor Mark" in line:
        m = re.search(r"(Mark-Compact|Scavenge|Minor Mark-Sweep|Minor Mark-Compact)[^,]*?([\d.]+) \(([\d.]+)\) -> ([\d.]+) \(([\d.]+)\) MB, (?:pooled: [\d.]+ MB, )?([\d.]+) / ([\d.]+) ms", line)
        gcs.append((m.group(1), float(m.group(6)), float(m.group(2))) if m else (line.strip()[:120], -1.0, 0.0))
def gc_of(r):
    best = [g for at, g in per_trace if at >= r["pressedAt"] - 50]
    return best[0] if best else []
for r in recs:
    name = r["entry"].split("#")[-1]
    f = r.get("toPresentedFrames") or 0
    if name == "Panning" or f > 4:
        g = gc_of(r)
        j = r.get("js") or {}
        print(f"  {name:14} round {r['round']} frames {f:5.2f} render {j.get('renderMs')} "
              f"gc: {len(g)} ({', '.join(f'{k} {ms} ms at {mb} MB' for k, ms, mb in g if ms >= 1 or ms < 0) or 'none over 1 ms'})")
s = [json.loads(l) for l in open(f"{run}/switch.jsonl") if l.startswith('{"event": "summary"')]
print("  summary", s and {k: s[0].get(k) for k in ("median_frames", "worst_frames")})
PY
done
