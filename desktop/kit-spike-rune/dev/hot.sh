#!/usr/bin/env bash
# Run inside the Linux machine. Step 11: Rune's own hot-reload loop (scripts/rune-dev --local, which
# runs Dioxus CLI 0.7.10's `dx serve --hot-patch` with subsecond) on the demo, then dev/hot_probe.py.
# dx's telemetry is turned off (DX_TELEMETRY_ENABLED=false and `dx config set disable-telemetry`).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
"$here/dev/sync.sh"
app=$HOME/rune-spike/app
work=$HOME/rune-spike/run/hot; rm -rf "$work"; mkdir -p "$work"
export RUNE_DX=$HOME/rune-spike/tools/dx/dx DX_TELEMETRY_ENABLED=false CARGO_BUILD_JOBS=3
(cd "$app/demo" && "$RUNE_DX" config set disable-telemetry true >/dev/null 2>&1 || true)
eval "$("$here/dev/session.sh" start 1.5)"
cd "$app"
DEMO_DB=$work/demo.db DEMO_TAB=basics setsid timeout 5400 python3 "$HOME/rune-spike/rune/scripts/rune-dev" --local \
  --manifest-path "$app/demo/Cargo.toml" --patch 'src/*.rs' -- --inspect-socket "$work/i.sock" >"$work/dev.log" 2>&1 </dev/null &
dev=$!
echo "rune-dev pid $dev"
timeout 5000 python3 "$here/dev/hot_probe.py" "$work/i.sock" "$here/results/hot.json" 2>&1 | tee "$work/probe.log"
grim "$here/results/hot-last.png" || true
kill -- -"$dev" 2>/dev/null || kill "$dev" 2>/dev/null || true
sleep 1
"$here/dev/session.sh" stop
cp "$work/dev.log" "$here/results/hot-dev.log"
