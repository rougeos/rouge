#!/bin/bash
# In the macOS test VM: real scroll events with trackpad phases posted through the system at the
# same 1,000-row list in four apps, the list's offset sampled through accessibility (vmt
# scrolltrace). Gestures: drag-top (slow pull past the top, hold, release), flick-top (a flick
# into the top at about 12.8 pt/ms with trackpad-like momentum), flick-mid (a flick that coasts),
# a wheel-mouse notch, Page Down and Down Arrow.
# Output: ~/rouge-test/results/scroll/<app>-<gesture>-<run>.json
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; out="$T/results/scroll"; mkdir -p "$out"
runs=${RUNS:-3}
for app in ${APPS:-axref-scroll rune-scroll rune-bounce nsh}; do
  for run in $(seq 1 "$runs"); do
    case "$app" in
      rune-scroll) r=$("$T/dev/vm-app.sh" start rune scroll) ;;
      rune-bounce) r=$("$T/dev/vm-app.sh" start rune-bounce scroll) ;;
      nsh) r=$("$T/dev/vm-app.sh" start nsh scroll) ;;
      *) r=$("$T/dev/vm-app.sh" start "$app" x) ;;
    esac
    read -r P wid wx wy ww wh _ <<<"$r"
    sleep 1.5
    fx=$("$V" find "$P" "Row 1" | head -1 | sed 's/.*frame=(\([0-9-]*\),.*/\1/')
    x=$((fx + 40)); y=$((wy + wh / 2))
    tr() { "$V" scrolltrace "$P" "$1" "$x" "$y" "$2" "$out/$app-$1-$run.json"; }
    o=$(tr drag-top 2.5); echo "$app $run drag-top: $o"
    top=$(echo "$o" | sed -n 's/.*top=\([0-9.-]*\).*/\1/p' | head -1)
    export TOP=$top
    "$V" scroll to-2000 "$x" "$y"; sleep 1.5
    echo "$app $run flick-top: $(tr flick-top 3.5 | tail -1)"
    "$V" scroll to-2000 "$x" "$y"; sleep 1.5
    echo "$app $run flick-mid: $(tr flick-mid 3.5 | tail -1)"
    sleep 0.5
    echo "$app $run wheel-down: $(tr wheel-down 1.2 | tail -1)"
    "$V" click "$x" "$y"; sleep 0.5
    echo "$app $run key-pagedown: $(tr key-pagedown 1.2 | tail -1)"
    echo "$app $run key-down: $(tr key-down 1.0 | tail -1)"
    unset TOP
  done
done
"$T/dev/vm-app.sh" stop
