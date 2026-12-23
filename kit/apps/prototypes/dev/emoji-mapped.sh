#!/usr/bin/env bash
# Dev-only trial (T131), on its branch only: not to land as it is. Measures what a large emoji font
# costs a process when the renderer MAPS it, as it does a system font (only a file whose real path
# is under /usr/share/fonts or /usr/local/share/fonts; from anywhere else it is read onto the heap,
# which emoji-remote.sh measured). One job on the remote build machine, run from kit/:
#   kit/tests/tools/remote start kit/t131-emoji-render -- 'bash apps/prototypes/dev/emoji-mapped.sh'
# Each measured process runs in a user and mount namespace of its own (unshare, no privilege) in
# which a folder of ours is bound onto /usr/local/share/fonts. When the container refuses that, the
# fonts are copied to the container's own /usr/local/share/fonts with its own sudo (the container
# goes when the job ends; nothing on the machine changes). When that is refused too, the job says so
# and ends before it builds anything (exit 4). Removes the fonts at its end.
set -uo pipefail
T=$(git rev-parse --show-toplevel)
W=$T/build/t131
M=$W/mapped
SHARE=/usr/local/share/fonts
ROUNDS=${ROUNDS:-3}
way=
cleanup() {
  rm -rf "$W/fonts" "$M"
  [[ $way == sudo ]] && sudo -n rm -rf "$SHARE/full" "$SHARE/split"
  echo "fonts removed"
}
trap cleanup EXIT

free=$(df -Pk "$T" | awk 'NR == 2 { print int($4 / 1048576) }')
echo "free disk: $free GB"
(( free >= 15 )) || { echo "under 15 GB free: not starting"; exit 3; }

echo "user $(id -un), $(id -u); $(uname -r)"
ls -ld /usr/local/share "$SHARE" 2>&1 | sed 's/^/  /'
rm -rf "$M"; mkdir -p "$M/probe"; echo probe > "$M/probe/probe.txt"
# bound FOLDER COMMAND...: COMMAND with FOLDER bound onto $SHARE, in namespaces of its own.
bound() {
  unshare --user --map-root-user --mount bash -c '
    set -e
    share=$1 folder=$2; shift 2
    if [[ ! -d $share ]]; then mount -t tmpfs none "${share%/*}"; mkdir "$share"; fi
    mount --bind "$folder" "$share"
    exec "$@"' _ "$SHARE" "$@"
}
echo "probe 1: unshare --user --map-root-user --mount, then mount --bind FOLDER $SHARE"
if [[ $(bound "$M/probe" cat "$SHARE/probe.txt" 2>"$M/probe.err") == probe ]]; then
  way=namespace
else
  sed 's/^/  refused: /' "$M/probe.err"
  echo "probe 2: sudo -n install FILE $SHARE/ (this container's own)"
  if sudo -n install -D -m 644 "$M/probe/probe.txt" "$SHARE/full/probe.txt" 2>"$M/probe.err" && [[ $(cat "$SHARE/full/probe.txt") == probe ]]; then
    way=sudo
    sudo -n rm -rf "$SHARE/full"
  else
    sed 's/^/  refused: /' "$M/probe.err"
    echo "REFUSED both ways: nothing was built or measured"
    exit 4
  fi
fi
echo "WAY USED: $way"

rm -rf "$W/out"; mkdir -p "$W/out"
(cd "$T" && npm ci --no-audit --no-fund --loglevel=error) > "$W/out/npm.log" 2>&1 || { echo "FAIL npm ci"; tail -20 "$W/out/npm.log"; exit 1; }
crates/node-host/build-addon.sh > "$W/out/build.log" 2>&1 || { echo "FAIL build"; tail -30 "$W/out/build.log"; exit 1; }
bash apps/prototypes/dev/emoji-fonts.sh "$W/fonts" Noto-3D-128.ttf || exit 1

