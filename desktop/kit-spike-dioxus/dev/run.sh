#!/usr/bin/env bash
# Build and start the demo inside the headless session (dev/session.sh start).
#
#   dev/run.sh [cpu|gpu] [--tab NAME] [other demo args]
#
# Env: PROFILE=release for an optimised build. The app's stdout/stderr go to
# /tmp/dx-session/demo.log; its agent socket is /tmp/dx-session/agent.sock.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
renderer=${1:-gpu}; shift || true
profile=${PROFILE:-debug}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/target/kit-spike-dioxus}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
flag=$([ "$profile" = release ] && echo --release || true)
(cd "$here" && cargo build $flag -p demo --bin rouge-dx-demo)

. /tmp/dx-session/env
pkill -f rouge-dx-demo 2>/dev/null || true
sleep 0.3
rm -f /tmp/dx-session/agent.sock
# On a machine with no GPU, wgpu finds Mesa's lavapipe (Vulkan) or llvmpipe (GL).
export ROUGE_RENDERER=$renderer
export ROUGE_AGENT_SOCKET=/tmp/dx-session/agent.sock
setsid "$CARGO_TARGET_DIR/$profile/rouge-dx-demo" "$@" > /tmp/dx-session/demo.log 2>&1 < /dev/null &
for _ in $(seq 100); do
  [ -S "$ROUGE_AGENT_SOCKET" ] && break
  sleep 0.1
done
sleep 1
echo "demo running (pid $(pgrep -f rouge-dx-demo | head -1)), renderer $renderer"
