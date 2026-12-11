#!/usr/bin/env bash
# Start (or reuse) a headless sway on its own Wayland socket, rendering with pixman (CPU).
# Prints the WAYLAND_DISPLAY to export. Usage: eval "$(dev/compositor.sh)"
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
sock="wayland-spike"
if [ ! -S "$XDG_RUNTIME_DIR/$sock" ] || ! pgrep -f "sway -c $here/sway.conf" >/dev/null; then
  rm -f "$XDG_RUNTIME_DIR/$sock" "$XDG_RUNTIME_DIR/$sock.lock"
  WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    nohup sway -c "$here/sway.conf" >"/tmp/react-spike-sway.log" 2>&1 &
  for _ in $(seq 50); do
    # sway names its socket wayland-N; link a stable name to it.
    s=$(ls "$XDG_RUNTIME_DIR" | grep -E '^wayland-[0-9]+$' | head -1 || true)
    if [ -n "$s" ]; then ln -sf "$XDG_RUNTIME_DIR/$s" "$XDG_RUNTIME_DIR/$sock"; break; fi
    sleep 0.1
  done
fi
echo "export WAYLAND_DISPLAY=$sock XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
