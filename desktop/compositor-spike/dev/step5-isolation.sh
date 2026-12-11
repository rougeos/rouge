#!/usr/bin/env bash
# Step 5a: three agent desktops at once, each with its own Wayland socket and
# its own D-Bus session bus, each running a GTK4 app. Then the
# counter-experiment: two desktops sharing one bus.
#
# GNOME Text Editor is used for the cross-launch test because it is a
# single-instance GApplication: a second launch asks the running instance
# over D-Bus to open a window. (GNOME Calculator runs one process per launch,
# so it cannot show the problem; it is used as the per-desktop app.)
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/step5-isolation"; rm -rf "$OUT"; mkdir -p "$OUT"
summary() { ctl "$1" list | python3 -c "import json,sys; print('  $1:', [(w['app_id'], w['pid']) for w in json.load(sys.stdin)['windows']])"; }
TE=org.gnome.TextEditor

{
echo "== separate buses: agent-a, agent-b, agent-c (renderer $R) =="
for n in a b c; do start_comp "agent-$n" "$OUT/agent-$n.log" --renderer "$R"; done
for n in a b c; do
  ctl "agent-$n" spawn 'echo "bus: $DBUS_SESSION_BUS_ADDRESS"; exec gnome-calculator' >/dev/null
  wait_window "agent-$n" org.gnome.Calculator 30
done
ctl agent-a spawn gnome-text-editor >/dev/null
wait_window agent-a "$TE" 30
sleep 1
echo "after starting a calculator in each, and a text editor in agent-a:"
for n in a b c; do summary "agent-$n"; done
echo "launching gnome-text-editor in agent-b (its own bus):"
ctl agent-b spawn gnome-text-editor >/dev/null
wait_window agent-b "$TE" 30 || true
sleep 2
for n in a b c; do summary "agent-$n"; done
for n in a b c; do ctl "agent-$n" screenshot "$OUT/separate-agent-$n.png" >/dev/null; done
for n in a b c; do grep -h '^bus:' "$OUT/agent-$n.log" | sed "s/^/  agent-$n /" || true; done
for n in a b c; do stop_comp "agent-$n"; done
sleep 1

echo
echo "== counter-experiment: shared-x and shared-y on ONE session bus =="
BUS_INFO=$(dbus-daemon --session --fork --print-address=1 --print-pid=1)
export DBUS_SESSION_BUS_ADDRESS=$(echo "$BUS_INFO" | sed -n 1p)
BUS_PID=$(echo "$BUS_INFO" | sed -n 2p)
for n in x y; do
  rm -f "$XDG_RUNTIME_DIR/shared-$n.ctl"
  "$BIN/compositor-spike" --socket "shared-$n" --renderer "$R" >"$OUT/shared-$n.log" 2>&1 &
  for _ in $(seq 1 50); do ctl "shared-$n" info >/dev/null 2>&1 && break; sleep 0.1; done
done
ctl shared-x spawn gnome-text-editor >/dev/null
wait_window shared-x "$TE" 30
echo "launching gnome-text-editor in shared-y (same bus as shared-x):"
ctl shared-y spawn gnome-text-editor >/dev/null
sleep 4
summary shared-x; summary shared-y
ctl shared-x screenshot "$OUT/shared-x.png" >/dev/null
ctl shared-y screenshot "$OUT/shared-y.png" >/dev/null
for n in x y; do stop_comp "shared-$n"; done
kill "$BUS_PID" 2>/dev/null || true
} 2>&1 | grep -v -e Gtk-WARNING -e Adwaita-WARNING | tee "$OUT/isolation.txt"
