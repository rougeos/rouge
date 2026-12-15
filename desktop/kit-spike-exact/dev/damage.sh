#!/usr/bin/env bash
# Step 11: partial repaint and idle. Which region does the host tell the compositor it redrew
# (wl_surface.damage / damage_buffer) when one label changes, while a caret blinks, and when
# nothing happens; plus idle CPU and wake-ups on a static tab and on the Tasks tab (which polls).
# Uses the Wayland protocol log (WAYLAND_DEBUG=client). CPU painter, then GPU painter (lavapipe).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/exact-session/env
I=$here/input.sh
out=$here/../results/step11-damage.txt
: > "$out"
log=/tmp/exact-session/demo.log
seg() { sed -n "$(($1+1)),$2p" "$log"; }
dmg() { grep -o 'wl_surface#[0-9]*\.damage[_a-z]*([^)]*)' | sort | uniq -c | sort -rn | head -6; }
ctx() { cat /proc/$1/task/*/status | awk '/ctxt_switches/ {s+=$2} END {print s}'; }
ticks() { awk '{print $14+$15}' /proc/$1/stat; }
for p in cpu gpu; do
  "$here/run.sh" stop; sleep 0.5
  "$here/run.sh" demo EXACT_PAINTER=$p WAYLAND_DEBUG=client >/dev/null
  sleep 4
  pid=$(pgrep -f 'host-dev/demo-linux' | head -1)
  n0=$(wc -l < "$log"); $I click 73 83; sleep 0.8; n1=$(wc -l < "$log")
  $I move 900 700; sleep 0.5
  a0=$(wc -l < "$log"); s0=$(ctx $pid); c0=$(ticks $pid); sleep 5
  a1=$(wc -l < "$log"); s1=$(ctx $pid); c1=$(ticks $pid)
  $I click 333 132; sleep 0.5; n2=$(wc -l < "$log"); sleep 3; n3=$(wc -l < "$log")
  $I click 120 24; sleep 2
  t0=$(wc -l < "$log"); u0=$(ctx $pid); e0=$(ticks $pid)
  sleep 5
  t1=$(wc -l < "$log"); u1=$(ctx $pid); e1=$(ticks $pid)
  {
    echo "== painter $p, window $(swaymsg -t get_tree | jq -r '.. | objects | select(.pid?) | "\(.rect.width)x\(.rect.height)"') (logical; scale 1.5)"
    echo "-- one label changes (counter click): commits $(seg $n0 $n1 | grep -c 'wl_surface#[0-9]*\.commit()'); damage requests:"
    seg $n0 $n1 | dmg
    echo "-- idle 5 s on Basics, nothing focused: protocol lines $((a1-a0)), commits $(seg $a0 $a1 | grep -c 'commit()'), context switches/s $(( (s1-s0)/5 )), CPU ticks $((c1-c0)) (1 tick = 10 ms)"
    echo "-- caret blinking 3 s in a focused field: commits $(seg $n2 $n3 | grep -c 'wl_surface#[0-9]*\.commit()'); damage requests:"
    seg $n2 $n3 | dmg
    echo "-- idle 5 s on Tasks (polls the database every 500 ms): commits $(seg $t0 $t1 | grep -c 'commit()'), context switches/s $(( (u1-u0)/5 )), CPU ticks $((e1-e0))"
  } >> "$out"
done
"$here/run.sh" stop
cat "$out"
