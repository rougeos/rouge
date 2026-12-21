#!/usr/bin/env bash
# T356 probe (never merged): inline-text.mjs at scale 2, N times on one snapshot folder, each timed;
# a run still alive after 8 s has its threads' kernel state and Node's own report printed.
set -uo pipefail
N=${1:-300}
cd /src/kit
out=/src/build/t356-pictures
node --version
if [ ! -d "$out/scale-2" ]; then
  eval "$(tests/lib/session.sh start 2)"
  timeout 900 node packages/canvas/node/cli.mjs snapshot packages/components --out "$out/scale-2" --scale 2 > /dev/null 2>&1
  tests/lib/session.sh stop
fi
ls "$out/scale-2" | grep -c png
slow=0
for i in $(seq 1 "$N"); do
  t0=$(date +%s%N)
  timeout --kill-after=10 60 node --report-on-signal --report-signal=SIGUSR2 --report-directory=/src/build/t356-reports \
    packages/components/test/inline-text.mjs "$out/scale-2" 2 > /tmp/it.out 2>&1 &
  pid=$!
  dumped=0
  while kill -0 $pid 2>/dev/null; do
    sleep 0.2
    el=$(( ($(date +%s%N) - t0) / 1000000 ))
    if [ $dumped = 0 ] && [ $el -gt 8000 ]; then
      dumped=1
      np=$(pgrep -P $pid node || true)
      echo "run $i STILL ALIVE at ${el} ms (node pid $np)"
      for t in /proc/$np/task/*; do echo "  task $(basename $t) $(cat $t/comm) state=$(awk '{print $3}' $t/stat) wchan=$(cat $t/wchan)"; done
      cat /proc/$np/stack 2>/dev/null | head -5
      ls -l /proc/$np/fd 2>/dev/null | awk '{print "  fd", $9, $10, $11}' | head -10
      kill -USR2 $np 2>/dev/null; sleep 2; ls /src/build/t356-reports 2>/dev/null | tail -1
    fi
  done
  wait $pid; code=$?
  el=$(( ($(date +%s%N) - t0) / 1000000 ))
  [ $el -gt 3000 ] && slow=$((slow + 1))
  echo "run $i code $code ms $el lines $(grep -c '^PASS' /tmp/it.out)"
done
echo "DONE slow(>3s) $slow of $N"
for r in /src/build/t356-reports/*.json; do [ -f "$r" ] && python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print("REPORT", sys.argv[1]); print(json.dumps(d.get("javascriptStack"),indent=0)[:1500]); print([ (h.get("type"),h.get("is_active")) for h in d.get("libuv",[])][:20])' "$r"; done
