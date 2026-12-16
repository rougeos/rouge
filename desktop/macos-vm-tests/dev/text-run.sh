#!/bin/bash
# In the macOS test VM: text editing through real key events in each kind of field, read back
# from outside through accessibility (value and selection after each step). VoiceOver off.
# The clipboard is saved first and restored at the end (copy and paste are part of the test).
# Output: ~/rouge-test/results/text/editing.txt
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
V="$T/bin/vmt"; out="$T/results/text"; mkdir -p "$out"
clip="$T/tmp/clipboard.saved"; pbpaste > "$clip"
center() { # center of an element's frame: "x y"
  "$V" find "$1" "${2#\#}" | grep -m1 -E "id=\"$2\"|desc=\"${2#\#}\"|title=\"${2#\#}\"" | sed -n 's/.*frame=(\([0-9-]*\),\([0-9-]*\),\([0-9]*\),\([0-9]*\)).*/\1 \2 \3 \4/p' \
    | awk '{printf "%d %d", $1 + $3 / 2, $2 + ($4 > 40 ? 14 : $4 / 2)}'
}
state() { printf '%s\t%s\n' "$("$V" get "$P" "$F" AXValue | tr '\n' '/')" "$("$V" get "$P" "$F" AXSelectedTextRange)"; }
step() { local name=$1; shift; "$V" keys "$@"; sleep 0.35; printf '%s\t%s\t%s\t%s\n' "$label" "$name" "$*" "$(state)"; }
field() { # field APP SCREEN ID KIND LABEL
  local app=$1 screen=$2; F=$3; local kind=$4; label=$5
  if [ -n "${ONLY:-}" ] && ! echo "$label" | grep -qE "$ONLY"; then return; fi
  r=$("$T/dev/vm-app.sh" start "$app" "$screen"); P=${r%% *}; sleep 0.8
  c=$(center "$P" "$F"); [ -n "$c" ] || { echo "$label: field $F not found"; return; }
  "$V" click $c; sleep 0.4
  printf '%s\tfocused\t(click %s)\t%s\n' "$label" "$c" "$("$V" focused "$P" | cut -c1-90)"
  if [ "$kind" = secure ]; then
    step type cmd+a text:pass1
    printf '%s\tsecure input\t\t%s\n' "$label" "$("$V" secure)"
    return
  fi
  step type cmd+a "text:hello brave world"
  step shift-left-x3 shift+left shift+left shift+left
  step opt-left opt+left
  step cmd-left cmd+left
  step opt-shift-right opt+shift+right
  step copy-end-paste cmd+c cmd+right cmd+v
  step undo cmd+z
  step redo cmd+shift+z
  step cut-word opt+shift+left cmd+x
  step undo-cut cmd+z
  if [ "$kind" = multi ]; then
    step type-lines cmd+a "text:line one" return "text:line two"
    step cmd-up cmd+up
    step shift-cmd-down shift+cmd+down
    step down-from-start cmd+up down
  fi
}
{
field rune text rune-single single "Rune field (single)"
field rune text rune-multi multi "Rune field (multi)"
field rune text rune-secure secure "Rune field (password)"
field rune-hosted text ntv-single single "Hosted NSTextField in Rune"
field rune-hosted text ntv-multi multi "Hosted NSTextView in Rune"
field rune-hosted text ntv-secure secure "Hosted NSSecureTextField in Rune"
field react basics name single "React field"
field nsh basics "#Name" single "NSH field (single)"
field nsh controls "#Notes" multi "NSH field (multi)"
field nsh controls "#Password" secure "NSH field (password)"
field axref x ref-single single "AppKit reference (single)"
field axref x ref-multi multi "AppKit reference (multi)"
field axref x ref-secure secure "AppKit reference (password)"
} > "$out/editing${ONLY:+-${TAG:-2}}.txt" 2>&1
"$T/dev/vm-app.sh" stop
pbcopy < "$clip"; rm -f "$clip"
echo "clipboard restored"
