#!/usr/bin/env bash
# Start (or stop) a headless sway session with its own D-Bus session bus, for tests.
# Usage: source <(dev/session.sh start)   # prints the environment to use
#        dev/session.sh stop
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export XDG_RUNTIME_DIR=/tmp/kit-xdg
case "${1:-start}" in
  start)
    mkdir -p -m 700 "$XDG_RUNTIME_DIR"
    if [ ! -S "$XDG_RUNTIME_DIR/bus" ]; then
      dbus-daemon --session --fork --address="unix:path=$XDG_RUNTIME_DIR/bus" >/dev/null
    fi
    if ! pgrep -x sway >/dev/null; then
      WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 WLR_HEADLESS_OUTPUTS=1 \
        DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus" \
        setsid sway -c "$here/sway.conf" >"$XDG_RUNTIME_DIR/sway.log" 2>&1 < /dev/null &
      for _ in $(seq 50); do [ -S "$XDG_RUNTIME_DIR/wayland-1" ] && break; sleep 0.1; done
    fi
    sock=$(ls "$XDG_RUNTIME_DIR" | grep -E '^wayland-[0-9]+$' | head -1)
    swaysock=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.* 2>/dev/null | head -1)
    echo "export XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
    echo "export WAYLAND_DISPLAY=$sock"
    echo "export SWAYSOCK=$swaysock"
    echo "export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus"
    ;;
  stop)
    pkill -x sway || true
    pkill -f "dbus-daemon --session --fork --address=unix:path=$XDG_RUNTIME_DIR/bus" || true
    ;;
esac
