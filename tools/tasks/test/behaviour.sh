#!/usr/bin/env bash
# The Tasks app's behaviour checks (Linux, inside the build machine): builds the app, starts a
# headless session at scale 1, runs test/behaviour.py, stops the session. TASK_TOOL names
# tools/task when kit/ is a copy without the repository around it.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../../kit" && pwd)
node "$kit/packages/cli/node/fonts.mjs" check "the Tasks app's behaviour tests"
cd "$kit/../tools/tasks"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs
if [ "${1:-}" = "--build-only" ]; then exit 0; fi
cd "$kit"
mkdir -p tests/run
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 300 python3 ../tools/tasks/test/behaviour.py
