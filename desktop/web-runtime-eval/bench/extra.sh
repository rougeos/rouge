#!/usr/bin/env bash
# Runs added after all.sh: start-up again (the first start-up run stopped in its first round on a
# stale WebKit socket, since fixed) and memory with apps on the basics screen instead of the
# 1,000-row task list.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
r=~/web-eval/results
run() { echo "=== $*"; bash "$here/run.sh" "$@" || echo "=== FAILED: $*"; }
# motion and nodeside failed in all.sh on a file-mode problem of the copy (run.sh not executable)
run motion --rounds 2 --engines electron-sw,chromium-diff-lean,ehost-diff-sw --out "$r/motion.jsonl"
run nodeside --rounds 1 --counts 1,2,5 --out "$r/nodeside.jsonl"
run startup --rounds 2 --launches 5 --variants electron-sw,chromium-diff-lean,chromium-diff,ehost-diff-sw,webkit-diff \
  --out "$r/startup.jsonl"
run memory --rounds 1 --tab basics --counts 1,2,5 --variants electron-sw,chromium-diff-lean,ehost-diff-sw,webkit-diff \
  --out "$r/memory-basics.jsonl"
echo "=== EXTRA DONE"
