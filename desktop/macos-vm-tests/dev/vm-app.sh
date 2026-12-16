#!/bin/bash
# In the macOS test VM: start one of the test apps on a given screen, wait for its window, click
# an empty corner of it so it becomes the active app, and note its pid and window.
#   vm-app.sh start APP [SCREEN] [VAR=value...]   -> prints "pid wid x y w h"
#   vm-app.sh stop
# APP: rune (Rune-drawn only), rune-hosted (AppKit twins on Text and Controls; tasks with hosted
# fields), rune-bounce (Scroll tab with Rune's own bounce), react (React demo on Rune, Node),
# react-bun, nsh (Native Shell demo), axref (plain AppKit controls), axref-scroll (NSScrollView list)
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
pidf="$T/tmp/app.pid"; winf="$T/tmp/app.win"
stop() {
  if [ -f "$pidf" ]; then
    p=$(cat "$pidf"); kill "$p" 2>/dev/null
    for _ in 1 2 3 4 5 6 7 8 9 10; do kill -0 "$p" 2>/dev/null || break; sleep 0.3; done
    kill -9 "$p" 2>/dev/null; rm -f "$pidf" "$winf"
  fi
}
case "$1" in
  stop) stop; exit 0 ;;
  start) ;;
  *) echo "usage: $0 start APP [SCREEN] [VAR=value...] | stop" >&2; exit 2 ;;
esac
stop
app=$2; screen=${3:-basics}; shift 3 2>/dev/null || shift $#
R="$RUNE_BUILD/target/release"
mkdir -p "$T/build/run"; cd "$T/build/run"
db="$T/build/run/$app-$screen.db"; rm -f "$db" "$db-wal" "$db-shm"
# INSPECT=PATH opens Rune's inspect socket (frame counter) in the Rune and React apps.
ia=(); ra=(); if [ -n "${INSPECT:-}" ]; then ia=(--inspect-socket "$INSPECT"); ra=(-- --inspect-socket "$INSPECT"); fi
case "$app" in
  rune)        env DEMO_DB="$db" DEMO_TAB="$screen" DEMO_NATIVE=0 DEMO_SIZE=1000x760 "$@" "$R/rune-demo" ${ia[@]+"${ia[@]}"} >"$T/logs/app.log" 2>&1 & ;;
  rune-hosted) if [ "$screen" = tasks ]; then set -- DEMO_NATIVE_TASKS=1 "$@"; fi
               env DEMO_DB="$db" DEMO_TAB="$screen" DEMO_SIZE=1000x760 "$@" "$R/rune-demo" ${ia[@]+"${ia[@]}"} >"$T/logs/app.log" 2>&1 & ;;
  rune-bounce) env DEMO_DB="$db" DEMO_TAB=scroll DEMO_NATIVE=0 DEMO_BOUNCE=1 DEMO_SIZE=1000x760 "$@" "$R/rune-demo" ${ia[@]+"${ia[@]}"} >"$T/logs/app.log" 2>&1 & ;;
  react|react-bun)
    export SPIKE_BUILD="$RUNE_BUILD"; . "$RUNE_SPIKE/dev/env.sh"
    rt=node; [ "$app" = react-bun ] && rt=bun
    mkdir -p "$RUNE_BUILD/run/react"; cd "$RUNE_BUILD/run/react"
    env DEMO_DB="$db" DEMO_TAB="$screen" RR_TITLE="React on Rune" "$@" "$rt" "$REACT_DIR/dev/launch.mjs" --bundle "$REACT_DIR/dist/app.mjs" ${ra[@]+"${ra[@]}"} >"$T/logs/app.log" 2>&1 & ;;
  nsh)
    mkdir -p "$NSH_BUILD/home"
    env HOME="$NSH_BUILD/home" APP_DB="$db" DEMO_TAB="$screen" DEMO_SIZE=1000x760 "$@" "$NSH_BUILD/out/nshdemo.app/Contents/MacOS/nshdemo" >"$T/logs/app.log" 2>&1 & ;;
  axref)        env AXREF_STAY=1 "$@" "$R/axref" >"$T/logs/app.log" 2>&1 & ;;
  axref-scroll) env "$@" "$R/axref" --scroll >"$T/logs/app.log" 2>&1 & ;;
  *) echo "unknown app $app" >&2; exit 2 ;;
esac
pid=$!; echo "$pid" > "$pidf"
t0=$(perl -MTime::HiRes=time -e 'printf "%.3f", time')
for _ in $(seq 1 100); do
  # the largest normal-layer window of the process (NSH keeps a hidden host window too)
  w=$("$T/bin/vmt" windows "$pid" 2>/dev/null | awk '/layer=0 /{split($3,b,"=");split(b[2],c,","); if (c[3]*c[4] > best) {best=c[3]*c[4]; line=$0}} END{print line}')
  [ -n "$w" ] && break
  sleep 0.1
done
t1=$(perl -MTime::HiRes=time -e 'printf "%.3f", time')
[ -n "$w" ] || { echo "no window for $app" >&2; exit 1; }
wid=$(echo "$w" | sed 's/^id=\([0-9]*\).*/\1/'); b=$(echo "$w" | sed 's/.*bounds=\([0-9,-]*\).*/\1/')
IFS=, read -r x y ww hh <<<"$b"
sleep "${SETTLE:-1.2}"
# Activate with a click in an empty corner of the window (bottom right, inside the content).
[ "${NOCLICK:-0}" = 1 ] || "$T/bin/vmt" click $((x + ww - 12)) $((y + hh - 12))
sleep 0.4
echo "$pid $wid $x $y $ww $hh" > "$winf"
echo "$pid $wid $x $y $ww $hh window_after_s=$(echo "$t1 - $t0" | bc)"
