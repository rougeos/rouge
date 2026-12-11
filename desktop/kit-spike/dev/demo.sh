#!/usr/bin/env bash
# Start (or restart) kit-demo and wait until it has drawn a frame; optional screen to open.
#   dev/demo.sh [screen]     env: KIT_RENDERER, KIT_BIN, extra env passed through
set -euo pipefail
B=${KIT_BIN:-./target/release}
K="$B/kitctl"
pkill -x kit-demo 2>/dev/null || true
while pgrep -x kit-demo >/dev/null; do sleep 0.1; done
rm -f "$XDG_RUNTIME_DIR/kit-${KIT_AGENT_NAME:-demo}.sock"
(setsid "$B/kit-demo" > "${KIT_LOG:-/tmp/kit-demo.log}" 2>&1 < /dev/null &)
until $K tree >/dev/null 2>&1; do sleep 0.2; done      # tree replies after a frame
if [ $# -gt 0 ]; then $K click "tab-$1" >/dev/null; $K tree >/dev/null; sleep 0.3; fi
