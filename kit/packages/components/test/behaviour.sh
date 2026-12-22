#!/usr/bin/env bash
# The components' behaviour and accessibility tests (Linux, inside the build machine): builds the
# test apps, starts a headless session at scale 1, runs its parts in that session, stops the
# session. The exit status is the number of failures.
#
#   packages/components/test/behaviour.sh                    # every part
#   packages/components/test/behaviour.sh --only lists,blur  # the parts named (or KIT_ONLY=lists,blur)
#   packages/components/test/behaviour.sh --list             # the parts, in the order they run
#
# The parts are the unit CI splits the suite by (tests/ci/behaviour-shards): a part that is not
# listed here does not run in CI, so a new check goes in a part, or in a new part added here.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
# test/behaviour.py's own parts (main, menus, desktop, tables), then the other files.
parts=(main menus desktop tables prototypes settled prototypes-settled lists caret switch fade canvas-pan
  canvas-reload windows inline-text table-columns shell shell-feed images pictures painter animated-number cross-fade dialogs motion-set prototype-windows shape truncate-fade edge-fade spelling shell-appearance patches blur min-size focus-at-start assistive session-start
  fallback-fonts template scroll-points flick drawn-on word-breaks gpu-pictures pseudo-entries start-failures live-query window-size closing back-to-back held-typing held-drag held-scroll)
only=${KIT_ONLY:-}
while [ $# -gt 0 ]; do
  case $1 in
  --only) only=${2:?--only names parts, comma-separated}; shift 2 ;;
  --only=*) only=${1#--only=}; shift ;;
  --list) printf '%s\n' "${parts[@]}"; exit 0 ;;
  *) echo "usage: $0 [--only PART,...] | --list" >&2; exit 2 ;;
  esac
