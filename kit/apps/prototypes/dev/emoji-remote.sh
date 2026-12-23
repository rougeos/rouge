#!/usr/bin/env bash
# Dev-only trial (T131), on its branch only: not to land as it is. The emoji trial's one job on the
# remote build machine (kit/docs/remote.md), run from kit/: fetches the fonts (emoji-fonts.sh),
# then, on each painter (RUNE_CPU_FIRST=only, the software one; off, the GPU's, Mesa's software
# drivers here), takes the trial's pictures and its measurements (KIT_DEV_EMOJI_TRACE), each font
# alone: the large builds as system fonts found through fontconfig, as our image would ship them,
# and two through the backend's own bytes path. Prints the traces, a few pictures as base64 between
# B64-BEGIN and B64-END lines, and removes the fonts when it ends.
#   kit/tests/tools/remote start kit/t131-emoji-render -- 'bash apps/prototypes/dev/emoji-remote.sh'
set -uo pipefail
K=$PWD
T=$(git rev-parse --show-toplevel)
W=$T/build/t131
ROUNDS=${ROUNDS:-3}
trap 'rm -rf "$W/fonts" "$W/fc"; echo "fonts removed"' EXIT

free=$(df -Pk "$T" | awk 'NR == 2 { print int($4 / 1048576) }')
echo "free disk: $free GB"
if (( free < 15 )); then
  echo "under 15 GB free: not starting"
  exit 3
fi

rm -rf "$W/out"
mkdir -p "$W/out" "$W/fc"
(cd "$T" && npm ci --no-audit --no-fund --loglevel=error) > "$W/out/npm.log" 2>&1 || { echo "FAIL npm ci"; tail -20 "$W/out/npm.log"; exit 1; }
crates/node-host/build-addon.sh > "$W/out/build.log" 2>&1 || { echo "FAIL build"; tail -30 "$W/out/build.log"; exit 1; }
echo "built: $(ls -la target/addon/kit_node_host.node | awk '{ print $5 }') bytes"
bash apps/prototypes/dev/emoji-fonts.sh "$W/fonts" Noto-3D-128.ttf Noto-3D-192.ttf Noto-3D-watch.ttf NotoColorEmoji.ttf Noto-COLRv1.ttf || exit 1

echo "emoji fonts the container has (fontconfig):"
fc-list ':charset=1f600' file family | sed 's/^/  /'
if [[ -w /usr/share/fonts ]]; then echo "/usr/share/fonts is writable"; else echo "/usr/share/fonts is not writable: a system font here is read onto the heap, not mapped"; fi

# One fontconfig configuration a condition: the system's, with its own emoji fonts rejected and
# one folder of ours added, holding one build.
setup_fc() {
  local name=$1 file=$2 dir=$W/fc/$name
  mkdir -p "$dir/fonts" "$dir/cache"
  [[ -z $file ]] || ln -sf "$W/fonts/$file" "$dir/fonts/$file"
  {
    echo '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd"><fontconfig>'
    echo '<include ignore_missing="yes">/etc/fonts/fonts.conf</include>'
    echo "<dir>$dir/fonts</dir><cachedir>$dir/cache</cachedir>"
    echo '<selectfont><rejectfont>'
    fc-list ':charset=1f600' file | sed 's/: *$//; s/:$//' | while read -r f; do echo "<glob>$f</glob>"; done
    echo '</rejectfont></selectfont></fontconfig>'
  } > "$dir/fonts.conf"
  FONTCONFIG_FILE=$dir/fonts.conf fc-cache "$dir/fonts" >/dev/null 2>&1
  echo "  $name: $(FONTCONFIG_FILE=$dir/fonts.conf fc-match emoji file family)"
}
echo "fontconfig conditions:"
setup_fc sys-3d-128 Noto-3D-128.ttf
setup_fc sys-3d-192 Noto-3D-192.ttf
setup_fc sys-color-bitmap NotoColorEmoji.ttf
setup_fc sys-color-vector Noto-COLRv1.ttf
setup_fc none-fc ""
# The container's own emoji font, if it has one, as a baseline.
container_family=$(fc-match emoji family)
echo "  container: $(fc-match emoji file family)"

