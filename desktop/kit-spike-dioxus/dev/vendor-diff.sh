#!/usr/bin/env bash
# Show how far the vendored crates are from upstream at the pinned Blitz rev.
# Needs the git checkout cargo made (run a build first).
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
up=$(ls -d "$HOME"/.cargo/git/checkouts/blitz-*/0b16c29 | head -1)/packages
for f in $(cd "$here/vendor" && find . -name '*.rs' | sort); do
  if [ -f "$up/$f" ]; then
    n=$(diff "$up/$f" "$here/vendor/$f" | grep -c '^[<>]' || true)
    if [ "$n" != 0 ]; then echo "$f: $n changed lines"; fi
  else
    echo "$f: new file ($(wc -l < "$here/vendor/$f") lines)"
  fi
done
