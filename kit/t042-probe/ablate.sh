#!/usr/bin/env bash
# T042 probe C, never merged: runs the ablations of ablations.txt named on the command line (all
# by default) one at a time: applies the kit-side change, builds the module and scroll_trace
# (warm: the renderer is not touched), runs the conformance groups and behaviour parts listed,
# prints a summary line per stage and every line that is not a PASS, and takes the change back.
set -uo pipefail
cd "$(dirname "$0")/.."
list=t042-probe/ablations.txt
names=${*:-$(grep -v '^#' "$list" | cut -d'|' -f1 | tr -d ' ')}
export KIT_SCROLL_TRACE=$PWD/target/release/examples/scroll_trace
summ() { awk '/^PASS /{p++} /^(FAIL|KNOWN|UNJUDGED|FIXED) /{print; o++} END{printf "  -> %d PASS, %d other\n", p, o}'; }
for n in $names; do
  line=$(grep -E "^$n +\|" "$list") || { echo "no ablation $n"; continue; }
  conf=$(echo "$line" | cut -d'|' -f3 | tr -d ' '); parts=$(echo "$line" | cut -d'|' -f4 | tr -d ' ')
  echo "=== ABLATION $n ($(echo "$line" | cut -d'|' -f2 | sed 's/^ *//;s/ *$//')) $(date -u +%H:%M:%S)"
  if [ "$n" != none ]; then git apply "t042-probe/ablate/$n.diff" || { echo "FAIL apply $n"; continue; }; fi
  if ! { crates/node-host/build-addon.sh >/tmp/abl-build.log 2>&1 && cargo build --release -q -p kit-backend-rune --example scroll_trace >>/tmp/abl-build.log 2>&1; }; then
    echo "FAIL build $n"; grep -E "^error" -A8 /tmp/abl-build.log | head -40
  else
    [ "$conf" = - ] || { echo "-- conformance $conf"; bash tests/conformance/run.sh --only "$conf" 2>&1 | summ; }
    [ "$parts" = - ] || { echo "-- behaviour $parts"; bash packages/components/test/behaviour.sh --only "$parts" 2>&1 | summ; }
  fi
  [ "$n" = none ] || git apply -R "t042-probe/ablate/$n.diff"
done
echo "=== done $(date -u +%H:%M:%S)"
