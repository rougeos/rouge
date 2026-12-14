#!/usr/bin/env bash
# Rebuild-and-restart timings (Day has no hot reload).  hotreload.sh [debug|release]
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
mkdir -p "$HOME/day-spike/run"
eval "$(RES=1600x1000 ./session.sh start 900 700)"
timeout 3000 python3 "$here/hotreload.py" "${1:-debug}"
./session.sh stop
