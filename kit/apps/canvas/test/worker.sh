#!/usr/bin/env bash
# The app's thread does not stop behind a window that looks alive (T062; Linux, inside the build
# machine): starts a headless session at scale 1, runs test/worker.py (the canvas through a hot
# update and two switches; a built app whose worker ends or is stuck), stops the session.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$kit"
node packages/react/node/fonts.mjs check "the worker test"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
timeout 400 python3 apps/canvas/test/worker.py "$@"
