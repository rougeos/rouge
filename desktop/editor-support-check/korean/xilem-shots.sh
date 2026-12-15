#!/usr/bin/env bash
# Screenshot the Xilem proof's already-built kit-demo (its first screen has
# "한국어" in a multi-line field) in a private headless sway, with the default
# fonts, with FONTCONFIG_FILE rejecting Droid Sans Fallback, and with the
# Droid font directory hidden by bwrap. Builds nothing.
#
#   korean/xilem-shots.sh KIT_DEMO_BINARY OUT_DIR
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1; out=$2
RT=/tmp/edcheck-xilem
rm -rf "$RT"; mkdir -p "$RT"; chmod 700 "$RT"
export XDG_RUNTIME_DIR=$RT
printf 'output HEADLESS-1 resolution 1920x1080 scale 1\ndefault_border none\n' > "$RT/sway.conf"
WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
  setsid sway -c "$RT/sway.conf" > "$RT/sway.log" 2>&1 < /dev/null &
sway_pid=$!
for _ in $(seq 100); do [ -S "$RT/wayland-1" ] && break; sleep 0.1; done
export WAYLAND_DISPLAY=wayland-1 KIT_RENDERER=cpu KIT_AGENT_NAME=edcheck LANG=C.UTF-8

for mode in default fcfile hidden; do
  case $mode in
    default) runner=() ;;
    fcfile) runner=(env FONTCONFIG_FILE="$here/no-droid-fallback.conf") ;;
    hidden) cache=$(mktemp -d "$RT/fccache.XXXX")
            runner=(bwrap --dev-bind / / --tmpfs /usr/share/fonts/google-droid-sans-fonts
                    --setenv XDG_CACHE_HOME "$cache") ;;
  esac
  KIT_DB="$RT/tasks-$mode.db" setsid "${runner[@]}" "$bin" > "$RT/demo-$mode.log" 2>&1 < /dev/null &
  pid=$!
  sleep 8
  grim "$out/korean-xilem-$mode.png"
  kill -- -"$pid" 2>/dev/null || true
  sleep 1
done
kill -- -"$sway_pid" 2>/dev/null || kill "$sway_pid" 2>/dev/null || true
sleep 0.5
rm -rf "$RT"
echo done
