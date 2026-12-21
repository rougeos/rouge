#!/usr/bin/env bash
# Typing in the Tasks app's answer field, key to frame (T293; test/key_delay.py): builds the app,
# starts a headless session at scale 1, runs the measurement, stops the session. Linux, inside
# the build machine or the workflow's container.
#   apps/tasks/test/key_delay.sh [--cases quiet,busy,...] [--keys N] [--out FILE]
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$kit/apps/tasks"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs
cd "$kit"
mkdir -p tests/run
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 600 python3 apps/tasks/test/key_delay.py "$@"
