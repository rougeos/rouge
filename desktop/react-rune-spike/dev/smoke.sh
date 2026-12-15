#!/usr/bin/env bash
# Run inside the Linux machine: launch the app in a headless sway session, wait, dump the
# accessibility tree from Rune's inspect socket and take a screenshot.
#   dev/smoke.sh [node|bun] [TAB] [SECONDS] [launch args...]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
rt=${1:-node}; tab=${2:-basics}; secs=${3:-4}; shift $(( $# > 3 ? 3 : $# )) || true
exe=$([ "$rt" = bun ] && echo /opt/bun-v1.4.5/bun || echo /opt/node-v26.15.0/bin/node)
export DO_NOT_TRACK=1
eval "$("$here/dev/session.sh" start 1)"
run=$here/run; mkdir -p "$run" "$here/results"
sock=$run/smoke.sock; rm -f "$sock"
cd "$here"
args=("$@"); [ ${#args[@]} -eq 0 ] && args=(--bundle dist/app.mjs)
DEMO_TAB=$tab DEMO_DB=$run/demo.db timeout $((secs + 20)) "$exe" dev/launch.mjs "${args[@]}" -- --inspect-socket "$sock" >"$run/smoke.out" 2>"$run/smoke.err" &
pid=$!
sleep "$secs"
python3 dev/rune_inspect.py "$sock" tree '{}' >"$run/tree.json" 2>/dev/null || echo "no tree"
grim "$here/results/smoke-$rt-$tab.png" || true
kill $pid 2>/dev/null || true; wait $pid 2>/dev/null || true
"$here/dev/session.sh" stop
echo "--- stderr"; tail -30 "$run/smoke.err"
echo "--- tree"; head -c 3000 "$run/tree.json"; echo
