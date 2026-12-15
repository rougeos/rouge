#!/usr/bin/env bash
# In-app checks of the React demo on macOS (no system input): react/check.sh [node|bun]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../dev/env.sh"
rt=${1:-node}
react="$SPIKE_BUILD/react-src/desktop/react-rune-spike"
mkdir -p "$SPIKE_DIR/results/react" "$SPIKE_BUILD/run/react"
export DO_NOT_TRACK=1
timeout -s INT 120 python3 -u "$here/check.py" "$rt" "$react" "$SPIKE_BUILD/run/react" "$SPIKE_DIR/results/react/check-$rt.json" > "$SPIKE_BUILD/run/react/check-$rt.out" 2>&1 || echo "check exited with $?"
pkill -f "launch.mjs --bundle" 2>/dev/null || true
python3 - "$SPIKE_DIR/results/react/check-$rt.json" <<'EOF'
import json, sys
d = json.load(open(sys.argv[1]))
for k, v in d["checks"].items():
    print(k, {kk: vv for kk, vv in v.items() if kk != "reply"} if isinstance(v, dict) else v)
print("external_write_ms", d.get("external_write_ms"), "snap", d.get("snap"), "footprint", d.get("footprint"), "exit", d.get("exit_code"))
EOF
