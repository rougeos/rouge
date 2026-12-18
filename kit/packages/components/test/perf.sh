#!/usr/bin/env bash
# Mount time and memory of 500 buttons and 500 switches against 1000 plain boxes (Linux, inside
# the build machine, headless). Three runs of each; prints one JSON line per run. The app does
# not exit by itself after reporting (the window stays open), so each run ends at its timeout.
# PERF_SCALE sets the session's scale (default 1).
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
node "$kit/packages/react/node/fonts.mjs" check "the mount measurement"
cd "$kit/packages/components/test/perf"
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry main.tsx --css ../app/app.css --out dist/app.mjs >/dev/null
cd "$kit"
eval "$(tests/lib/session.sh start ${PERF_SCALE:-1})" 2>/dev/null
trap 'tests/lib/session.sh stop 2>/dev/null' EXIT
for kind in boxes controls boxes controls boxes controls; do
  PERF_KIND=$kind RUNE_CPU_FIRST=only timeout 15 node packages/react/node/cli.mjs start --bundle packages/components/test/perf/dist/app.mjs --size 1600x1000 2>&1 | grep '^{"kind"' || true
done
