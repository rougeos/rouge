#!/usr/bin/env bash
# Build and start the layer-shell panel (crates/panel) in the headless session.
#   dev/panel.sh [start|stop]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
profile=${PROFILE:-debug}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/target/kit-spike-dioxus}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
pkill -x rouge-dx-panel 2>/dev/null || true
[ "${1:-start}" = stop ] && exit 0
flag=$([ "$profile" = release ] && echo --release || true)
(cd "$here" && cargo build $flag -p panel --bin rouge-dx-panel)
. /tmp/dx-session/env
setsid "$CARGO_TARGET_DIR/$profile/rouge-dx-panel" > /tmp/dx-session/panel.log 2>&1 < /dev/null &
sleep 2
echo "panel running (pid $(pgrep -x rouge-dx-panel || echo none))"
