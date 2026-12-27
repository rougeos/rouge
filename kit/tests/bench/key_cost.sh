#!/usr/bin/env bash
# What a key costs with what the window holds (tests/bench/key_cost.py): builds the app, starts a
# headless session at scale 1, measures, stops the session. Linux, with the native module built.
#   tests/bench/key_cost.sh [--keys 40] [--turns 2] [--out FILE]
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
(cd "$kit/packages/components/test/app" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry keyCost.tsx --css app.css --out dist/keyCost.mjs)
cd "$kit"
mkdir -p tests/run
eval "$(tests/lib/session.sh start 1 pixman)"
trap 'tests/lib/session.sh stop' EXIT
timeout 600 python3 tests/bench/key_cost.py "$@"
