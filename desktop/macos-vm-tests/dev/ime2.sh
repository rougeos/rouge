#!/bin/bash
# In the macOS test VM: input methods, second pass. Pinyin and Japanese (Romaji) composed in each
# kind of field, the input source selected after the field has focus and checked before typing;
# the candidate window's frame compared with the caret's. The input sources are removed after and
# the saved list of enabled sources is written back. Output: ~/rouge-test/results/ime2/
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; out="$T/results/ime2"; rm -rf "$out"; mkdir -p "$out"
log="$T/results/settings/changes.log"
PINYIN=com.apple.inputmethod.SCIM.ITABC
JA=com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese
US=com.apple.keylayout.US
center() {
  "$V" find "$P" "${1#\#}" | grep -m1 -E "id=\"$1\"|desc=\"${1#\#}\"" | sed -n 's/.*frame=(\([0-9-]*\),\([0-9-]*\),\([0-9]*\),\([0-9]*\)).*/\1 \2 \3 \4/p' \
    | awk '{printf "%d %d", $1 + $3 / 2, $2 + $4 / 2}'
}
popups() { "$V" popups "$P" | grep -v ' layer=0 '; }
defaults read com.apple.HIToolbox AppleEnabledInputSources > "$out/sources-before.txt" 2>&1
"$V" ime list | sort > "$out/tis-before.txt"
for s in com.apple.inputmethod.SCIM "$PINYIN" com.apple.inputmethod.Kotoeri.RomajiTyping "$JA"; do "$V" ime enable "$s"; done
echo "$(date +%T) input sources enabled for the second pass: Pinyin - Simplified, Japanese Romaji" >> "$log"
compose() { # compose SOURCE KEYS... (then the current source, value, caret, popups)
  local src=$1 tag=$2; shift 2
  "$V" ime select "$src" >/dev/null; sleep 0.8
  echo "$tag source: $("$V" ime current)"
  "$V" keys "$@"; sleep 1.5
  echo "$tag value: $("$V" get "$P" "$F" AXValue)"
  echo "$tag caret: $("$V" caret "$P" | cut -c1-90)"
  popups | sed "s/^/$tag popup: /"
  popups | while read -r line; do id=$(echo "$line" | sed 's/id=\([0-9]*\).*/\1/'); screencapture -x -o -l"$id" "$out/$name-$tag-$id.png"; done
  screencapture -x -o -l"$W" "$out/$name-$tag-window.png"
}
field() {
  local app=$1 screen=$2; F=$3; name=$4
  r=$("$T/dev/vm-app.sh" start "$app" "$screen"); read -r P W _ <<<"$r"; sleep 1
  c=$(center "$F"); [ -n "$c" ] || { echo "$name: $F not found"; return; }
  echo "## $name"
  "$V" click $c; sleep 0.5; "$V" keys cmd+a delete; sleep 0.3
  compose "$PINYIN" pinyin text:nihao
  "$V" keys space; sleep 0.6; echo "pinyin committed: $("$V" get "$P" "$F" AXValue)"
  "$V" ime select "$US" >/dev/null; sleep 0.3; "$V" keys cmd+a delete; sleep 0.3
  compose "$JA" japanese text:nihongo space
  "$V" keys space; sleep 1.2
  echo "japanese candidates: $(popups | tr '\n' ';')"
  popups | while read -r line; do id=$(echo "$line" | sed 's/id=\([0-9]*\).*/\1/'); screencapture -x -o -l"$id" "$out/$name-jcand-$id.png"; done
  "$V" keys return; sleep 0.6; echo "japanese committed: $("$V" get "$P" "$F" AXValue)"
  "$V" ime select "$US" >/dev/null; sleep 0.3
}
{
field rune text rune-single rune
field rune-hosted text ntv-single hosted
field react basics name react
field nsh basics "#Name" nsh
field axref x ref-single axref
} > "$out/log.txt" 2>&1
"$T/dev/vm-app.sh" stop
"$V" ime select "$US"
for s in "$PINYIN" com.apple.inputmethod.SCIM "$JA" com.apple.inputmethod.Kotoeri.RomajiTyping; do "$V" ime disable "$s"; done
defaults write com.apple.HIToolbox AppleEnabledInputSources -array \
  '{InputSourceKind="Keyboard Layout";"KeyboardLayout ID"=0;"KeyboardLayout Name"="U.S.";}' \
  '{"Bundle ID"="com.apple.CharacterPaletteIM";InputSourceKind="Non Keyboard Input Method";}'
sleep 2
echo "$(date +%T) input sources disabled again and the enabled list written back (US + CharacterPaletteIM)" >> "$log"
defaults read com.apple.HIToolbox AppleEnabledInputSources > "$out/sources-after.txt" 2>&1
"$V" ime list | sort > "$out/tis-after.txt"
diff "$out/sources-before.txt" "$out/sources-after.txt" && echo "enabled input sources (prefs): same as before"
diff "$out/tis-before.txt" "$out/tis-after.txt" && echo "TIS enabled list: same as before"
cd "$out" && for f in *.png; do sips -Z 900 -s format jpeg "$f" --out "${f%.png}.jpg" >/dev/null && rm "$f"; done
