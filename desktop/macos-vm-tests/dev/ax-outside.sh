#!/bin/bash
# In the macOS test VM: dump every screen of every app through the system accessibility API from
# this (separate) process, with the app's window visible and active. VoiceOver off.
# Output: ~/rouge-test/results/ax-outside/<app>/<screen>.txt (outline) and .json.
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
X="$RUNE_BUILD/bin/axdump-external"
[ -x "$X" ] || swiftc -module-cache-path "$T/build/swift-cache" -O -o "$X" "$RUNE_SPIKE/dev/swift/axdump-external.swift"
out="$T/results/ax-outside"
run() {
  local app=$1; shift
  mkdir -p "$out/$app"
  for s in "$@"; do
    r=$("$T/dev/vm-app.sh" start "$app" "$s") || { echo "$app $s: no window"; continue; }
    pid=${r%% *}
    sleep 1
    "$X" "$pid" 40 > "$out/$app/$s.txt" 3> "$out/$app/$s.json"
    "$T/bin/vmt" focused "$pid" >> "$out/$app/$s.txt"
    echo "$app $s: $(wc -l < "$out/$app/$s.txt") lines"
  done
  "$T/dev/vm-app.sh" stop
}
if [ $# -gt 0 ]; then app=$1; shift; run "$app" "$@"; exit; fi
run rune basics tasks big text controls visual scroll
run rune-hosted tasks text controls
run react basics tasks big text motion bench
run nsh basics tasks text controls visuals motion scroll
run axref x
