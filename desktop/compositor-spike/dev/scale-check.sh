#!/usr/bin/env bash
# Fractional scale: a 1.5x output with a GTK4 app and a terminal.
# GTK4 and foot use wp-fractional-scale-v1 + wp-viewporter when offered.
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/scale-1.5-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-scale-$R"
start_comp "$N" "$OUT/compositor.log" --renderer "$R" --size 1920x1080 --scale 1.5
ctl "$N" spawn "WAYLAND_DEBUG=1 exec gnome-calculator 2> $OUT/calculator-wayland-debug.txt" >/dev/null
wait_window "$N" org.gnome.Calculator 30
ctl "$N" spawn "exec foot --app-id=foot sh -c 'echo fractional scale 1.5; sleep 600'" >/dev/null
wait_window "$N" foot
sleep 2
ctl "$N" list > "$OUT/list.json"
ctl "$N" screenshot "$OUT/output.png" >/dev/null
stop_comp "$N"
{
echo "protocol use by GTK4 (from WAYLAND_DEBUG):"
grep -o 'wp_fractional_scale_v1#[0-9]*.preferred_scale([0-9]*)' "$OUT/calculator-wayland-debug.txt" | head -2
grep -o 'wp_viewport#[0-9]*.set_destination([0-9, ]*)' "$OUT/calculator-wayland-debug.txt" | head -2
} | tee "$OUT/protocols.txt"
