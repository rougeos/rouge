#!/bin/bash
# In the macOS test VM: input methods (Chinese Pinyin, Japanese Romaji), press-and-hold accents,
# the emoji picker and the right-click menu in each kind of field, with real key events.
# The two input sources are enabled for the test and removed after (TIS API); the enabled list is
# compared with the one read before. Output: ~/rouge-test/results/ime/
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; out="$T/results/ime"; rm -rf "$out"; mkdir -p "$out"
log="$T/results/settings/changes.log"
PINYIN=com.apple.inputmethod.SCIM.ITABC
JAPANESE=com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese
US=com.apple.keylayout.US
center() {
  "$V" find "$P" "${1#\#}" | grep -m1 -E "id=\"$1\"|desc=\"${1#\#}\"" | sed -n 's/.*frame=(\([0-9-]*\),\([0-9-]*\),\([0-9]*\),\([0-9]*\)).*/\1 \2 \3 \4/p' \
    | awk '{printf "%d %d", $1 + $3 / 2, $2 + ($4 > 40 ? 14 : $4 / 2)}'
}
val() { "$V" get "$P" "$F" AXValue; }
popups() { "$V" popups "$P" | grep -v "owner=$(ps -o comm= -p "$P" | xargs basename) layer=0 " ; }
shotpop() { # images of our window and of each popup window listed (input method, picker, menu)
  screencapture -x -o -l"$W" "$out/$1-window.png"
  popups | while read -r line; do id=$(echo "$line" | sed 's/id=\([0-9]*\).*/\1/'); screencapture -x -o -l"$id" "$out/$1-popup-$id.png"; done
}
defaults read com.apple.HIToolbox AppleEnabledInputSources > "$out/sources-before.txt" 2>&1
"$V" ime list > "$out/tis-before.txt"
"$V" ime enable com.apple.inputmethod.SCIM; "$V" ime enable "$PINYIN"
"$V" ime enable com.apple.inputmethod.Kotoeri; "$V" ime enable "$JAPANESE"
echo "$(date +%T) input sources enabled: Pinyin - Simplified, Japanese Romaji (TISEnableInputSource)" >> "$log"
field() {
  local app=$1 screen=$2; F=$3; local label=$4; tag=$5
  r=$("$T/dev/vm-app.sh" start "$app" "$screen"); read -r P W _ <<<"$r"; sleep 1
  c=$(center "$F"); [ -n "$c" ] || { echo "$label: $F not found"; return; }
  "$V" click $c; sleep 0.4; "$V" keys cmd+a delete; sleep 0.3
  echo "## $label"
  # Pinyin
  "$V" ime select "$PINYIN" >/dev/null; sleep 0.5
  "$V" keys text:nihao; sleep 1.0
  echo "pinyin composing: value=$(val) caret: $("$V" caret "$P" | cut -c1-80)"
  echo "pinyin popups: $(popups | tr '\n' ';')"
  shotpop "$tag-pinyin"
  "$V" keys space; sleep 0.5; echo "pinyin committed: value=$(val)"
  "$V" ime select "$US" >/dev/null; sleep 0.3; "$V" keys cmd+a delete; sleep 0.3
  # Japanese
  "$V" ime select "$JAPANESE" >/dev/null; sleep 0.5
  "$V" keys text:nihon; sleep 0.6; echo "japanese composing: value=$(val)"
  "$V" keys space; sleep 0.6; "$V" keys space; sleep 1.0
  echo "japanese converting: value=$(val) caret: $("$V" caret "$P" | cut -c1-80)"
  echo "japanese popups: $(popups | tr '\n' ';')"
  shotpop "$tag-japanese"
  "$V" keys return; sleep 0.5; echo "japanese committed: value=$(val)"
  "$V" ime select "$US" >/dev/null; sleep 0.3; "$V" keys cmd+a delete; sleep 0.3
  # Press and hold
  "$V" keys hold:e:1300; sleep 0.6
  echo "accent popups: $(popups | tr '\n' ';')"; shotpop "$tag-accent"
  "$V" keys 2; sleep 0.5; echo "accent: value=$(val)"
  "$V" keys cmd+a delete; sleep 0.3
  # Emoji and symbols picker
  "$V" keys ctrl+cmd+space; sleep 1.5
  echo "emoji popups: $(popups | tr '\n' ';')"; shotpop "$tag-emoji"
  "$V" keys text:grinning; sleep 0.8; "$V" keys return; sleep 0.8
  echo "emoji: value=$(val)"; "$V" keys escape; sleep 0.3
  # Right-click menu
  "$V" keys cmd+a "text:spelll mistake"; sleep 0.3
  "$V" click $c right; sleep 1.0
  echo "context menu items: $("$V" menu "$P" | tr '\n' ';')"
  shotpop "$tag-menu"
  "$V" keys escape; sleep 0.3
}
{
field rune text rune-single "Rune field" rune
field rune-hosted text ntv-single "Hosted NSTextField in Rune" hosted
field react basics name "React field" react
field nsh basics "#Name" "NSH field" nsh
field axref x ref-single "AppKit reference" axref
} > "$out/log.txt" 2>&1
"$T/dev/vm-app.sh" stop
"$V" ime select "$US"
"$V" ime disable "$PINYIN"; "$V" ime disable com.apple.inputmethod.SCIM
"$V" ime disable "$JAPANESE"; "$V" ime disable com.apple.inputmethod.Kotoeri
echo "$(date +%T) input sources disabled again (TISDisableInputSource)" >> "$log"
defaults read com.apple.HIToolbox AppleEnabledInputSources > "$out/sources-after.txt" 2>&1
"$V" ime list > "$out/tis-after.txt"
diff "$out/sources-before.txt" "$out/sources-after.txt" && echo "enabled input sources: same as before"
diff "$out/tis-before.txt" "$out/tis-after.txt" && echo "TIS enabled list: same as before"
cd "$out" && for f in *.png; do sips -Z 900 -s format jpeg "$f" --out "${f%.png}.jpg" >/dev/null && rm "$f"; done
