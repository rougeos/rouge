#!/usr/bin/env bash
# The components' snapshot check (Linux, inside the build machine): renders every entry of the
# component library, and of the prototypes and apps built from it (apps/prototypes, tools/tasks), in light and dark at
# scale 1 (an external display) and at scale 2 (a Retina screen), fails if an entry fails to
# render, then runs the alignment and ring checks (test/checks.mjs) and, when a resvg binary is
# given, the icon comparison against resvg, on each. The prototypes are drawn at scale 2 only
# (T418): they are designs, made and judged on a Retina screen, built from the components that
# are drawn and checked at both scales here, and their scale 1 pictures took 2 of the job's
# minutes, the job that most often ended a run last.
#   packages/components/test/snapshots.sh [out folder] [resvg binary]
# The pictures go to <out folder>/scale-1 and <out folder>/scale-2, the prototypes' to
# <out folder>/prototypes/scale-2, the Tasks app's to <out folder>/tasks/scale-1 and scale-2, the
# locked screen's to <out folder>/lock/scale-2.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
out=${1:-$kit/tests/results/components}
cd "$kit"
# Every step runs, whatever the one before it said, and the script fails at its end: one red line
# hides no other (T2415). Each step has a time limit, and one that does not end within it ends the
# script loudly instead of holding the machine: the checks take seconds, a full snapshot run a few
# minutes. A step that ends with an error and prints no FAIL line (it broke, or an entry did not
# render) gets one here, an entry's with its name.
red=()
limited() {
  local secs=$1 code=0 said
  shift
  said=$(mktemp)
  timeout --kill-after=10 "$secs" "$@" 2>&1 | tee "$said" || code=${PIPESTATUS[0]}
  if [ "$code" = 124 ] || [ "$code" = 137 ]; then
    echo "FAIL snapshots.time-limit: did not end within ${secs} s: $*; the steps after it were not run"
    exit 1
  fi
  if [ "$code" != 0 ]; then
    red+=("$*")
    # (An entry that did not render is named.)
    grep -q '^FAIL ' "$said" || sed -n 's/^\[snapshot\] FAIL /FAIL snapshots.entry: /p' "$said" | grep . || echo "FAIL snapshots.step: ended with $code and no FAIL line of its own: $*"
  fi
  rm -f "$said"
}
for scale in 1 2; do
  limited 900 node packages/canvas/node/cli.mjs snapshot packages/components --out "$out/scale-$scale" --scale "$scale"
  limited 120 node packages/components/test/checks.mjs "$out/scale-$scale"
  limited 60 node packages/components/test/window-corner.mjs "$out/scale-$scale" "$scale"
  limited 60 node packages/components/test/toolbar-size.mjs "$out/scale-$scale" "$scale"
  # Every shadow token, in light and dark, against the values before T142.
  limited 60 node packages/components/test/shadows-elevation.mjs "$out/scale-$scale" "$scale"
  # A box that clips its content keeps its own shadow, in every arrangement (T1047).
  limited 60 node packages/components/test/clipped-shadow.mjs "$out/scale-$scale" "$scale"
  # The window shadow against macOS's, measured (T155).
  limited 60 node packages/components/test/shadows-window-macos.mjs "$out/scale-$scale" "$scale"
  # A drawn window has its shadow, outside it only: none under its material (T490).
  limited 60 node packages/components/test/window-shadow.mjs "$out/scale-$scale" "$scale"
  # Every gradient direction against a browser's drawing of the same CSS (T151).
  limited 60 node packages/components/test/gradients.mjs "$out/scale-$scale" "$scale"
  limited 60 node packages/components/test/inline-text.mjs "$out/scale-$scale" "$scale"
  # A name longer than its line breaks between characters and stays clear of what is beside it.
  limited 60 node packages/components/test/long-names.mjs "$out/scale-$scale" "$scale"
  # The ink of a row's icon by tone and by selection, in a table and in a list (T521, T523, T1141).
  limited 60 node packages/components/test/row-icon-ink.mjs "$out/scale-$scale" "$scale"
  # A checked box and radio button are lit, an unchecked one is flat as before, on every surface (T1870).
  limited 60 node packages/components/test/toggle-look.mjs "$out/scale-$scale" "$scale"
  # The field that edits a name in its row: the text stays, the field stays in its cell (T754).
  limited 60 node packages/components/test/table-edit.mjs "$out/scale-$scale" "$scale"
  # The Wi-Fi icon's parts, lit and faint, through Icon and in a list's rows (T676).
  limited 60 node packages/components/test/wifi-icon.mjs "$out/scale-$scale" "$scale"
  # The code view's syntax colors (T148), at scale 2 only (the check's header says why).
  if [ "$scale" = 2 ]; then limited 60 node packages/components/test/code-view.mjs "$out/scale-$scale" "$scale"; fi
  if [ -n "${2:-}" ]; then
    # resvg draws the plain geometry, so ours is drawn without the fit of scale 1 (T041).
    limited 300 env KIT_ICON_FIT=0 node packages/canvas/node/cli.mjs snapshot packages/components --only "Icons against resvg" --out "$out/resvg/scale-$scale" --scale "$scale"
    limited 120 node packages/components/test/icons-vs-resvg.mjs "$out/resvg/scale-$scale" "$2" "$scale"
  fi
  if [ "$scale" = 2 ]; then
    limited 900 node packages/canvas/node/cli.mjs snapshot apps/prototypes --out "$out/prototypes/scale-$scale" --scale "$scale"
    limited 120 node packages/components/test/checks.mjs "$out/prototypes/scale-$scale"
    limited 60 node packages/components/test/window-layout.mjs "$out/prototypes/scale-$scale" "$scale"
    limited 60 node packages/components/test/blur.mjs "$out/prototypes/scale-$scale" "$scale" light
    limited 60 node packages/components/test/blur.mjs "$out/prototypes/scale-$scale" "$scale" dark
    # Buttons and the segmented control on a window's material, against their tokens (T185).
    limited 60 node packages/components/test/material-buttons.mjs "$out/prototypes/scale-$scale" "$scale"
    # The locked screen as its program draws it, against the approved design in the prototypes (T2218).
    # The installer's pages: every control has its words and no sentence is cut off (T2445).
    limited 300 node packages/canvas/node/cli.mjs snapshot ../desktop/apps/installer --out "$out/installer/scale-$scale" --scale "$scale"
    limited 120 node packages/components/test/checks.mjs "$out/installer/scale-$scale"
    limited 60 node ../desktop/apps/installer/test/pictures.mjs "$out/installer/scale-$scale" "$scale"
    limited 300 node packages/canvas/node/cli.mjs snapshot ../desktop/apps/lock --out "$out/lock/scale-$scale" --scale "$scale"
    limited 120 node packages/components/test/checks.mjs "$out/lock/scale-$scale"
    limited 120 node ../desktop/apps/lock/test/pictures.mjs "$out/lock/scale-$scale" "$out/prototypes/scale-$scale" "$scale"
  fi
  limited 900 node packages/canvas/node/cli.mjs snapshot ../tools/tasks --out "$out/tasks/scale-$scale" --scale "$scale"
  limited 120 node packages/components/test/checks.mjs "$out/tasks/scale-$scale"
  limited 60 node ../tools/tasks/test/layout.mjs "$out/tasks/scale-$scale"
  # The code examples' pages (apps/canvas/examples, T148): every page renders in light and dark.
  limited 900 node packages/canvas/node/cli.mjs snapshot apps/canvas/examples --out "$out/examples/scale-$scale" --scale "$scale"