done
for p in ${only//,/ }; do
  [[ " ${parts[*]} " == *" $p "* ]] || { echo "behaviour.sh: no part named $p (--list)" >&2; exit 2; }
done
export KIT_ONLY=$only
want() { [ -z "$only" ] || [[ ",$only," == *",$1,"* ]]; }

node "$kit/packages/cli/node/fonts.mjs" check "the behaviour tests"
cd "$kit/packages/components/test/app"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css app.css --out dist/app.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry menus.tsx --css app.css --out dist/menus.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry desktop.tsx --css app.css --out dist/desktop.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry tables.tsx --css app.css --out dist/tables.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry focusring.tsx --css app.css --out dist/focusring.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry lists.tsx --css app.css --out dist/lists.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry flick.tsx --css app.css --out dist/flick.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry caret.tsx --css app.css --out dist/caret.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry selection.tsx --css app.css --out dist/selection.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry fade.tsx --css app.css --out dist/fade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry inlineText.tsx --css app.css --out dist/inlineText.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry truncateFade.tsx --css app.css --out dist/truncateFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry edgeFade.tsx --css app.css --out dist/edgeFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry shell.tsx --css app.css --out dist/shell.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry shellAppearance.tsx --css app.css --out dist/shellAppearance.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry feedProbe.tsx --css app.css --out dist/feedProbe.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry painterProbe.tsx --css app.css --out dist/painterProbe.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry focusAtStart.tsx --css app.css --out dist/focusAtStart.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry images.tsx --css app.css --out dist/images.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry closing.tsx --css app.css --out dist/closing.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry pictures.tsx --css app.css --out dist/pictures.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry picturesBench.tsx --css app.css --out dist/picturesBench.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry painter.tsx --css app.css --out dist/painter.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry appWindow.tsx --css app.css --out dist/appWindow.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry animatedNumber.tsx --css app.css --out dist/animatedNumber.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry crossFade.tsx --css app.css --out dist/crossFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry dialogs.tsx --css app.css --out dist/dialogs.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry spelling.tsx --css app.css --out dist/spelling.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry fallbackFonts.tsx --css app.css --out dist/fallbackFonts.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry wordBreaks.tsx --css app.css --out dist/wordBreaks.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry backToBack.tsx --css app.css --out dist/backToBack.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry heldScroll.tsx --css app.css --out dist/heldScroll.mjs
# The Tasks app, for the typing part (held-typing).
if want held-typing; then (cd "$kit/apps/tasks" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); fi
(cd "$kit/packages/live-query/test/app" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry oneRender.tsx --css "$kit/packages/components/test/app/app.css" --out dist/oneRender.mjs)
(cd "$kit/apps/shell-background" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
(cd "$kit/apps/shell-painter" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
(cd "$kit/apps/dev-strip" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
"$kit/apps/prototypes/test/behaviour.sh" --build-only
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
failed=0
# Every part runs through `part`. A script that stops on an error (an exception, a timeout) prints
# no line for the checks it did not reach, and its exit status alone did not say so: a part that
# died after 397 PASS lines read as 397 PASS and 0 FAIL (T440). When a script exits with a failing
# status and either printed no FAIL line, was stopped by `timeout`, or printed a traceback, `part`
# adds a FAIL line of its own that names the script, the error, the script's line it was on, and
# the last check it printed: the checks after that one were not run.
part() {
  local out code=0
  out=$(mktemp)
  "$@" 2>&1 | tee "$out" || code=${PIPESTATUS[0]}
  if [ "$code" -ne 0 ] && { [ "$code" -ge 124 ] || ! grep -q '^FAIL' "$out" || grep -q '^Traceback (most recent call last)' "$out"; }; then
    local script last error at
    script=$(printf '%s\n' "$@" | grep -E '\.(py|mjs|sh)$' | head -1)
    last=$(grep -E '^(PASS|FAIL|KNOWN|FIXED|UNJUDGED) [^:]+:' "$out" | tail -1 | sed -E 's/^[A-Z]+ ([^:]+):.*/\1/')
    error=$(grep -E '^[A-Za-z_][A-Za-z0-9_.]*(Error|Exception|Interrupt)\b' "$out" | tail -1 | cut -c1-200)
    at=$(grep -E "^ +File \"[^\"]*/${script##*/}\", line [0-9]+, in " "$out" | tail -1 | sed -E 's/.*\/([^/"]+)", line ([0-9]+), in (.*)/\1:\2 in \3/')
    [ "$code" -eq 124 ] && error="stopped by its timeout"
    echo "FAIL stopped.${script:-$1}: exit $code after ${last:-its start}${at:+, at $at}: ${error:-no error printed}; the checks after that were not run"
  fi
  rm -f "$out"
  return "$code"
}
if want main || want menus || want desktop || want tables; then
  # A guard against a hang, not a budget: main, menus and tables in one process take about 295 s
  # on a runner (measured 2026-12-18), and all four about 375 s on a slower machine.
  part timeout 900 python3 packages/components/test/behaviour.py || failed=$((failed + $?))
fi
if want prototypes; then part timeout 300 python3 apps/prototypes/test/behaviour.py || failed=$((failed + $?)); fi
# No frame between an action and its settled picture (D70): the popups, then the prototypes.
if want settled; then part timeout 300 python3 packages/components/test/settled.py || failed=$((failed + $?)); fi
if want prototypes-settled; then part timeout 300 python3 apps/prototypes/test/settled.py || failed=$((failed + $?)); fi
# Every kind of list lands an added, removed or moved row in one frame, at rest and gliding (T044).
if want lists; then part timeout 600 python3 packages/components/test/lists.py || failed=$((failed + $?)); fi
if want caret; then part timeout 300 python3 packages/components/test/caret_height.py || failed=$((failed + $?)); fi
# A text area's selection over several lines: one shape, out to the text's edges (T207).
if want caret; then part timeout 300 python3 packages/components/test/selection_shape.py || failed=$((failed + $?)); fi
# The switch's thumb on its curve, both ways, frame by frame (T147).
if want switch; then part timeout 300 python3 packages/components/test/switch_curve.py || failed=$((failed + $?)); fi
# The scroll fade's length against the scroll position, its ends, and the keyboard's reveal (T149).
if want fade; then part timeout 300 python3 packages/components/test/fade.py || failed=$((failed + $?)); fi
# The code example pages move under two fingers from anywhere on them, in the owner's window
# size; a long line still scrolls inside its code view (T159).
if want canvas-pan; then part timeout 300 python3 apps/canvas/test/pan.py || failed=$((failed + $?)); fi
# The canvas in dev mode keeps its tree through every kind of hot reload: a component, the
# barrel with it, an entry file added and deleted, overlapping saves, a program reload, the
# renderer, many files at once (T278; a dev-mode canvas of its own).
if want canvas-reload; then part timeout 600 python3 apps/canvas/test/reload.py || failed=$((failed + $?)); fi
# The window animations' page opens, closes, holds the expected geometry, turns back without a
# jump, and only fades with reduced motion (T146; a headless canvas of its own).
if want windows; then part timeout 300 node apps/prototypes/test/window-motion.mjs "$kit/tests/results/window-motion" || failed=$((failed + $?)); fi
# The standard motion's page: each motion of each candidate set ends exactly at rest, and those
# proposed without bounce never pass their target, read frame by frame (T291; a headless canvas).
if want motion-set; then part timeout 300 node apps/canvas/test/motion-set.mjs || failed=$((failed + $?)); fi
# Runs inside a text: links pressed and focused with real input, the accessibility tree, a refused
# run's warning (T169).
if want inline-text; then part timeout 300 python3 packages/components/test/inline_text.py || failed=$((failed + $?)); fi
# Fade truncation: the fade where a one-line text is cut, none where it fits, its side for a
# Hebrew title, over an opaque and a translucent ground, light and dark; the whole string as
# the accessible name (T315).
if want truncate-fade; then part timeout 300 python3 packages/components/test/truncate_fade.py || failed=$((failed + $?)); fi
if want edge-fade; then part timeout 300 python3 packages/components/test/edge_fade.py || failed=$((failed + $?)); fi
# A table's pressed header and its resizable columns, with real pointer input (T191).
if want table-columns; then part timeout 300 python3 packages/components/test/table_columns.py || failed=$((failed + $?)); fi
# Shell surfaces: a background, a bar that reserves its height, an overlay presses go through, a
# panel that holds the keyboard while shown, the window's app id (T242).
if want shell; then part timeout 300 python3 packages/components/test/shell.py || failed=$((failed + $?)); fi
# What a piece holds and hands its children: no child of a piece holds its display connection or
# the compositor's feed, or the variables naming them; the piece holds both close-on-exec; only a
# piece that declares readsShellFeed gets the feed's number (T431).
if want shell-feed; then part timeout 300 python3 packages/components/test/shell_feed.py || failed=$((failed + $?)); fi
# The system's appearance on a shell surface beside a window: light, dark, a change while shown, an
# answer after the show, no answer, under a stand-in Settings portal (T330).
if want shell-appearance; then part timeout 300 python3 packages/components/test/shell_appearance.py || failed=$((failed + $?)); fi
# A window's smallest size: a window asking for less than kit's default opens as asked and is not
# made smaller; one asking for more stops at the default; a declared minSize holds (T350).
if want min-size; then part timeout 300 python3 packages/components/test/window_min_size.py || failed=$((failed + $?)); fi
# A field that asks for the focus at start has it once its window is active, in the first frame
# or mounted later, under sway and under our compositor (UNJUDGED without its binary) (T353).
if want focus-at-start; then part timeout 480 python3 packages/components/test/focus_at_start.py || failed=$((failed + $?)); fi
if want assistive; then part timeout 300 python3 packages/components/test/assistive.py || failed=$((failed + $?)); fi
# Text in a script no loaded font covers draws in its fallback font from its first frame, in fresh
# starts held to two loaded cores; UNJUDGED without a Hebrew and an Arabic font (T356).
if want fallback-fonts; then part timeout 400 python3 packages/components/test/fallback_fonts.py || failed=$((failed + $?)); fi
# Every canvas entry of the library and of the Tasks app in the pseudo-language: no word the library
# writes by itself is left in English (T170).
if want pseudo-entries; then part timeout 900 python3 packages/components/test/pseudo_entries.py || failed=$((failed + $?)); fi
# Image elements: the fits, an alignment, a missing file, bytes, one decode for one source (T252).
if want images; then part timeout 300 python3 packages/components/test/images.py || failed=$((failed + $?)); fi
# Off-screen pictures: pixels of two trees at two scales, too large, busy; which of the window
# frame's pieces the CPU painter draws (T258).
if want pictures; then part timeout 300 python3 packages/components/test/pictures.py || failed=$((failed + $?)); fi
# The desktop's painter against our compositor, at scale 1 and 2: pieces read back, refusals on
# our side, sets (T258). UNJUDGED without the compositor's binary, FAIL on main.
if want painter; then part timeout 300 python3 packages/components/test/painter.py || failed=$((failed + $?)); fi
# An app's window shape against our compositor, at scale 1 and 2: the region, the controls and
# the radius declared, a stopped app moved by its region, the probe's bound (T258). UNJUDGED
# without the compositor's binary, FAIL on main.
if want shape; then part timeout 300 python3 packages/components/test/shape.py || failed=$((failed + $?)); fi
# A finger scroll under our compositor, at scale 1 and 2, moves a list by exactly the points the
# compositor sent, and a wheel click by the renderer's line (T369). UNJUDGED without the
# compositor's binary, FAIL on main.
if want scroll-points; then part timeout 300 python3 packages/components/test/scroll_points.py || failed=$((failed + $?)); fi
# A window takes the size it is asked, on sway and on our compositor, and a size below its minimum
# is given the minimum and said in its log (T410).
if want window-size; then part timeout 180 python3 packages/components/test/window_size.py || failed=$((failed + $?)); fi
# The app's last moment as its process ends: a write held in onClosing is on disk after a close
# and after SIGTERM, SIGINT or SIGHUP; a handler that never returns is ended at the bound (T432).
if want closing; then part timeout 180 python3 packages/components/test/closing.py || failed=$((failed + $?)); fi
# A flick under our compositor goes as far when the app reads its movements late (a frame's worth
# together, or all at once after the lift) as when it reads them at once (T404). UNJUDGED without
# the compositor's binary, FAIL on main.
if want flick; then part timeout 300 python3 packages/components/test/flick.py || failed=$((failed + $?)); fi
# What draws a window, as the inspect reports it and the log says: the GPU (lavapipe here) when it
# is asked for from the first frame, the CPU on the software painter (T042).
if want drawn-on; then part timeout 300 python3 packages/components/test/drawn_on.py || failed=$((failed + $?)); fi
# A double-click on a Japanese word selects the word the system's dictionaries (ICU) find, not one
# ideograph (T042). UNJUDGED without libicuuc. Its failing form is argued, not seen (word_breaks.py).
if want word-breaks; then part timeout 300 python3 packages/components/test/word_breaks.py || failed=$((failed + $?)); fi
# A few screens drawn by the GPU painter (lavapipe here) against the CPU painter, which nearly
# every other check uses (T042).
if want gpu-pictures; then part timeout 300 python3 packages/components/test/gpu_pictures.py || failed=$((failed + $?)); fi
# The session's first windows against our compositor, pixman and gles: the painter and the
# development strip from a pieces folder, under NOTIFY_SOCKET; a window opened at READY=1 lies
# above the strip (T351). UNJUDGED without the compositor's binary, FAIL on main.
if want session-start; then part timeout 300 python3 packages/components/test/session_start.py || failed=$((failed + $?)); fi
# The animated number: rolls up and down, clipped to its line, settled as drawn from nothing, steady
# width, bursts that leave nothing behind, reduced motion (T283).
if want animated-number; then part timeout 300 python3 packages/components/test/animated_number.py || failed=$((failed + $?)); fi
# The blur cross-fade: in place, the box's size on a spring or at once, alignment, streams that end
# on the latest and leave nothing behind, the name, reduced motion (T318).
if want cross-fade; then part timeout 300 python3 packages/components/test/cross_fade.py || failed=$((failed + $?)); fi
# A dialog's controls are large and its title one line; a popover's and the window's controls are
# regular; a size written out wins (T286).
if want dialogs; then part timeout 300 python3 packages/components/test/dialogs.py || failed=$((failed + $?)); fi
# The Files and Messages prototypes as windows of their own: started as they ship, made their
# minimum size, a middle size and full screen, re-laid out without a fault (T304).
if want prototype-windows; then part timeout 300 python3 apps/prototypes/test/windows.py || failed=$((failed + $?)); fi
# The template app, then an app made from it by kit-react create, built by its own npm run build,
# started as it ships and driven: it opens, adds notes and removes one (T244).
if want template; then part timeout 600 bash packages/cli/test/template.sh || failed=$((failed + $?)); fi
# A start that cannot load its app (a missing or unreadable bundle, one that throws while loading,
# in a built app and in dev mode) ends within a second with the path and a failing code (T384).
if want start-failures; then part timeout 300 python3 packages/cli/test/start_failures.py || failed=$((failed + $?)); fi
# Spell checking: a prose field marks a misspelled word and only it; a password, a search field,
# a token field and a field turned off mark none; turned off and on again (T317).
if want spelling; then part timeout 300 python3 packages/components/test/spelling.py || failed=$((failed + $?)); fi
# Checks that exist only to prove a patch we carry on the renderer that nothing else sees: a
# frame's presentation confirmed by the compositor (T042; patches/rune/README.md, "What proves
# each patch").
if want patches; then part timeout 300 python3 packages/components/test/patches.py || failed=$((failed + $?)); fi
# One click that writes two rows in one transaction is drawn whole in the next frame, by every
# live query that reads them, with one render each (T396; the live-query package's own check).
if want live-query; then part timeout 300 python3 packages/live-query/test/one_render.py || failed=$((failed + $?)); fi
# Two presses back to back, the first enabling the second's control: by the inspect interface the
# second lands (T440); with real pointer and keyboard input it is lost before the app's answer,
# KNOWN until T444.
if want back-to-back; then part timeout 300 python3 packages/components/test/back_to_back.py || failed=$((failed + $?)); fi
# Typing at 15 keys a second under strict order (T444): how long each key would be held, in the
# Tasks app's answer field (none may be) and in a field whose change handler takes 30 ms, idle and
# with every core busy.
if want held-typing; then part timeout 300 python3 packages/components/test/held_typing.py || failed=$((failed + $?)); fi
if want held-drag; then part timeout 300 python3 packages/components/test/held_drag.py || failed=$((failed + $?)); fi
# A click held behind a slow answer, then a flick at once: the click lands on the row it was made
# on, and the flick glides as far as an unheld one (T444).
if want held-scroll; then part timeout 300 python3 packages/components/test/held_scroll.py || failed=$((failed + $?)); fi
# A window that loses focus with the pointer resting over it still scrolls, and cancels a held
# press (T071). Last: it takes the session's keyboard away and gives it back.
if want blur; then part timeout 300 python3 packages/components/test/blur.py || failed=$((failed + $?)); fi
exit "$failed"
