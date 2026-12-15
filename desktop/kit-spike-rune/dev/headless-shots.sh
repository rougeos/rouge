#!/usr/bin/env bash
# Run inside the Linux machine: render each demo scene headless (no display server) with Rune's
# own tooling, and dump the element tree of the tasks scene. Output: results/headless/.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
bin=${DEMO_BIN:-$HOME/rune-spike/target/release/rune-demo}
out=$here/results/headless
work=$(mktemp -d -p "$HOME/rune-spike" shots.XXXX)
mkdir -p "$out"
cd "$work"
for sc in basics tasks big text visual; do
  rm -f h.db*
  /usr/bin/time -f "$sc: %e s wall, %U s user, %M KB max RSS" env DEMO_DB=h.db timeout 120 "$bin" --scene "$sc" --snap "$out/$sc.png" --settle --size 1000x760 2>&1 | grep -v "^rune: animating" || true
done
rm -f h.db*
DEMO_DB=h.db timeout 120 "$bin" --scene tasks --tree "$out/tasks-tree.json" --settle --size 1000x760 >/dev/null 2>&1 || true
rm -rf "$work"
