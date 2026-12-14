#!/usr/bin/env bash
# The desktop/bench measurements for this spike, in its own headless sway session
# (desktop/bench/session.sh), both window sizes. Results: results/bench/<phase>-[TAG-]<size>.jsonl.
# PHASES, APPS and TAG (a file-name tag for a partial re-run) may be set in the environment.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
T=${CARGO_TARGET_DIR:-$HOME/target/kit-spike-gtk}
export BENCH_BIN=$T/bench
export BENCH_SCRATCH=/tmp/bench-gtk-scratch
mkdir -p "$BENCH_BIN" "$here/../results/bench"
for b in gtk-rs-min gtk-rs-demo; do strip -o "$BENCH_BIN/$b" "$T/release/$b"; done
gcc -O2 -o "$BENCH_BIN/gtk-min" "$repo/desktop/bench/apps/gtk-min.c" $(pkg-config --cflags --libs gtk4)
strip "$BENCH_BIN/gtk-min"
ls -l "$BENCH_BIN"
res=$here/../results/bench
for size in 800x600 1920x1080; do
  eval "$("$repo/desktop/bench/session.sh" start "${size%x*}" "${size#*x}")"
  timeout 300 python3 "$here/bench-gtk.py" prep --out "$res/prep-$size.jsonl" >/dev/null
  for ph in ${PHASES:-memory rows anim startup}; do
    [ "$ph" = startup ] && [ "$size" != 800x600 ] && continue
    echo "== $ph $size $(cut -d' ' -f1-3 /proc/loadavg) $(date +%T)"
    f=$ph-${TAG:+$TAG-}$size
    timeout 1800 python3 "$here/bench-gtk.py" "$ph" --size "$size" ${APPS:+--apps $APPS} --out "$res/$f.jsonl" >/dev/null 2>"$res/$f.err"
    echo "   exit $?"
  done
  "$repo/desktop/bench/session.sh" stop
done
