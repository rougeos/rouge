#!/usr/bin/env bash
# One headless sway session for every benchmark run: output 1920x1080 at scale 1, pixman (CPU)
# compositing, no borders, and every new window made floating at a fixed size.
#
#   desktop/bench/session.sh start WIDTH HEIGHT   # prints the environment to eval
#   desktop/bench/session.sh stop
#
# The session has its own runtime directory and its own D-Bus session bus, so it does not touch
# any other session in the machine.
set -euo pipefail
state=${BENCH_STATE:-$HOME/day-spike/session}
case "${1:-}" in
start)
  w=${2:?width}; h=${3:?height}
  "$0" stop >/dev/null 2>&1 || true
  mkdir -p "$state/xdg"; chmod 700 "$state/xdg"
  export XDG_RUNTIME_DIR=$state/xdg
  dbus-daemon --session --fork --print-address=1 --print-pid=1 --address="unix:path=$state/bus" >"$state/dbus.out"
  sed -n 2p "$state/dbus.out" >"$state/dbus.pid"
  cat >"$state/sway.conf" <<EOF
output HEADLESS-1 resolution ${RES:-1920x1080} scale ${SCALE:-1} bg #3b4252 solid_color
default_border none
default_floating_border none
focus_follows_mouse no
floating_maximum_size 1920 x 1080
for_window [all] floating enable, resize set width $w px height $h px, move position 0 0
EOF
  DBUS_SESSION_BUS_ADDRESS="unix:path=$state/bus" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    WLR_RENDERER=pixman setsid sway -c "$state/sway.conf" >"$state/sway.log" 2>&1 </dev/null &
  echo $! >"$state/sway.pid"
  for _ in $(seq 100); do
    sock=$(ls "$XDG_RUNTIME_DIR" | grep -m1 '^wayland-[0-9]*$' || true)
    ipc=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1 || true)
    [ -n "$sock" ] && [ -n "$ipc" ] && break
    sleep 0.1
  done
  [ -n "$sock" ] || { echo "sway did not start" >&2; cat "$state/sway.log" >&2; exit 1; }
  echo "export XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
  echo "export WAYLAND_DISPLAY=$sock"
  echo "export SWAYSOCK=$ipc"
  echo "export DBUS_SESSION_BUS_ADDRESS=unix:path=$state/bus"
  echo "unset DISPLAY"
  ;;
stop)
  [ -f "$state/sway.pid" ] && kill "$(cat "$state/sway.pid")" 2>/dev/null || true
  [ -f "$state/dbus.pid" ] && kill "$(cat "$state/dbus.pid")" 2>/dev/null || true
  sleep 0.3
  rm -rf "$state"
  ;;
*)
  echo "usage: $0 start WIDTH HEIGHT | stop" >&2; exit 2 ;;
esac
