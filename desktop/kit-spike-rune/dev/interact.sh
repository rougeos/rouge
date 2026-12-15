#!/usr/bin/env bash
# Run inside the Linux machine: dev/interact.py in a fresh session at scale 1.5, for each painter mode.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
for m in ${*:-cpu vk}; do
  eval "$("$here/dev/session.sh" start 1.5)"
  timeout 120 python3 "$here/dev/interact.py" "$m" || echo "interact $m failed"
  "$here/dev/session.sh" stop
done
