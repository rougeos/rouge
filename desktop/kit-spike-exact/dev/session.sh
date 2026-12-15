#!/usr/bin/env bash
# Adapted from the GTK 4 (kit-spike-gtk) and Dioxus Native spikes. dev/session.sh.
# Start (or stop) a headless Wayland session for testing: a private D-Bus session
# bus, the AT-SPI bus, and sway on its headless backend with one 1920x1080 output.
#
#   dev/session.sh start [scale]   # scale defaults to 1; 1.5 tests fractional scaling
#   dev/session.sh stop
#   source /tmp/exact-session/env     # in any shell that should talk to the session
#
# sway composites with pixman (CPU), so nothing in the session needs a GPU.
set -euo pipefail

RT=/tmp/exact-session
cmd=${1:-start}
scale=${2:-1}

stop() {
  if [ -f "$RT/pids" ]; then
    while read -r pid; do kill "$pid" 2>/dev/null || true; done < "$RT/pids"
  fi
  pkill -f "sway -c $RT/sway.conf" 2>/dev/null || true
  pkill -f "dbus-daemon --config-file=$RT/" 2>/dev/null || true
  pkill -f "address=unix:path=$RT/bus" 2>/dev/null || true
  pkill -x fcitx5 2>/dev/null || true
  pkill -f xdg-document-portal 2>/dev/null || true
  # Portals started on the private bus may leave a FUSE mount here.
  fusermount3 -u "$RT/doc" 2>/dev/null || fusermount -u "$RT/doc" 2>/dev/null || true
  rm -rf "$RT" 2>/dev/null || true
}

if [ "$cmd" = stop ]; then stop; exit 0; fi

stop
mkdir -p "$RT"; chmod 700 "$RT"
export XDG_RUNTIME_DIR=$RT

dbus-daemon --session --address="unix:path=$RT/bus" --fork --print-pid > "$RT/dbus.pid"
cat "$RT/dbus.pid" >> "$RT/pids"
export DBUS_SESSION_BUS_ADDRESS="unix:path=$RT/bus"

cat > "$RT/sway.conf" <<EOF
output HEADLESS-1 resolution 1920x1080 position 0 0 scale $scale
output HEADLESS-1 bg #20242c solid_color
default_border none
default_floating_border none
focus_follows_mouse no
seat seat0 hide_cursor 0
EOF

WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
  setsid sway -c "$RT/sway.conf" > "$RT/sway.log" 2>&1 < /dev/null &
echo $! >> "$RT/pids"

for _ in $(seq 100); do
  [ -S "$RT/wayland-1" ] && break
  sleep 0.1
done
[ -S "$RT/wayland-1" ] || { echo "sway did not start"; cat "$RT/sway.log"; exit 1; }
SWAYSOCK=$(ls "$RT"/sway-ipc.*.sock | head -1)

cat > "$RT/env" <<EOF
export XDG_RUNTIME_DIR=$RT
export WAYLAND_DISPLAY=wayland-1
export SWAYSOCK=$SWAYSOCK
export DBUS_SESSION_BUS_ADDRESS=unix:path=$RT/bus
export XDG_SESSION_TYPE=wayland
export LANG=C.UTF-8
# No portal backend runs in this test session; without this GTK waits 25 s for the settings portal.
export GDK_DEBUG=no-portals
EOF

# AT-SPI: start the accessibility bus and mark accessibility as enabled.
. "$RT/env"
/usr/libexec/at-spi-bus-launcher --launch-immediately > "$RT/atspi.log" 2>&1 &
echo $! >> "$RT/pids"
sleep 0.5
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>' > /dev/null || true

# A persistent virtual pointer (crates/vinput), so tests can click: the headless
# backend has no input devices. Positions are in logical pixels.
VINPUT=${CARGO_TARGET_DIR:-$HOME/exact-spike/target}/debug/vinput
if [ -x "$VINPUT" ]; then
  mkfifo "$RT/vinput"
  lw=$(awk "BEGIN{printf \"%d\", 1920/$scale}"); lh=$(awk "BEGIN{printf \"%d\", 1080/$scale}")
  setsid "$VINPUT" "$RT/vinput" "$lw" "$lh" > "$RT/vinput.log" 2>&1 < /dev/null &
  echo $! >> "$RT/pids"
else
  echo "note: build crates/vinput (cargo build -p vinput) for pointer input"
fi
# Same for the keyboard: hold one virtual keyboard open for the whole session so
# the seat keeps its keyboard capability; later wtype calls then arrive whole.
for _ in 1 2 3; do
  setsid wtype -s 86400000 > "$RT/wtype-hold.log" 2>&1 < /dev/null &
  echo $! >> "$RT/pids"
  sleep 0.5
  # Capabilities: 1 = pointer, 2 = keyboard.
  caps=$(swaymsg -t get_seats | jq '.[0].capabilities')
  (( caps & 2 )) && break
done

echo "session up: $(swaymsg -t get_outputs | jq -r '.[0] | "\(.name) \(.current_mode.width)x\(.current_mode.height) scale \(.scale)"')"
