#!/usr/bin/env bash
# (Re)start the app under `gtkx dev` (Vite, Fast Refresh) in the headless session, detached,
# with a hard timeout; log in /tmp/rgtk-dev.log. Extra env vars pass through.
#   tools/dev.sh [timeout-secs]
here=$(cd "$(dirname "$0")" && pwd)
"$here/kill.sh"
cd "${APP_DIR:-$HOME/rgtk/app}"
setsid "$here/run.sh" -t "${1:-1500}" -- npx gtkx dev >/tmp/rgtk-dev.log 2>&1 </dev/null &
for _ in $(seq 120); do
  grep -q '"first-frame"' /tmp/rgtk-dev.log 2>/dev/null && break
  sleep 0.25
done
grep -v -i -E 'vulkan|mesa|^$' /tmp/rgtk-dev.log | tail -5
