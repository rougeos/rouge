#!/usr/bin/env bash
# Partial repaint: which region does GTK tell the compositor it redrew (wl_surface.damage_buffer)
# when one label changes, and while a text caret blinks? Uses the Wayland protocol log, so it shows
# what reaches the compositor, on the CPU renderer and on the GPU renderer (here lavapipe).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/gtk-session/env
out=$here/../results/step-damage.txt
: > "$out"
for r in cairo vulkan; do
  "$here/run.sh" stop; sleep 0.3
  rm -f /tmp/gtk-session/demo.sqlite*
  "$here/run.sh" gtk-rs-demo GSK_RENDERER=$r WAYLAND_DEBUG=client >/dev/null
  sleep 3
  log=/tmp/gtk-session/gtk-rs-demo.log
  n0=$(wc -l < "$log")
  "$here/atctl.py" click gtk-rs-demo counter-inc >/dev/null
  sleep 0.6
  n1=$(wc -l < "$log")
  "$here/input.sh" click 1480 150   # real click into the name field (AT-SPI grab_focus fails in GTK 4.22)
  sleep 0.6
  n2=$(wc -l < "$log")
  sleep 3   # caret blinking
  n3=$(wc -l < "$log")
  {
    echo "== renderer $r, window $(swaymsg -t get_tree | jq -r '.. | objects | select(.pid?) | "\(.rect.width)x\(.rect.height)"')"
    echo "-- one label changes (counter click): damage_buffer requests"
    sed -n "$((n0+1)),${n1}p" "$log" | grep -o 'wl_surface#[0-9]*\.damage_buffer([^)]*)' | sort | uniq -c
    echo "-- caret blinking for 3 s in a focused field: damage_buffer requests"
    sed -n "$((n2+1)),${n3}p" "$log" | grep -o 'wl_surface#[0-9]*\.damage_buffer([^)]*)' | sort | uniq -c
    echo "-- commits during the 3 s: $(sed -n "$((n2+1)),${n3}p" "$log" | grep -c 'wl_surface#[0-9]*\.commit()')"
  } >> "$out"
done
"$here/run.sh" stop
cat "$out"
