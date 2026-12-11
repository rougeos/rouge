#!/usr/bin/env bash
# Step 10: frame rate, CPU per frame and memory of the release demo at 1920x1080,
# scale 1 and 2, idle and while the spring animation loops. Software rendering only.
# CPU is the whole process (GPUI plus lavapipe's rasteriser threads), from /proc.
# Writes results/step10-measurements.txt and one screenshot per run.
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
DEMO="$CARGO_TARGET_DIR/release/demo"
OUT=results/step10-measurements.txt
: >"$OUT"
for scale in 1 2; do
  dev/input.sh stop >/dev/null 2>&1; dev/session.sh stop >/dev/null 2>&1
  dev/session.sh start 1920x1080 "$scale" >/dev/null
  eval "$(dev/session.sh env)"
  for mode in idle animate; do
    rm -f "$XDG_RUNTIME_DIR"/gpui-spike-bench.db*
    extra=""; [ "$mode" = animate ] && extra="SPIKE_ANIMATE=1"
    env $extra SPIKE_DB="$XDG_RUNTIME_DIR/gpui-spike-bench.db" SPIKE_TAB=visuals SPIKE_BENCH=1 \
      "$DEMO" >.logs/step10-$scale-$mode.log 2>&1 &
    pid=$!
    until grep -q "first window ready" .logs/step10-$scale-$mode.log; do sleep 0.5; done
    sleep 24   # 12 bench samples; the first few include start-up
    grim "results/step10-scale$scale-$mode.png"
    rss=$(awk '/VmRSS/{print $2}' /proc/$pid/status); hwm=$(awk '/VmHWM/{print $2}' /proc/$pid/status)
    kill $pid; wait $pid 2>/dev/null
    {
      echo "== 1920x1080 scale $scale, $mode ($(grep 'first window ready' .logs/step10-$scale-$mode.log))"
      grep '^bench' .logs/step10-$scale-$mode.log | tail -6
      echo "RSS ${rss} kB, peak ${hwm} kB"
      echo "load: $(cut -d' ' -f1-3 /proc/loadavg)"
    } >>"$OUT"
  done
done
dev/session.sh stop >/dev/null 2>&1
dev/session.sh start 1280x800 1 >/dev/null
for b in demo panel hello; do
  echo "release/$b: $(stat -c %s "$CARGO_TARGET_DIR/release/$b") bytes, stripped $(strip -o /tmp/gpui-spike-stripped "$CARGO_TARGET_DIR/release/$b" && stat -c %s /tmp/gpui-spike-stripped) bytes" >>"$OUT"
done
cat "$OUT"
