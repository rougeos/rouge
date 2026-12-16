#!/bin/bash
# In the macOS test VM: the hosted AppKit field in Rune, visibly. For each probe on the Controls
# tab (spring width, fade, scale and rotate, popover, blur over), press it through accessibility
# and record the AppKit field's frame against its Rune placeholder's frame at three moments, with
# an image of our window; then scrolling, a window resize, and real Tab presses on the Text tab.
# Output: ~/rouge-test/results/hosted/  (log.txt and images of our window only)
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; out="$T/results/hosted"; rm -rf "$out"; mkdir -p "$out"
frame() { "$V" find "$P" "$1" | grep -m1 "id=\"$1\"" | sed -n 's/.*frame=(\([^)]*\)).*/\1/p'; }
shot() { screencapture -x -o -l"$W" "$out/$1.png"; }
pair() { printf '%-28s appkit=(%s) rune-placeholder=(%s)\n' "$1" "$(frame "$2")" "$(frame "$3")"; }
{
r=$("$T/dev/vm-app.sh" start rune-hosted controls); read -r P W _ <<<"$r"; sleep 1
pair "controls: initial" ntv-probe native-probe-host; shot controls-initial
for probe in probe-wide probe-fade probe-transform probe-popover probe-glass; do
  "$V" act "$P" "$probe" AXPress >/dev/null; t0=$(date +%s)
  sleep 0.05; pair "$probe +0.05s" ntv-probe native-probe-host
  sleep 0.15; pair "$probe +0.2s" ntv-probe native-probe-host; shot "$probe-0.2s"
  sleep 0.5; pair "$probe +0.7s" ntv-probe native-probe-host; shot "$probe-0.7s"
  "$V" act "$P" "$probe" AXPress >/dev/null; sleep 0.8
  pair "$probe undone" ntv-probe native-probe-host
done
# scrolling the scroll view that holds hosted fields: three wheel notches, then a flick
c=$(frame scroll-probe | awk -F, '{printf "%d %d", $1 + $3 / 2, $2 + $4 / 2}')
pair "scroll: before" ntv-many-0 many-0-host; shot scroll-before
for _ in 1 2 3; do "$V" scroll wheel-down $c; sleep 0.25; done
pair "scroll: 3 notches" ntv-many-0 many-0-host; shot scroll-3-notches
"$V" scroll flick-mid $c & sleep 0.3; pair "scroll: during flick" ntv-many-0 many-0-host; shot scroll-during-flick; wait; sleep 1.5
pair "scroll: after flick" ntv-many-0 many-0-host; pair "scroll: after flick (1)" ntv-many-1 many-1-host; shot scroll-after-flick
# resize the window through accessibility
"$V" set "$P" "#Rune demo" AXSize z:760,600 >/dev/null; sleep 0.8
pair "resized 760x600" ntv-probe native-probe-host; shot resized-small
"$V" set "$P" "#Rune demo" AXSize z:1300,900 >/dev/null; sleep 0.8
pair "resized 1300x900" ntv-probe native-probe-host; shot resized-large
# focus moving between drawn and hosted fields with real Tab presses (Text tab)
r=$("$T/dev/vm-app.sh" start rune-hosted text); read -r P W _ <<<"$r"; sleep 1
c=$(frame rune-single | awk -F, '{printf "%d %d", $1 + $3 / 2, $2 + $4 / 2}'); "$V" click $c; sleep 0.4
echo "tab 0: $("$V" focused "$P" | cut -c1-80)"; shot tab-0
for i in 1 2 3 4 5 6; do "$V" keys tab; sleep 0.4; echo "tab $i: $("$V" focused "$P" | cut -c1-80)"; shot "tab-$i"; done
for i in 1 2; do "$V" keys shift+tab; sleep 0.4; echo "shift-tab $i: $("$V" focused "$P" | cut -c1-80)"; done
} > "$out/log.txt" 2>&1
"$T/dev/vm-app.sh" stop
cd "$out" && for f in *.png; do sips -Z 900 -s format jpeg "$f" --out "${f%.png}.jpg" >/dev/null && rm "$f"; done
ls "$out" | wc -l
