#!/usr/bin/env bash
# Bun's idle wake-ups by thread, with the JavaScriptCore and mimalloc options that might stop them,
# against Node and the any-thread designs. Inside opt/dev/with-session.sh, from ~/rr-opt.
set -uo pipefail
o=opt/results/wakeups.jsonl
rm -f "$o"
w() { timeout 60 python3 opt/dev/wakeups.py --out "$o" "$@" | cut -c1-400; }
for i in 1 2; do
  w --variant bun --label "bun"
  w --variant bun --config single --label "bun, one CPU"
  w --variant bun --env BUN_JSC_numberOfGCMarkers=1 --env BUN_JSC_useConcurrentGC=0 --label "bun, GC markers 1, no concurrent GC"
  w --variant bun --env BUN_JSC_useConcurrentJIT=0 --env BUN_JSC_useJIT=0 --label "bun, no JIT"
  w --variant bun --env MIMALLOC_PURGE_DELAY=-1 --label "bun, mimalloc purge off"
  w --variant bun --env BUN_GARBAGE_COLLECTOR_LEVEL=0 --label "bun, GC level 0"
  w --variant bun-anythread --label "bun any-thread (no worker)"
  w --variant node --label "node"
  w --variant qjs --label "qjs"
done
echo wakeups done
