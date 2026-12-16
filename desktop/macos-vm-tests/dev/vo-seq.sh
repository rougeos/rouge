#!/bin/bash
# In the macOS test VM, VoiceOver on: run a scripted VoiceOver session from a spec on stdin and
# record the caption panel after each captured step.
#   @ APP SCREEN            start the app on that screen (vm-app.sh), new output folder
#   TAG KEY...              press the keys (vmt keys syntax), then capture the caption as TAG
#   TAG right*N             VO-Right N times, capturing only after the last
#   TAG click:ID            a real mouse click in the middle of the element with that id (or #label)
#   - KEY...                press keys without capturing
# Output: ~/rouge-test/results/vo-seq/<name>/<APP>-<SCREEN>/TAG.png and sheet-*.png, steps.txt
set -u
T="$HOME/rouge-test"; V="$T/bin/vmt"; name=$1
base="$T/results/vo-seq/$name"; mkdir -p "$base"
export VO_WAIT=${VO_WAIT:-900}
out=""; P=""
finish() { [ -n "$out" ] && (cd "$out" && ls [0-9]*.png 2>/dev/null | sort > list.txt && split -l 28 list.txt part. && for p in part.*; do "$V" sheet "sheet-${p#part.}.png" $(cat "$p"); rm "$p"; done); }
center() {
  "$V" find "$P" "${1#\#}" | grep -m1 -E "id=\"$1\"|desc=\"${1#\#}\"|title=\"${1#\#}\"" | sed -n 's/.*frame=(\([0-9-]*\),\([0-9-]*\),\([0-9]*\),\([0-9]*\)).*/\1 \2 \3 \4/p' \
    | awk '{printf "%d %d", $1 + $3 / 2, $2 + ($4 > 40 ? 14 : $4 / 2)}'
}
n=0
while read -r tag rest; do
  [ -z "$tag" ] || [ "${tag#\#}" != "$tag" ] && continue
  if [ "$tag" = "@" ]; then
    finish
    set -- $rest
    r=$("$T/dev/vm-app.sh" start "$1" "$2") || { echo "no window: $rest"; out=""; continue; }
    P=${r%% *}; out="$base/$1-$2"; rm -rf "$out"; mkdir -p "$out"; n=0; sleep 1.2
    continue
  fi
  [ -n "$out" ] || continue
  if [ "$tag" = "-" ]; then "$V" keys $rest; sleep 0.3; continue; fi
  n=$((n + 1)); t=$(printf '%02d-%s' "$n" "$tag")
  case "$rest" in
    right\*[0-9]*)
      k=${rest#right\*}; for _ in $(seq 1 $((k - 1))); do "$V" keys ctrl+opt+right; sleep 0.25; done
      "$V" vo "$out" "$t" ctrl+opt+right >/dev/null ;;
    click:*)
      c=$(center "${rest#click:}"); [ -n "$c" ] && "$V" click $c
      "$V" vo "$out" "$t" >/dev/null ;;
    *) "$V" vo "$out" "$t" $rest >/dev/null ;;
  esac
  echo "$t	$rest" >> "$out/steps.txt"
done
finish
"$T/dev/vm-app.sh" stop
