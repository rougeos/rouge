#!/usr/bin/env bash
# T356 probe (never merged): each test script that ends with process.exit, N runs (niced), as CI
# runs it where CI does; a run still alive at 5 times the first run's time (at least 10 s) is a
# stall, and an 'exit' event marker says whether it was in Node's teardown.
set -uo pipefail
N=${1:-300}
cd /src/kit
pics=/src/build/t356-pictures
t=packages/components/test
node --version
eval "$(tests/lib/session.sh start 2)"
[ -d $pics/scale-2 ] || timeout 900 node packages/canvas/node/cli.mjs snapshot packages/components --out $pics/scale-2 --scale 2 > /dev/null 2>&1
[ -d $pics/prototypes/scale-2 ] || timeout 900 node packages/canvas/node/cli.mjs snapshot apps/prototypes --out $pics/prototypes/scale-2 --scale 2 > /dev/null 2>&1
tests/lib/session.sh stop
eval "$(tests/lib/session.sh start 1)"
[ -d $pics/scale-1 ] || timeout 900 node packages/canvas/node/cli.mjs snapshot packages/components --out $pics/scale-1 --scale 1 > /dev/null 2>&1
tests/lib/session.sh stop
cat > /tmp/t356-exit-mark.mjs <<'EOF'
import { writeSync } from "node:fs";
process.on("exit", (c) => writeSync(2, `EXIT-EVENT ${c}\n`));
EOF
one() {
  local name=$1; shift
  local t0 t1 first limit stalls=0 after=0 codes=""
  t0=$(date +%s%N)
  nice -n 10 node --import /tmp/t356-exit-mark.mjs "$@" > /tmp/e.out 2> /tmp/e.err; local c0=$?
  t1=$(date +%s%N)
  first=$(( (t1 - t0) / 1000000 ))
  limit=$(( first * 5 / 1000 + 1 )); [ $limit -lt 10 ] && limit=10
  echo "  $name: first run ${first} ms, exit $c0, $(grep -c '^PASS' /tmp/e.out) PASS, $(grep -c '^FAIL' /tmp/e.out) FAIL; limit ${limit} s"
  for i in $(seq 2 "$N"); do
    timeout --kill-after=5 $limit nice -n 10 node --import /tmp/t356-exit-mark.mjs "$@" > /tmp/e.out 2> /tmp/e.err; c=$?
    if [ $c = 124 ] || [ $c = 137 ]; then
      stalls=$((stalls + 1)); grep -q EXIT-EVENT /tmp/e.err && after=$((after + 1))
    elif [ $c != $c0 ]; then codes="$codes $i:$c"
    fi
  done
  echo "STALLS $name: $stalls of $N ($after after the exit event)${codes:+; other exit codes:$codes}"
}
one checks $t/checks.mjs $pics/scale-2
one window-corner $t/window-corner.mjs $pics/scale-2 2
one toolbar-size $t/toolbar-size.mjs $pics/scale-2 2
one shadows-elevation $t/shadows-elevation.mjs $pics/scale-2 2
one shadows-window-macos $t/shadows-window-macos.mjs $pics/scale-2 2
one gradients $t/gradients.mjs $pics/scale-2 2
one code-view $t/code-view.mjs $pics/scale-2 2
one window-layout $t/window-layout.mjs $pics/prototypes/scale-2 2
one cap-centring $t/cap-centring.mjs
one gray $t/gray.mjs $pics/scale-2 2
one icons-at-1x-drawn $t/icons-at-1x-drawn.mjs $pics/scale-1
echo "NOT RUN: corners-vs-reference (needs resvg) and shadows-vs-browser (needs a headless Chromium); CI runs neither"
