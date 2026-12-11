#!/usr/bin/env bash
# Start or stop a headless sway session for testing, with its own D-Bus session bus.
#
#   dev/session.sh start [WIDTHxHEIGHT] [SCALE]   start sway headless (default 1920x1080, scale 1)
#   dev/session.sh stop
#   dev/session.sh env                            print the environment to source: eval "$(dev/session.sh env)"
#
# sway draws with its pixman (CPU) renderer; clients render on Mesa's lavapipe / llvmpipe.
set -euo pipefail

STATE="${XDG_RUNTIME_DIR:?}/gpui-spike"
mkdir -p "$STATE"
HERE="$(cd "$(dirname "$0")" && pwd)"

case "${1:-}" in
start)
  size="${2:-1920x1080}"
  scale="${3:-1}"
  "$0" stop >/dev/null 2>&1 || true
  # Own session bus, so AT-SPI and fcitx5 are scoped to this session.
  dbus-daemon --session --fork --print-address=1 --print-pid=1 --address="unix:path=$STATE/bus" >"$STATE/dbus.out"
  sed -n 2p "$STATE/dbus.out" >"$STATE/dbus.pid"
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$STATE/bus"
  cat >"$STATE/sway.conf" <<EOF
output HEADLESS-1 resolution $size scale $scale bg #3b4252 solid_color
default_border none
focus_follows_mouse no
seat * hide_cursor 0
EOF
  WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
    setsid sway -c "$STATE/sway.conf" >"$STATE/sway.log" 2>&1 &
  echo $! >"$STATE/sway.pid"
  for _ in $(seq 50); do
    sock=$(ls "$XDG_RUNTIME_DIR" | grep -m1 '^wayland-[0-9]*$' || true)
    [ -n "$sock" ] && break
    sleep 0.1
  done
  echo "$sock" >"$STATE/wayland"
  swaysock=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1)
  echo "$swaysock" >"$STATE/swaysock"
  echo "sway on $sock ($size scale $scale)"
  ;;
stop)
  [ -f "$STATE/sway.pid" ] && kill "$(cat "$STATE/sway.pid")" 2>/dev/null || true
  [ -f "$STATE/dbus.pid" ] && kill "$(cat "$STATE/dbus.pid")" 2>/dev/null || true
  pkill -f "sway -c $STATE/sway.conf" 2>/dev/null || true
  rm -f "$STATE"/*.pid "$STATE/wayland" "$STATE/swaysock"
  rm -f "$XDG_RUNTIME_DIR"/wayland-[0-9]* "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null || true
  ;;
env)
  echo "export WAYLAND_DISPLAY=$(cat "$STATE/wayland")"
  echo "export SWAYSOCK=$(cat "$STATE/swaysock")"
  echo "export DBUS_SESSION_BUS_ADDRESS=unix:path=$STATE/bus"
  echo "unset DISPLAY"
  ;;
*)
  echo "usage: $0 start [WxH] [scale] | stop | env" >&2
  exit 2
  ;;
esac
