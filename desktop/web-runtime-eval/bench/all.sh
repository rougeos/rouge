#!/usr/bin/env bash
# Every phase, each in a fresh session; results in ~/web-eval/results/*.jsonl.
#   SESSION_SH=<checkout>/desktop/bench/session.sh bench/all.sh
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
r=~/web-eval/results
mkdir -p "$r"
run() { echo "=== $*"; bash "$here/run.sh" "$@" || echo "=== FAILED: $*"; }

# (the first round of electron, electron-sw, chromium-same and chromium-diff was taken in an
# earlier start of this script, which then stopped on the lean engine exiting with no window)
run memory --rounds 2 --idle --counts 1,2,5,10 \
  --variants chromium-same-lean,chromium-diff-lean,ehost-same-sw,ehost-diff-sw,webkit-diff \
  --out "$r/memory.jsonl"
run memory --rounds 1 --idle --counts 1,2,5,10 \
  --variants electron,electron-sw,chromium-same,chromium-diff \
  --out "$r/memory.jsonl"
run memory --rounds 1 --counts 1,2,5,10 \
  --variants chromium-diff-lean-pps,chromium-same-lean-pps,chromium-diff-lean-limit1,chromium-diff-lean-nospare,ehost-diff \
  --out "$r/memory-flags.jsonl"
run startup --rounds 3 --launches 5 --variants electron-sw,chromium-diff-lean,chromium-diff,ehost-diff-sw,webkit-diff \
  --out "$r/startup.jsonl"
run interact --rounds 2 --engines electron-sw,chromium-diff-lean,ehost-diff-sw --out "$r/interact.jsonl"
run motion --rounds 2 --engines electron-sw,chromium-diff-lean,ehost-diff-sw --out "$r/motion.jsonl"
run nodeside --rounds 1 --counts 1,2,5 --out "$r/nodeside.jsonl"
echo "=== ALL DONE"