done
# Icons lie on whole pixels at scale 1 and are drawn as they are at any other (docs/icons-at-1x.md):
# the same entry with the fit and without.
for scale in 1 1.25 2; do
  drawn=$out/icon-fit/scale-$scale
  limited 300 node packages/canvas/node/cli.mjs snapshot packages/components --only "Icons at whole pixels" --out "$drawn" --scale "$scale"
  limited 300 env KIT_ICON_FIT=0 node packages/canvas/node/cli.mjs snapshot packages/components --only "Icons at whole pixels" --out "$drawn-plain" --scale "$scale"
  limited 60 node packages/components/test/icon-fit.mjs "$drawn" "$drawn-plain" "$scale"
done
# A blur follows what scrolls under it, in the frame of the scroll (a headless canvas of its own).
limited 300 node packages/components/test/blur-scroll.mjs "$out/blur-scroll"
# The lines along a window's edge keep their width round its continuous corner, at scale 1, 2 and 3
# (T168; a headless canvas of its own).
limited 300 node packages/components/test/window-edge.mjs "$out/window-edge"
# The canvas's display scale pictures are drawn one picture pixel on one device pixel at scale 2,
# byte for byte (T289; apps/canvas/test/display-scale.mjs).
limited 300 node packages/canvas/node/cli.mjs snapshot apps/canvas --only "Lab/Display scale/*" --out "$out/display-scale" --scale 2
limited 60 node apps/canvas/test/display-scale.mjs "$out/display-scale"
# The bar's black pills keep their longer end and today's pill its own, and the liquid scene's pill
# is the element's at the hand-over, at scale 1 and 2 (T347; test/pill-ends.mjs). At scale 2 the
# stills are the prototypes' pictures above. The same start draws the entry "Small blurs, at rest":
# a blur of half a point and less is drawn that small (T1791; apps/canvas/test/small-blurs.mjs).
for scale in 1 2; do
  limited 300 node packages/canvas/node/cli.mjs snapshot apps/canvas --only "Foundations/Shapes/Pill ends (compare),Foundations/Motion/Small blurs*" --out "$out/pill-ends/scale-$scale" --scale "$scale"
  limited 60 node apps/canvas/test/small-blurs.mjs "$out/pill-ends/scale-$scale" "$scale"
  stills=$out/prototypes/scale-$scale
  if [ "$scale" = 1 ]; then
    stills=$out/pill-ends/stills-1
    limited 300 node packages/canvas/node/cli.mjs snapshot apps/prototypes --only "Prototypes/Desktop/*the motion in stills (compare)" --out "$stills" --scale 1
  fi
  limited 60 node packages/components/test/pill-ends.mjs "$out/pill-ends/scale-$scale" "$scale" "$stills"
done
if [ "${#red[@]}" -gt 0 ]; then
  echo "snapshots.sh: ${#red[@]} of its steps are red:"
  printf '  %s\n' "${red[@]}"
  exit 1
fi
