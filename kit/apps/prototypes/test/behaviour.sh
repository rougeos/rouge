#!/usr/bin/env bash
# The prototypes' behaviour tests (Linux, inside the build machine): builds the test apps, starts
# a headless session at scale 1, runs test/behaviour.py, stops the session.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
node "$kit/packages/react/node/fonts.mjs" check "the prototypes' behaviour tests"
cd "$kit/apps/prototypes/test/app"
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry files.tsx --css app.css --out dist/files.mjs
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 300 python3 apps/prototypes/test/behaviour.py
