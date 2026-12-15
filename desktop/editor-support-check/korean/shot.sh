#!/usr/bin/env bash
# Run a Wayland app in the headless sway session of the Dioxus spike and take a
# screenshot, under one of three font setups:
#
#   korean/shot.sh MODE OUT.png -- COMMAND [ARGS]
#
#   MODE default  the machine's fonts as installed
#   MODE fcfile   FONTCONFIG_FILE=no-droid-fallback.conf (Droid Sans Fallback rejected)
#   MODE hidden   bwrap with an empty tmpfs over the Droid fonts directory and a
#                 private fontconfig cache, so the font files are not visible at all
#
# The session must be up (dev/session.sh start in the spike checkout).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mode=$1; out=$2; shift 2; [ "$1" = -- ] && shift
. /tmp/dx-session/env
export ROUGE_AGENT_SOCKET=/tmp/dx-session/agent.sock
rm -f "$ROUGE_AGENT_SOCKET"

case $mode in
  default) runner=() ;;
  fcfile) runner=(env FONTCONFIG_FILE="$here/no-droid-fallback.conf") ;;
  hidden)
    cache=$(mktemp -d /tmp/edcheck-fccache.XXXX)
    runner=(bwrap --dev-bind / / --tmpfs /usr/share/fonts/google-droid-sans-fonts
            --setenv XDG_CACHE_HOME "$cache") ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac

# What fontconfig itself answers under this setup, for the record.
"${runner[@]}" fc-match ':lang=ko:charset=ac00' family file
"${runner[@]}" fc-match -s 'sans-serif' family | head -4
"${runner[@]}" fc-list | grep -c DroidSansFallback || true

setsid "${runner[@]}" "$@" > "/tmp/dx-session/app-$mode.log" 2>&1 < /dev/null &
pid=$!
sleep 8
grim "$out"
# setsid made the app a process-group leader: stop the whole group.
kill -- -"$pid" 2>/dev/null || true
sleep 1
echo "wrote $out"
