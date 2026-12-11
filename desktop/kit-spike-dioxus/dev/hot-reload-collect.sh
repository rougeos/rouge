#!/usr/bin/env bash
# Collect the hot-reload test output and dx's log into results/hot-reload-hotpatch.txt.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
out=$here/results/hot-reload-hotpatch.txt
{
  echo "# dx 0.8.0-alpha.4 serve (hot-patching on, its default), demo on the CPU renderer, Tasks screen."
  echo "# Taken 2026-12-10 between 21:55 and 22:15 local, load average 0.5 to 4 (quiet machine)."
  echo "# draft kept: the NewTask draft (component-local) still present 1 s after the change appeared."
  echo "# Round 1 checked it too early; rounds 2 to 4 are the valid check. See the README for the manual checks."
  echo
  echo "## Round 1 (all cases, timeout 240 s)"
  grep -E "^ |^- |round" /tmp/dx-session/hr-hotpatch-1.txt || true
  echo
  echo "## Rounds 2 to 4 (without the CSS-file case)"
  cat /tmp/dx-session/hr-hotpatch-2.txt
  echo
  echo "## dx log: what it did for each edit"
  grep -E "Hotreloading|Hot-patching|Build failed|Build completed" /tmp/dx-session/dx-serve.log |
    sed 's/\x1b\[[0-9;]*m//g' | cut -c1-110
} > "$out"
wc -l "$out"
