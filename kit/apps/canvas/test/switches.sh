#!/usr/bin/env bash
# The canvas's switch recorder writes one line per change of entry and per hot update, under its
# cap (Linux, inside the build machine): starts a headless session at scale 1, runs
# test/switches.py, stops the session.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$kit"
node packages/react/node/fonts.mjs check "the switch recorder test"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 300 python3 apps/canvas/test/switches.py
