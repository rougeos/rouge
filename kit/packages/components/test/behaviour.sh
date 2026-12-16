#!/usr/bin/env bash
# The components' behaviour and accessibility tests (Linux, inside the build machine): builds the
# test app, starts a headless session at scale 1, runs test/behaviour.py, stops the session.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
node "$kit/packages/react/node/fonts.mjs" check "the behaviour tests"
cd "$kit/packages/components/test/app"
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry main.tsx --css app.css --out dist/app.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry desktop.tsx --css app.css --out dist/desktop.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry tables.tsx --css app.css --out dist/tables.mjs
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 300 python3 packages/components/test/behaviour.py
