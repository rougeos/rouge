#!/bin/bash
# In the macOS test VM: with the app active, an outside AXObserver logs the notifications the app
# posts while real key events move focus (Tab) and type, and a control is pressed through
# accessibility. VoiceOver off. Output: ~/rouge-test/results/ax-outside/notify-<app>-<screen>.txt
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
V="$T/bin/vmt"; out="$T/results/ax-outside"; mkdir -p "$out"
one() {
  local app=$1 screen=$2 press=$3
  r=$("$T/dev/vm-app.sh" start "$app" "$screen"); P=${r%% *}; sleep 0.8
  f="$out/notify-$app-$screen.txt"
  "$V" observe "$P" 9 > "$f" 2>&1 &
  o=$!
  sleep 1.5
  "$V" keys tab sleep:500 tab sleep:500 tab sleep:500 text:ab sleep:500
  [ -n "$press" ] && "$V" act "$P" "$press" AXPress >/dev/null
  wait "$o"
  echo "$app $screen: $(grep -c . "$f") lines; focus changes: $(grep -c AXFocusedUIElementChanged "$f"); value changes: $(grep -c AXValueChanged "$f")"
}
one rune tasks check-1
one rune text ""
one rune-hosted text ""
one react basics inc
one nsh tasks task-1-done
one nsh controls switch
one axref x ref-switch
"$T/dev/vm-app.sh" stop
