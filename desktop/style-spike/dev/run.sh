#!/usr/bin/env bash
# Run the dx-built style demo directly (no dx serve) inside the headless session.
#   dev/run.sh [demo args, e.g. --css FILE --dark]
set -euo pipefail
. /tmp/dx-session/env
pkill -f "[d]x serve" 2>/dev/null || true
pkill -f "app/[r]ouge-style-demo" 2>/dev/null || true
sleep 0.3
bin=$(ls -t "$CARGO_TARGET_DIR"/dx/*/rouge-style-demo/debug/linux/app/rouge-style-demo* | head -1)
export ROUGE_RENDERER=cpu ROUGE_AGENT_SOCKET=/tmp/dx-session/agent.sock
rm -f "$ROUGE_AGENT_SOCKET"
setsid "$bin" "$@" > /tmp/dx-session/style-demo.log 2>&1 < /dev/null &
for _ in $(seq 100); do [ -S "$ROUGE_AGENT_SOCKET" ] && break; sleep 0.1; done
sleep 1.5
echo "running $(basename "$bin") $*"
