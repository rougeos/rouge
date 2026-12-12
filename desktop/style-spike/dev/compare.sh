#!/usr/bin/env bash
# Point 1 evidence (inside the machine, session up, from the build workspace):
# - the demo on Blitz with the Tailwind CLI's stylesheet (full screen and states);
# - the app's DOM dumped and rendered in headless Chromium with both stylesheets.
# OUT holds encre-demo.css and tw-demo.css.
#   dev/compare.sh OUT RESULTS
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=$1 res=$2
bash "$here/run.sh" --css "$out/tw-demo.css"
. /tmp/dx-session/env
grim "$res/blitz-tailwind-light.png"
bash "$here/states.sh" blitz-tailwind "$res"
bin=$(ls -t "$CARGO_TARGET_DIR"/dx/*/rouge-style-demo/debug/linux/app/rouge-style-demo* | head -1)
"$bin" --dump-html > "$out/dom-light.html"
"$bin" --dump-html --dark > "$out/dom-dark.html"
for c in encre-demo tw-demo; do
  bash "$here/browser-shot.sh" "$out/dom-light.html" "$out/$c.css" "$res/chromium-$c-light.png"
  bash "$here/browser-shot.sh" "$out/dom-dark.html" "$out/$c.css" "$res/chromium-$c-dark.png"
done
