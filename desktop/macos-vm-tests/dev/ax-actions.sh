#!/bin/bash
# In the macOS test VM: operate each app from outside through the system accessibility API
# (press, set value, increment, set selection, scroll to visible), reading back the app's own
# state where it shows one. VoiceOver off. Output: ~/rouge-test/results/ax-outside/actions-<app>.txt
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
V="$T/bin/vmt"; out="$T/results/ax-outside"; mkdir -p "$out"
start() { r=$("$T/dev/vm-app.sh" start "$@"); P=${r%% *}; echo "## $* (pid $P)"; sleep 0.8; }
v() { echo "\$ vmt $*"; "$V" "$@" 2>&1 | sed 's/^/  /'; sleep 0.4; }

{
start rune controls
v get $P controls-status AXTitle
v act $P rune-button AXPress
v act $P rune-switch AXPress
v act $P rune-slider AXIncrement
v get $P controls-status AXTitle
v set $P rune-slider AXValue n:70
v get $P controls-status AXTitle
start rune text
v set $P rune-single AXValue "s:Set from outside"
v get $P pair-status AXValue
v get $P rune-single AXValue
v set $P rune-single AXSelectedTextRange r:2,3
v get $P rune-single AXSelectedText
v get $P rune-single AXSelectedTextRange
v param $P rune-single AXStringForRange r:0,8
v param $P rune-single AXBoundsForRange r:0,3
v param $P rune-single AXRangeForPosition p:600,420
v set $P rune-single AXFocused b:1
v focused $P
start rune big
v find $P "Row 7"
echo "  mounted rows: $("$V" find $P "Row " | wc -l)"
last=$("$V" find $P "Row " | tail -1 | sed 's/.*value="\([^"]*\)".*/\1/')
echo "  last mounted: $last"
v act $P "#$last" AXScrollToVisible
sleep 0.5
echo "  mounted rows after: $("$V" find $P "Row " | wc -l); last now: $("$V" find $P "Row " | tail -1 | sed 's/.*value="\([^"]*\)".*/\1/')"
} > "$out/actions-rune.txt" 2>&1

{
start rune-hosted controls
v get $P controls-status AXTitle
v act $P ntv-button AXPress
v act $P ntv-switch AXPress
v act $P ntv-slider AXIncrement
v get $P controls-status AXTitle
v set $P ntv-slider AXValue n:70
v get $P controls-status AXTitle
v act $P ntv-popup AXShowMenu
sleep 0.5; "$T/bin/vmt" keys escape
start rune-hosted text
v set $P ntv-single AXValue "s:Set on the AppKit field"
v get $P rune-single AXValue
v set $P ntv-single AXSelectedTextRange r:2,3
v get $P ntv-single AXSelectedText
v set $P ntv-single AXFocused b:1
v focused $P
v get $P pair-status AXValue
} > "$out/actions-rune-hosted.txt" 2>&1

{
start react basics
v act $P inc AXPress
v get $P count AXTitle
v set $P name AXValue "s:Ada"
v get $P greeting AXValue
v set $P name AXSelectedTextRange r:1,2
v get $P name AXSelectedText
v act $P "#mango" AXScrollToVisible
start react big
echo "  mounted rows: $("$V" find $P "Row " | wc -l)"
} > "$out/actions-react.txt" 2>&1

{
start nsh controls
v get $P status AXValue
v act $P press-me AXPress
v act $P switch AXPress
v act $P "#Volume" AXIncrement
v get $P status AXValue
v set $P "#Volume" AXValue n:70
v get $P status AXValue
v act $P "#Size" AXPress
sleep 0.6; "$T/bin/vmt" find $P "Large" | head -3; "$T/bin/vmt" keys escape
v set $P "#Password" AXValue s:secret
start nsh basics
v set $P "#Name" AXValue "s:Ada"
v get $P upper AXValue
v set $P "#Name" AXSelectedTextRange r:1,2
v get $P "#Name" AXSelectedText
v set $P "#Name" AXFocused b:1
v focused $P
echo "  mounted rows: $("$V" find $P "Row " | wc -l)"
v get $P big-list "*"
} > "$out/actions-nsh.txt" 2>&1

{
start axref x
v act $P ref-switch AXPress
v get $P ref-switch AXValue
v set $P ref-slider AXValue n:70
v act $P ref-slider AXIncrement
v get $P ref-slider AXValue
v set $P ref-single AXValue "s:Set from outside"
v set $P ref-single AXSelectedTextRange r:2,3
v get $P ref-single AXSelectedText
v param $P ref-single AXStringForRange r:0,8
v set $P ref-single AXFocused b:1
v focused $P
} > "$out/actions-axref.txt" 2>&1
"$T/dev/vm-app.sh" stop
wc -l "$out"/actions-*.txt
