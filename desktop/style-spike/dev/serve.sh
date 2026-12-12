#!/usr/bin/env bash
# Start `dx serve` for the style demo inside the headless session (the Dioxus spike's
# dev/session.sh start). Runs inside the machine, from the build workspace.
#
#   dev/serve.sh [extra env, e.g. KIT_CSS_WATCH=crates/style-demo/src]
# Log: /tmp/dx-session/dx-serve.log. Agent socket: /tmp/dx-session/agent.sock.
set -euo pipefail
. /tmp/dx-session/env
export ROUGE_RENDERER=cpu
export ROUGE_AGENT_SOCKET=/tmp/dx-session/agent.sock
rm -f "$ROUGE_AGENT_SOCKET"
pkill -f "[d]x serve" 2>/dev/null || true
pkill -f "app/[r]ouge-style-demo" 2>/dev/null || true
for kv in "$@"; do export "$kv"; done
setsid ~/.local/dx/dx serve -p style-demo --bin rouge-style-demo --features hot-reload \
  --platform linux --renderer native --hot-patch true --interactive false --verbose \
  > /tmp/dx-session/dx-serve.log 2>&1 < /dev/null &
echo "dx serve started (pid $!)"
