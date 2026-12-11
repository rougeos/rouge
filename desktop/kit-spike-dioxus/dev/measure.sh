#!/usr/bin/env bash
# Step 10: frame time, frame rate, CPU and memory for the release demo on the
# Visual screen (a keyframe animation over gradients, shadows and a translucent
# panel), fullscreen 1920x1080 at scale 1 and 2, CPU and GPU renderers, idle and
# animating. Restarts the headless session per scale. Prints a Markdown table.
#
#   dev/measure.sh [seconds per sample, default 5]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
secs=${1:-5}
L=/tmp/dx-session/demo.log
BIN=$HOME/target/kit-spike-dioxus/release/rouge-dx-demo
hz=$(getconf CLK_TCK)

cpu_ticks() { awk '{print $14 + $15}' "/proc/$1/stat"; }
rss_mb() { awk '/VmRSS/ {printf "%.0f", $2/1024}' "/proc/$1/status"; }
hwm_mb() { awk '/VmHWM/ {printf "%.0f", $2/1024}' "/proc/$1/status"; }

sample() { # pid -> "frames fps avg_ms p95_ms cpu%"
  local pid=$1 n0 t0 n1 t1
  n0=$(grep -c '^frame' "$L" || true); t0=$(cpu_ticks "$pid")
  sleep "$secs"
  n1=$(grep -c '^frame' "$L" || true); t1=$(cpu_ticks "$pid")
  local frames=$((n1 - n0))
  local stats
  stats=$(tail -n +$((n0 + 1)) "$L" | grep '^frame' | head -n "$frames" | sed 's/.*total_us=\([0-9]*\).*/\1/' | sort -n |
    awk '{a[NR] = $1; s += $1}
         END {
           if (NR == 0) { print "- -"; exit }
           i = int(NR * 0.95); if (i < 1) i = 1
           printf "%.1f %.1f", s / NR / 1000, a[i] / 1000
         }')
  local cpu
  cpu=$(awk -v d=$((t1 - t0)) -v hz="$hz" -v s="$secs" 'BEGIN {printf "%.0f", 100 * d / hz / s}')
  echo "$frames $(awk -v f=$frames -v s="$secs" 'BEGIN {printf "%.1f", f/s}') $stats $cpu"
}

echo "| renderer | scale | state | frames/s | avg frame ms | p95 frame ms | CPU % (of one core) | RSS MB | peak RSS MB |"
echo "|---|---|---|---|---|---|---|---|---|"
for scale in 1 2; do
  dev/session.sh start "$scale" > /dev/null
  for r in cpu gpu; do
    . /tmp/dx-session/env
    rm -f /tmp/dx-session/agent.sock
    ROUGE_FRAME_LOG=1 ROUGE_RENDERER=$r ROUGE_AGENT_SOCKET=/tmp/dx-session/agent.sock \
      setsid "$BIN" --tab visual > "$L" 2>&1 < /dev/null &
    pid=$!
    for _ in $(seq 100); do [ -S /tmp/dx-session/agent.sock ] && break; sleep 0.1; done
    sleep 2
    read -r f fps avg p95 cpu <<< "$(sample $pid)"
    echo "| $r | $scale | animating | $fps | $avg | $p95 | $cpu | $(rss_mb $pid) | $(hwm_mb $pid) |"
    tools/dxa click toggle-animation > /dev/null
    sleep 1
    read -r f fps avg p95 cpu <<< "$(sample $pid)"
    echo "| $r | $scale | idle | $fps | $avg | $p95 | $cpu | $(rss_mb $pid) | $(hwm_mb $pid) |"
    kill $pid; wait $pid 2>/dev/null || true
  done
done
dev/session.sh start 1 > /dev/null
