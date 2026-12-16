#!/bin/bash
# In the macOS test VM, with VoiceOver on and our app's window in front: optional first keys
# (captured as s00), then VO-Right N times, capturing VoiceOver's caption panel after each step,
# then stacks the captures into sheets of 28 for reading by eye.
#   vo-walk.sh OUTDIR N [first keys...]
#   vo-on.sh / vo-off.sh: see vo.sh
set -u
T="$HOME/rouge-test"; out=$1; n=$2; shift 2
export VO_WAIT=${VO_WAIT:-800}
mkdir -p "$out"
i=0
if [ $# -gt 0 ]; then "$T/bin/vmt" vo "$out" "s00" "$@"; fi
while [ $i -lt "$n" ]; do
  i=$((i + 1)); tag=$(printf 's%02d' "$i")
  "$T/bin/vmt" vo "$out" "$tag" ctrl+opt+right
done
cd "$out" && ls s*.png | sort > list.txt
split -l 28 list.txt part.
for p in part.*; do "$T/bin/vmt" sheet "sheet-${p#part.}.png" $(cat "$p"); rm "$p"; done
ls sheet-*.png
