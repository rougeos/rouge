#!/usr/bin/env bash
# Isolate why encre-css's transform utilities do not apply on Blitz. Applies its transform
# chain to #lift without hover (translate-y -40px) in three ways, on Blitz and in Chromium:
#   a: encre-css's chain with its own defaults (unitless 0 for rotate and skew)
#   b: the same chain with the zero angles given units (0deg)
#   c: no variables: translate3d(0, -40px, 0) rotateX(0) ... scale3d(1, 1, 1)
# Runs inside the machine, session up, from the build workspace.
#   dev/transform-test.sh OUT RESULTS
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=$1 res=$2
chain='translate3d(var(--en-translate-x), var(--en-translate-y), var(--en-translate-z)) rotateX(var(--en-rotate-x)) rotateY(var(--en-rotate-y)) rotateZ(var(--en-rotate-z)) skewX(var(--en-skew-x)) skewY(var(--en-skew-y)) scale3d(var(--en-scale-x), var(--en-scale-y), var(--en-scale-z))'
{ cat "$out/encre-demo.css"; echo "#lift { --en-translate-y: -40px; transform: $chain; }"; } > "$out/tt-a.css"
{ cat "$out/encre-demo.css"; echo "#lift { --en-translate-y: -40px; --en-rotate-x: 0deg; --en-rotate-y: 0deg; --en-rotate-z: 0deg; --en-skew-x: 0deg; --en-skew-y: 0deg; transform: $chain; }"; } > "$out/tt-b.css"
{ cat "$out/encre-demo.css"; echo "#lift { transform: translate3d(0, -40px, 0) rotateX(0) rotateY(0) rotateZ(0) skewX(0) skewY(0) scale3d(1, 1, 1); }"; } > "$out/tt-c.css"
. /tmp/dx-session/env
for v in a b c; do
  bash "$here/run.sh" --css "$out/tt-$v.css" > /dev/null
  grim -g "384,560 372x160" "$res/transform-$v-blitz.png"
  bash "$here/browser-shot.sh" "$out/dom-light.html" "$out/tt-$v.css" "$out/tt-$v-chromium-full.png" > /dev/null
done
pkill -f "app/[r]ouge-style-demo-" || true
echo done