# Runs one snapshot: CONDITION PAINTER SCALE ONLY OUT.
snap() {
  local cond=$1 painter=$2 scale=$3 only=$4 out=$5 fc list
  case $cond in
    sys-*) fc=$W/fc/$cond/fonts.conf; list="$cond=@Noto Color Emoji" ;;
    bytes-3d-watch) fc=$W/fc/none-fc/fonts.conf; list="$cond=$W/fonts/Noto-3D-watch.ttf" ;;
    bytes-color-bitmap) fc=$W/fc/none-fc/fonts.conf; list="$cond=$W/fonts/NotoColorEmoji.ttf" ;;
    none) fc=$W/fc/none-fc/fonts.conf; list= ;;
    container) fc=/etc/fonts/fonts.conf; list="$cond=@$container_family" ;;
  esac
  rm -rf "$out" "$out.trace"
  env FONTCONFIG_FILE="$fc" ${list:+KIT_DEV_EMOJI_FONTS="$list"} KIT_DEV_EMOJI_TRACE="$out.trace" RUNE_CPU_FIRST="$painter" \
    timeout 300 node packages/canvas/node/cli.mjs snapshot apps/prototypes/emoji --only "$only" --scale "$scale" --out "$out" > "$out.log" 2>&1
  echo "$(basename "$out") exit $? $(grep -c ' frame ' "$out.trace" 2>/dev/null) frames; $(grep -o '[0-9]* entries, [0-9]* failed' "$out.log")"
}

echo "pictures:"
for painter in only off; do
  for cond in sys-3d-128 sys-color-bitmap sys-color-vector; do
    for scale in 1 2; do
      [[ $painter == off && $scale == 1 ]] && continue
      snap "$cond" "$painter" "$scale" "Emoji:" "$W/out/pic-$cond-$painter-s$scale"
    done
  done
done

echo "measurements ($ROUNDS rounds, alternating):"
for r in $(seq "$ROUNDS"); do
  for painter in only off; do
    for cond in none container sys-3d-128 sys-3d-192 sys-color-bitmap sys-color-vector bytes-3d-watch bytes-color-bitmap; do
      snap "$cond" "$painter" 2 "Emoji cost" "$W/out/cost-$cond-$painter-$r"
      snap "$cond" "$painter" 2 "in text, fields" "$W/out/conv-$cond-$painter-$r"
    done
  done
done

echo "TRACES-BEGIN"
for f in "$W"/out/cost-*.trace "$W"/out/conv-*.trace; do
  echo "== $(basename "$f")"
  grep -E ' (start|registered|mark) ' "$f"
  grep ' frame ' "$f" | grep -v 'outcome=Unchanged' | sed 's/ outcome=Drawn//'
  grep -o 'ok   .*' "${f%.trace}.log"
done
echo "TRACES-END"

# A few pictures back (pictures as base64 make long logs): the 3D build's first, text and newest
# pages on the software painter at scale 1, its first page on the GPU's at scale 2, and Noto Color
# Emoji's first page at scale 1.
for pick in pic-sys-3d-128-only-s1:emoji-noto-3d-and-noto-color-drawn-by-us pic-sys-3d-128-only-s1:emoji-drawn-by-us-in-text-fields-and-a-conversation \
    pic-sys-3d-128-only-s1:emoji-drawn-by-us-flags-keycaps-and-emoji-18-0 pic-sys-3d-128-off-s2:emoji-noto-3d-and-noto-color-drawn-by-us \
    pic-sys-color-bitmap-only-s1:emoji-noto-3d-and-noto-color-drawn-by-us; do
  p=${pick%%:*} page=${pick#*:}
  f=$W/out/$p/prototypes-emoji--$page.light.png
  [[ -f $f ]] || { echo "no picture $p $page"; continue; }
  echo "B64-BEGIN $p--$page.png"
  base64 -w 120 "$f"
  echo "B64-END"
done
du -sh "$W" | sed 's/^/scratch: /'
