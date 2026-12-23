#!/usr/bin/env bash
# A headless Wayland session for the conformance checks and benchmarks (Linux only): sway with
# its own runtime directory and D-Bus session bus, the AT-SPI bus, a virtual pointer (vinput,
# tests/tools/vinput, driven through a FIFO) and a held virtual keyboard (wtype).
# From the earlier desktop proofs, unchanged in what it does.
#
#   tests/lib/session.sh start [SCALE] [RENDERER] [assistive]   # prints the environment to eval; RENDERER pixman|vulkan
#   tests/lib/session.sh assistive on|off   # for apps started from now on
#   tests/lib/session.sh stop
#
# Accessibility: the AT-SPI bus is always there, and by default it says no assistive client is
# reading (IsEnabled false), as on a desktop without a screen reader: the renderer then keeps no
# accessibility tree, and timings are judged on that. `assistive` (or `assistive on` later) marks
# it enabled, as a screen reader does: windows started after that keep the tree and send it on
# every frame (T075). The inspect interface's tree is the same either way. The state is in
# $SESS_STATE/assistive (on or off).
#
# SESS_STATE (default: a `sess` folder beside the workspace, or a short folder of the workspace's
# own under /tmp when that path is too long) holds its state and sockets; KIT_VINPUT names the
# vinput binary (default: the workspace's target/release/vinput).
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
# Beside the workspace by default, so two copies of the workspace on one machine never share a
# session (each stop would kill the other's). The session's sockets are in that folder, and a Unix
# socket's path is limited to 107 bytes: the longest, sway's IPC socket
# (xdg/sway-ipc.<uid>.<pid>.sock), leaves about 50 for the folder. A workspace on a long path (a
# git worktree's) left too little, and sway crashed at start. Then the folder is /tmp/kit-sess-<a
# checksum of the workspace's path>, still one per workspace.
sock_room=40
state=${SESS_STATE:-$(dirname "$root")/sess}
if [ -z "${SESS_STATE:-}" ] && [ $(( ${#state} + sock_room )) -gt 107 ]; then
  state=/tmp/kit-sess-$(printf %s "$root" | cksum | cut -d' ' -f1)
fi
if [ $(( ${#state} + sock_room )) -gt 107 ]; then
  echo "session: SESS_STATE ($state) is too long for the session's sockets: a Unix socket's path is limited to 107 bytes, and the folder may take $(( 107 - sock_room )); name a shorter one" >&2
  exit 2
fi
vinput=${KIT_VINPUT:-$root/target/release/vinput}
case "${1:-}" in
start)
  shift
  # SCALE and RENDERER by position; `assistive` anywhere after them.
  args=(); assistive=off
  for a in "$@"; do if [ "$a" = assistive ]; then assistive=on; else args+=("$a"); fi; done
  scale=${args[0]:-1.5}; renderer=${args[1]:-pixman}
  # The output size in pixels (SESS_RES, default 1920x1080), for large windows at scale 2.
  res=${SESS_RES:-1920x1080}; resw=${res%x*}; resh=${res#*x}
  "$0" stop >/dev/null 2>&1 || true
  mkdir -p "$state/xdg"; chmod 700 "$state/xdg"
  export XDG_RUNTIME_DIR=$state/xdg
  dbus-daemon --session --fork --print-address=1 --print-pid=1 --address="unix:path=$state/bus" >"$state/dbus.out"
  sed -n 2p "$state/dbus.out" >"$state/dbus.pid"
  cat >"$state/sway.conf" <<EOF
output HEADLESS-1 resolution ${resw}x${resh} scale $scale bg #3b4252 solid_color
default_border none
focus_follows_mouse no
seat seat0 hide_cursor 0
for_window [app_id=".*"] floating enable
EOF
  DBUS_SESSION_BUS_ADDRESS="unix:path=$state/bus" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    WLR_RENDERER=$renderer setsid sway -c "$state/sway.conf" >"$state/sway.log" 2>&1 </dev/null &
  echo $! >"$state/sway.pid"
  for _ in $(seq 100); do
    sock=$(ls "$XDG_RUNTIME_DIR" | grep -m1 '^wayland-[0-9]*$' || true)
    ipc=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1 || true)
    [ -n "$sock" ] && [ -n "$ipc" ] && break
    sleep 0.1
  done
  [ -n "$sock" ] || { echo "sway did not start" >&2; cat "$state/sway.log" >&2; exit 1; }
  # The AT-SPI bus, with accessibility marked enabled or not (see the top of this file).
  DBUS_SESSION_BUS_ADDRESS="unix:path=$state/bus" setsid /usr/libexec/at-spi-bus-launcher --launch-immediately >"$state/atspi.log" 2>&1 </dev/null &
  echo $! >"$state/atspi.pid"
  sleep 0.5
  DBUS_SESSION_BUS_ADDRESS="unix:path=$state/bus" "$0" assistive "$assistive" >&2 || exit 1
  # A persistent virtual pointer (vinput) and a held virtual keyboard, so the
  # seat keeps both capabilities: the headless backend has no input devices of its own.
  export WAYLAND_DISPLAY=$sock
  # A vinput older than its source lacks the newer commands (a stale one makes swipes do
  # nothing, and the list checks fail for no reason of their own): rebuild the workspace's own,
  # warn about one named with KIT_VINPUT.
  src=$root/tests/tools/vinput
  if [ ! -x "$vinput" ] || [ -n "$(find "$src/src" "$src/Cargo.toml" -newer "$vinput" 2>/dev/null | head -1)" ]; then
    if [ -z "${KIT_VINPUT:-}" ]; then
      echo "session: vinput is missing or older than its source; building it" >&2
      (cd "$root" && CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3} nice -n 10 cargo build -q --release -p vinput) >&2 || { echo "session: vinput did not build" >&2; exit 1; }
    else
      echo "session: warning: $vinput is older than tests/tools/vinput; rebuild it" >&2
    fi
  fi
  mkfifo "$state/vinput"
  lw=$(awk "BEGIN{printf \"%d\", $resw/$scale}"); lh=$(awk "BEGIN{printf \"%d\", $resh/$scale}")
  setsid "$vinput" "$state/vinput" "$lw" "$lh" >"$state/vinput.log" 2>&1 </dev/null &
  echo $! >"$state/vinput.pid"
  # wtype sleeps with usleep(ms * 1000) in 32 bits: a day (86400000) wrapped to 500 s, after
  # which the keyboard went, every window lost focus, and a scroll with the pointer still did
  # nothing (T071). 4000000 ms (66 minutes) fits, and outlasts any job the build lock allows.
  setsid wtype -s 4000000 >"$state/wtype.log" 2>&1 </dev/null &
  echo $! >"$state/wtype.pid"
  sleep 0.3
  # KIT_NEW_INSTANCE=test: the checks start one app many times at once (the demo, each in its own
  # folder of tests), so each start is a process of its own that owns no name on the session bus
  # (docs/app-structure.md, "Launches", for tests). The launches' own check unsets it.
  echo "export SESS_STATE=$state XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR WAYLAND_DISPLAY=$sock SWAYSOCK=$ipc DBUS_SESSION_BUS_ADDRESS=unix:path=$state/bus KIT_NEW_INSTANCE=test; unset DISPLAY"
  ;;
stop)
  # The held keyboard and the virtual pointer must last the whole session: without the keyboard
  # every window is blurred, and checks after that fail for no fault of the app (T071).
  gone=""
  for p in vinput wtype; do
    [ -f "$state/$p.pid" ] && ! kill -0 "$(cat "$state/$p.pid")" 2>/dev/null && gone="$gone $p"
  done
  [ -f "$state/sway.pid" ] && kill "$(cat "$state/sway.pid")" 2>/dev/null || true
  for p in vinput wtype; do [ -f "$state/$p.pid" ] && kill "$(cat "$state/$p.pid")" 2>/dev/null || true; done
  [ -f "$state/atspi.pid" ] && kill "$(cat "$state/atspi.pid")" 2>/dev/null || true
  [ -f "$state/dbus.pid" ] && kill "$(cat "$state/dbus.pid")" 2>/dev/null || true
  # Services the session bus started on demand (the desktop portal, for one) outlive it, as
  # orphans: stop each orphan whose runtime folder is this session's. (The caller's own shell
  # has the same variable but is not an orphan.)
  sleep 0.2
  for env in /proc/[0-9]*/environ; do
    p=${env#/proc/}; p=${p%/environ}
    [ "$(awk '{print $4}' "/proc/$p/stat" 2>/dev/null)" = 1 ] || continue
    if tr '\0' '\n' <"$env" 2>/dev/null | grep -qx "XDG_RUNTIME_DIR=$state/xdg"; then
      kill "$p" 2>/dev/null || true
    fi
  done
  sleep 0.3
  rm -rf "$state"
  if [ -n "$gone" ]; then
    msg="FAIL session.seat: the session's$gone exited before the session ended (the held keyboard is wtype, the pointer vinput); checks run after that are not to be trusted"
    echo "$msg"; echo "$msg" >&2
    exit 1
  fi
  ;;
assistive)
  # Says whether an assistive client reads (the bus's IsEnabled), for windows started from now
  # on; one already running keeps what it found at its start.
  case "${2:-}" in on) v=true ;; off) v=false ;; *) echo "usage: $0 assistive on|off" >&2; exit 2 ;; esac
  ok=""
  for _ in $(seq 20); do
    if DBUS_SESSION_BUS_ADDRESS="unix:path=$state/bus" gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
      --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled "<$v>" >/dev/null 2>&1; then ok=1; break; fi
    sleep 0.1
  done
  # Off is also what a bus that never answers means to a window; on must have been heard.
  if [ -z "$ok" ]; then
    echo "session: the accessibility bus did not answer (asked: $2)" >&2
    [ "$2" = off ] || exit 1
  fi
  echo "$2" >"$state/assistive"
  ;;
blur)
  # The seat's keyboard goes, so every window loses focus while the pointer stays where it is
  # (as when another window takes the keys). `focus` brings it back. Between the two, the seat
  # check knows the keyboard is away on purpose. The seat has a second keyboard once a check has
  # pressed a key through vinput, and it would keep the focus: gone too. (Opened for reading and
  # writing, the FIFO never makes this wait.)
  [ -p "$state/vinput" ] && echo key-stop 1<>"$state/vinput"
  [ -f "$state/wtype.pid" ] && kill "$(cat "$state/wtype.pid")" 2>/dev/null || true
  touch "$state/blurred"
  sleep 0.3
  ;;
focus)
  setsid wtype -s 4000000 >>"$state/wtype.log" 2>&1 </dev/null &
  echo $! >"$state/wtype.pid"
  rm -f "$state/blurred"
  sleep 0.3
  ;;
*) echo "usage: $0 start [SCALE] [RENDERER] [assistive] | assistive on|off | stop | blur | focus" >&2; exit 2 ;;
esac
