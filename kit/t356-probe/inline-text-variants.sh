#!/usr/bin/env bash
# T356 probe (never merged): how often inline-text.mjs stalls at its end, as it is and in variants,
# N runs each with a 10 s limit. Needs the scale-2 pictures of inline-text-loop.sh.
set -uo pipefail
N=${1:-800}
cd /src/kit
out=/src/build/t356-pictures/scale-2
t=packages/components/test
# A marker on stderr when the 'exit' event has run: a stall after it is in Node's own teardown.
cat > /tmp/t356-exit-mark.mjs <<'EOF'
import { writeSync } from "node:fs";
process.on("exit", (c) => writeSync(2, `EXIT-EVENT ${c}\n`));
EOF
# Variant: the exit status set, and the process left to end by itself.
sed 's/^process\.exit(failed);$/process.exitCode = failed;/' $t/inline-text.mjs > $t/t356-inline-text-natural.mjs
grep -c "process.exitCode = failed" $t/t356-inline-text-natural.mjs
variant() {
  local name=$1; shift
  local stalls=0 marked=0 i
  for i in $(seq 1 "$N"); do
    timeout --kill-after=5 10 "$@" > /tmp/v.out 2> /tmp/v.err; code=$?
    [ $i = 1 ] && echo "  $name first run: code $code, lines $(grep -c "^PASS" /tmp/v.out), $(head -c 200 /tmp/v.err)"
    if [ $code = 124 ] || [ $code = 137 ]; then
      stalls=$((stalls + 1))
      grep -q EXIT-EVENT /tmp/v.err && marked=$((marked + 1))
      echo "  $name run $i stalled (exit event seen: $(grep -c EXIT-EVENT /tmp/v.err), lines $(grep -c '^PASS' /tmp/v.out))"
    fi
  done
  echo "VARIANT $name: $stalls stalls of $N ($marked after the exit event)"
}
variant as-is node --import /tmp/t356-exit-mark.mjs $t/inline-text.mjs "$out" 2
variant natural-exit node --import /tmp/t356-exit-mark.mjs $t/t356-inline-text-natural.mjs "$out" 2
variant v8-pool-1 node --v8-pool-size=1 $t/inline-text.mjs "$out" 2
variant no-concurrent-opt node --no-concurrent-recompilation $t/inline-text.mjs "$out" 2
rm -f $t/t356-inline-text-natural.mjs
