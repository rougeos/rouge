#!/usr/bin/env bash
# Launch one screen of the demo in the running headless session, screenshot it, stop it.
#   desktop/kit-spike-day/shot.sh NAME SCREEN [SECONDS] [VAR=value ...]
# Needs the session environment (eval "$(./session.sh start W H)").
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
name=$1; screen=$2; secs=${3:-2}
shift 3 2>/dev/null || shift $#
bin=${DAY_SPIKE_BIN:-$HOME/day-spike/target/release/day-demo}
out=$here/results/shots
mkdir -p "$out" "$HOME/day-spike/run"
cd "$HOME/day-spike/run"
env DEMO_SCREEN="$screen" "$@" timeout 120 "$bin" >"$out/$name.log" 2>&1 &
pid=$!
sleep "$secs"
timeout 20 grim "$out/$name.png"
kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null
echo "== $name log:"
head -c 3000 "$out/$name.log"
