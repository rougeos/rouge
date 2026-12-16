#!/usr/bin/env bash
# The list measurements in one command (docs/lists.md, "Measuring"): builds the demo bundle, then
# for each window (800x600 at scale 1, a large window at scale 2) starts a headless session and
# scrolls the React list in each mode and the template list under every script.
#   tests/bench/lists.sh [REPEAT] [SCRIPTS]
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
export DO_NOT_TRACK=1
repeat=${1:-1}
scripts=${2:-slow,wheel,fling-1200,fling-2500,fling-5000,jump,glide,pagedown}
(cd apps/demo && timeout 120 node ../../packages/react/node/cli.mjs build)
out=tests/results/lists
mkdir -p "$out"
run() { # scale res size label args...
  local scale=$1 res=$2 size=$3 label=$4; shift 4
  eval "$(SESS_RES=$res tests/lib/session.sh start "$scale")"
  python3 tests/bench/lists.py --size "$size" --repeat "$repeat" --scripts "$scripts" --out "$out/$label.json" "$@" || true
  tests/lib/session.sh stop >/dev/null 2>&1 || true
}
for w in "1 1920x1080 800x600 small" "2 3840x2160 1800x1000 large"; do
  set -- $w
  run "$1" "$2" "$3" "$4-big-fixed" --tab big --mode fixed
  run "$1" "$2" "$3" "$4-big-async" --tab big --mode async
  run "$1" "$2" "$3" "$4-big-sync" --tab big --mode sync
  run "$1" "$2" "$3" "$4-big-sync-single" --tab big --mode sync --single
  run "$1" "$2" "$3" "$4-template" --tab template --mode sync
done
