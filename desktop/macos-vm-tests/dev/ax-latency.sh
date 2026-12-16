#!/bin/bash
# In the macOS test VM: how soon after launch an outside accessibility client sees each app's
# tree. Polls the outside dump every 50 ms from launch; reports the first time the window is
# listed and the first time its content (more than 10 elements) is there. 3 runs per app.
set -u
. "$HOME/rouge-test/dev/vm-env.sh"
X="$RUNE_BUILD/bin/axdump-external"; out="$T/results/ax-outside/latency.txt"
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time'; }
for app in rune react nsh axref; do
  for run in 1 2 3; do
    t0=$(now)
    NOCLICK=1 SETTLE=0 "$T/dev/vm-app.sh" start "$app" basics >/dev/null &
    sleep 0.05
    tw=""; tc=""
    for _ in $(seq 1 120); do
      [ -f "$T/tmp/app.pid" ] || { sleep 0.05; continue; }
      P=$(cat "$T/tmp/app.pid")
      n=$("$X" "$P" 40 2>/dev/null | grep -c .)
      t=$(echo "$(now) - $t0" | bc)
      [ -z "$tw" ] && [ "$n" -gt 1 ] && tw=$t
      [ "$n" -gt 12 ] && { tc=$t; break; }
      sleep 0.05
    done
    wait
    echo "$app run $run: window in tree after ${tw:-never} s, content after ${tc:-never} s ($n lines)" | tee -a "$out"
    "$T/dev/vm-app.sh" stop
  done
done
