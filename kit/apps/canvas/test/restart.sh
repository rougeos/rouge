#!/usr/bin/env bash
# The canvas keeps its selection and stage settings across a restart (Linux, inside the build
# machine): starts a headless session at scale 1, runs test/restart.py, stops the session.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$kit"
node packages/react/node/fonts.mjs check "the restart test"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 300 python3 apps/canvas/test/restart.py
