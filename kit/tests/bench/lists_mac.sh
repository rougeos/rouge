#!/usr/bin/env bash
# The list measurements on macOS, off screen (tests/bench/lists_mac.py), with the macOS build's
# environment (apps/canvas/dev/mac-env.sh): builds what is stale and the demo bundle, then runs.
#   tests/bench/lists_mac.sh [--size WxH] [--scale N] [--repeat N] [--out FILE]
set -euo pipefail
source "$(dirname "$0")/../../apps/canvas/dev/mac-env.sh"
"$CANVAS_DEV/build-mac"
export HOME=$KIT_MAC_BUILD/home   # the renderer's pipeline cache goes under build/ (see open-mac)
export KIT_LISTS_TMP=$KIT_MAC_BUILD/tmp
cd "$KIT"
(cd apps/demo && node ../../packages/react/node/cli.mjs build >/dev/null)
exec python3 tests/bench/lists_mac.py "$@"
