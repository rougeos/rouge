#!/usr/bin/env bash
# Hot reload in one command (Linux, inside the build machine): starts a headless session at
# scale 1 and runs tests/bench/hmr.py, which edits the demo's sources and reverts them.
#   tests/bench/hmr.sh [OUT.json]
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
export DO_NOT_TRACK=1
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 600 python3 tests/bench/hmr.py "$@"
