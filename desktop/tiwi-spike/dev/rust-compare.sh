#!/usr/bin/env bash
# Run inside the Linux machine after dev/rust-setup.sh: render the Rune demo headless with the
# builder-chain originals and with the styled! rewrite (DEMO_STYLED=1), for the scenes that show
# the task row and the button, light and dark, plus a hover script; compare pixels and the element
# tree. Output: results/rust-render/ (PNGs of differences only) and results/rust-render.json.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
bin=${DEMO_BIN:-$HOME/tiwi-spike/rust/target/release/rune-demo}
shots=${SHOTS:-$HOME/tiwi-spike/rust/shots}
rm -rf "$shots" && mkdir -p "$shots"
cd "$shots"
for sc in tasks basics; do
  for th in light dark; do
    for mode in builder styled; do
      rm -f h.db*
      if [ $mode = styled ]; then export DEMO_STYLED=1; else unset DEMO_STYLED; fi
      DEMO_DB=h.db timeout 120 "$bin" --scene $sc --theme $th --snap "$sc-$th-$mode.png" --settle --size 1000x760 >/dev/null 2>&1
      rm -f h.db*
      DEMO_DB=h.db timeout 120 "$bin" --scene $sc --theme $th --tree "$sc-$th-$mode.json" --settle --size 1000x760 >/dev/null 2>&1
    done
  done
done
unset DEMO_STYLED
rm -f h.db*
python3 -I "$here/dev/rust_compare.py" "$shots" "$here/results"