# A folder a build, holding one real file (the renderer looks at a file's real path).
mkdir -p "$M/share/full" "$M/share/split" "$M/none"
mv "$W/fonts/Noto-3D-128.ttf" "$M/share/full/"
python3 -I apps/prototypes/dev/emoji-split.py "$M/share/full/Noto-3D-128.ttf" "$M/share/split/Noto-3D-split.ttf" 41,82 || exit 1
if [[ $way == sudo ]]; then
  for b in full split; do sudo -n install -D -m 644 -t "$SHARE/$b" "$M/share/$b"/*.ttf || exit 1; done
fi
# mapped COMMAND...: COMMAND with the builds under $SHARE.
mapped() { if [[ $way == namespace ]]; then bound "$M/share" "$@"; else "$@"; fi; }

# Fontconfig with one build and no other color font: conf NAME FOLDER REJECTED-GLOB...
conf() {
  local name=$1 dir=$2 g; shift 2
  mkdir -p "$M/conf/$name-cache"
  {
    echo '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd"><fontconfig>'
    echo "<cachedir>$M/conf/$name-cache</cachedir><dir>$dir</dir>"
    echo '<include ignore_missing="yes">/etc/fonts/fonts.conf</include><selectfont><rejectfont>'
    for g in "$@"; do echo "<glob>$g</glob>"; done
    echo '</rejectfont></selectfont></fontconfig>'
  } > "$M/conf/$name.conf"
}
own='/usr/share/fonts/google-noto-color-emoji-fonts/*'
conf mapped-full "$SHARE/full" "$own" "$SHARE/split/*"
conf mapped-split "$SHARE/split" "$own" "$SHARE/full/*"
conf heap-full "$M/share/full" "$own" "$SHARE/*"
conf heap-split "$M/share/split" "$own" "$SHARE/*"
conf own-vector "$M/none" "$SHARE/*"
conf none "$M/none" "$own" "$SHARE/*"
echo "fontconfig's emoji font a condition:"
for c in mapped-full mapped-split heap-full heap-split own-vector none; do
  in=(); [[ $c == mapped-* ]] && in=(mapped)
  echo "  $c: $("${in[@]}" env FONTCONFIG_FILE="$M/conf/$c.conf" fc-match emoji file family)"
done

# One snapshot of the cost entries: one CONDITION PAINTER OUT [SYNC-FOLDER COUNT].
one() {
  local cond=$1 painter=$2 out=$3 sync=${4:-} count=${5:-} fc=$M/conf/$1.conf list="$1=@Noto Color Emoji" in=()
  case $cond in
    mapped-*) in=(mapped) ;;
    none) list= ;;
  esac
  "${in[@]}" env FONTCONFIG_FILE="$fc" ${list:+KIT_DEV_EMOJI_FONTS="$list"} KIT_DEV_EMOJI_TRACE="$out.trace" RUNE_CPU_FIRST="$painter" \
    ${sync:+KIT_DEV_EMOJI_SYNC="$sync" KIT_DEV_EMOJI_SYNC_N="$count"} \
    timeout 300 node packages/canvas/node/cli.mjs snapshot apps/prototypes/emoji --only "Emoji cost" --scale 2 --out "$out" > "$out.log" 2>&1
  echo "$(basename "$out") exit $? $(grep -o '[0-9]* entries, [0-9]* failed' "$out.log") $(grep -c ' mark ' "$out.trace") marks"
}

for r in $(seq "$ROUNDS"); do
  for painter in only off; do
    for cond in none own-vector mapped-split mapped-full heap-split heap-full; do
      one "$cond" "$painter" "$W/out/single-$cond-$painter-$r"
      sync=$M/sync-$cond-$painter-$r; mkdir -p "$sync"
      one "$cond" "$painter" "$W/out/pair-$cond-$painter-$r-a" "$sync" 2 &
      one "$cond" "$painter" "$W/out/pair-$cond-$painter-$r-b" "$sync" 2 &
      wait
    done
  done
done

echo "TRACES-BEGIN"
for f in "$W"/out/*.trace; do
  echo "== $(basename "$f")"
  grep -E ' (start|mark|barrier) ' "$f"
done
echo "TRACES-END"
