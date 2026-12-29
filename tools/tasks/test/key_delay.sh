#!/usr/bin/env bash
# Typing in the Tasks app's answer field, key to frame (T293; test/key_delay.py): builds the app,
# starts a headless session at scale 1, runs the measurement, stops the session. Linux, inside
# the build machine or the workflow's container.
#   [KEY_DELAY_SCALE=2] [KEY_DELAY_ASSISTIVE=1] tools/tasks/test/key_delay.sh [--cases quiet,busy,...] [--keys N] [--out FILE]
# KEY_DELAY_SCALE: the output's scale (1 by default); KEY_DELAY_ASSISTIVE: the session reads the
# window's accessibility tree, as a screen reader or an automation tool does.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../../kit" && pwd)
cd "$kit/../tools/tasks"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs
cd "$kit"
mkdir -p tests/run
eval "$(tests/lib/session.sh start "${KEY_DELAY_SCALE:-1}" pixman ${KEY_DELAY_ASSISTIVE:+assistive})"
trap 'tests/lib/session.sh stop' EXIT
timeout 600 python3 ../tools/tasks/test/key_delay.py "$@"
