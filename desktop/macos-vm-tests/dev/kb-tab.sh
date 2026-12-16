#!/bin/bash
# In the macOS test VM: Tab order with real Tab key events, the focused element read from outside
# after each press, and one image of our window after three presses (focus ring). Run with Full
# Keyboard Access off (the default here), then on (AppleKeyboardUIMode=2, apps relaunched), then
# the setting is removed again. Output: ~/rouge-test/results/keyboard/tab-<fka>.txt and images.
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; out="$T/results/keyboard"; mkdir -p "$out"
log="$T/results/settings/changes.log"
pass() {
  local fka=$1
  for spec in "rune tasks" "rune controls" "rune-hosted text" "react tasks" "nsh tasks" "nsh controls" "axref x"; do
    set -- $spec
    r=$("$T/dev/vm-app.sh" start "$1" "$2"); read -r P W _ <<<"$r"; sleep 1
    echo "## $1 $2 (Full Keyboard Access $fka)"
    for i in $(seq 1 10); do
      "$V" keys tab; sleep 0.35
      echo "tab $i: $("$V" focused "$P" | cut -c1-110)"
      [ "$i" = 3 ] && screencapture -x -o -l"$W" "$out/tab3-$fka-$1-$2.png"
    done
  done
  "$T/dev/vm-app.sh" stop
}
pass off > "$out/tab-off.txt" 2>&1
defaults write -g AppleKeyboardUIMode -int 2
echo "$(date +%T) Full Keyboard Access on (defaults write -g AppleKeyboardUIMode -int 2)" >> "$log"
pass on > "$out/tab-on.txt" 2>&1
defaults delete -g AppleKeyboardUIMode
echo "$(date +%T) Full Keyboard Access restored (defaults delete -g AppleKeyboardUIMode; it was unset)" >> "$log"
defaults read -g AppleKeyboardUIMode 2>&1 | tail -1
cd "$out" && for f in *.png; do sips -Z 900 -s format jpeg "$f" --out "${f%.png}.jpg" >/dev/null && rm "$f"; done
