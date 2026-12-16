#!/usr/bin/env bash
# Inside the Linux machine, in a session from the React proof's dev/session.sh (eval its output
# first): launch the React proof's unchanged demo bundle on one host, wait for React's first
# frame, screenshot the window and dump the inspect tree, then stop it.
#
#   dev/shot.sh HOST TAB NAME [SIZE] [PAINTER]
#     HOST     own | rune
#     PAINTER  cpu (default) | gpu
# Env: RR (the React proof's checkout, default ~/rr-spike), OUT (default ~/own-host/results).
set -euo pipefail
host=$1 tab=$2 name=$3 size=${4:-1000x760} painter=${5:-cpu}
rr=${RR:-$HOME/rr-spike}
out=${OUT:-$HOME/own-host/results}
run=$HOME/own-host/run
mkdir -p "$out" "$run"
node=/opt/node-v26.15.0/bin/node
case $host in
  own) export RUNE_REACT_ADDON=$HOME/own-host/ownhost.node ;;
  rune) export RUNE_REACT_ADDON=$rr/rune_react_host.node ;;
esac
if [ "$painter" = cpu ]; then export RUNE_CPU_FIRST=only; else unset RUNE_CPU_FIRST; fi
sock=$run/inspect-shot.sock
rm -f "$sock" "$run/shot.err"
cd "$rr"
DEMO_TAB=$tab DEMO_DB=$run/shot.db timeout 60 "$node" dev/launch.mjs --bundle dist/app.mjs --size "$size" -- --inspect-socket "$sock" 2>"$run/shot.err" &
pid=$!
for _ in $(seq 200); do grep -q first-frame "$run/shot.err" 2>/dev/null && break; sleep 0.05; done
sleep ${SETTLE:-1.5}
python3 "$rr/dev/rune_inspect.py" "$sock" tree '{}' >"$out/$name-tree.json" 2>/dev/null || true
geom=$(swaymsg -t get_tree -r | python3 -c "
import json,sys
t=json.load(sys.stdin); pids={$pid,$(pgrep -P $pid | tr '\n' ',')0}
st=[t]
while st:
  n=st.pop()
  if n.get('pid') in pids:
    r=n['rect']; print(f\"{r['x']},{r['y']} {r['width']}x{r['height']}\"); break
  st+=n.get('nodes',[])+n.get('floating_nodes',[])
")
[ -n "$geom" ] && grim -g "$geom" "$out/$name.png" || echo "no window for $pid"
grep -m1 first-frame "$run/shot.err" || tail -5 "$run/shot.err"
kill $pid 2>/dev/null || true
wait $pid 2>/dev/null || true
