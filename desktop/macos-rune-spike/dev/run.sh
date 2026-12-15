#!/usr/bin/env bash
# Builds the demo if needed and launches it. Everything (toolchain, crates, Rune's sources,
# build output, the demo's database) stays under the main checkout's build/macos-rune/.
#
#   dev/run.sh                 Rune-drawn fields; the Text and Controls tabs also show AppKit twins
#   dev/run.sh native          task list title, notes and new-task fields hosted as AppKit fields
#   dev/run.sh rune            no AppKit views at all (Rune's own fields and controls only)
#   dev/run.sh controls        opens on the Controls tab (NSSwitch, NSSlider, NSButton, NSPopUpButton)
#   dev/run.sh many [N]        N hosted fields on one screen (default 200)
#   dev/run.sh a11y            in-process self-test and accessibility dumps to results/selftest/
#   dev/run.sh a11y-external   dumps the running demo's tree through the system AX API
#                              (needs the terminal to have Accessibility permission already)
#   dev/run.sh react [bun]     the React + Tailwind demo (spike/react-rune), production bundle, on Node
#                              (or Bun); the first run builds the addon and installs npm packages
#   dev/run.sh react-dev       the same in Vite dev mode: edit its app/src/*.tsx and see Fast Refresh
#   dev/run.sh scroll-rune     1,000-row list and a nested list, Rune as shipped (AppKit momentum, hard ends)
#   dev/run.sh scroll-bounce   the same with Rune's own rubber-band and momentum (trackpad_momentum(true))
#   dev/run.sh scroll-appkit   the same content in a plain AppKit NSScrollView, the reference feel
set -euo pipefail
source "$(dirname "$0")/env.sh"
mode="${1:-}"
case "$mode" in
  react|react-dev)
    "$SPIKE_DIR/react/setup.sh"
    mkdir -p "$SPIKE_BUILD/run/react"
    cd "$SPIKE_BUILD/run/react"
    export DEMO_DB="${DEMO_DB:-demo.db}" DO_NOT_TRACK=1 RR_TITLE="React on Rune"
    rt="${2:-node}"
    if [ "$mode" = react ]; then
      exec "$rt" "$REACT_DIR/dev/launch.mjs" --bundle "$REACT_DIR/dist/app.mjs"
    else
      echo "Dev mode: edit $REACT_DIR/app/src/*.tsx; changes appear in the window."
      exec "$rt" "$REACT_DIR/dev/launch.mjs" --dev "$REACT_DIR/app/src/main.tsx"
    fi ;;
esac
bin="$CARGO_TARGET_DIR/release/rune-demo"
[ -x "$bin" ] && [ -x "$CARGO_TARGET_DIR/release/axref" ] || "$SPIKE_DIR/dev/build.sh"
mkdir -p "$SPIKE_BUILD/run"
cd "$SPIKE_BUILD/run"
export DEMO_DB="${DEMO_DB:-demo.db}"
case "$mode" in
  "")        exec "$bin" ;;
  native)    DEMO_NATIVE_TASKS=1 DEMO_TAB=tasks exec "$bin" ;;
  rune)      DEMO_NATIVE=0 exec "$bin" ;;
  controls)  DEMO_TAB=controls exec "$bin" ;;
  scroll-rune)   DEMO_TAB=scroll DEMO_NATIVE=0 exec "$bin" ;;
  scroll-bounce) DEMO_TAB=scroll DEMO_NATIVE=0 DEMO_BOUNCE=1 exec "$bin" ;;
  scroll-appkit) exec "$CARGO_TARGET_DIR/release/axref" --scroll ;;
  many)      DEMO_FIELDS="${2:-200}" DEMO_TAB=many exec "$bin" ;;
  a11y)      exec "$SPIKE_DIR/dev/selftest.sh" ;;
  a11y-external) exec "$SPIKE_DIR/dev/ax-external.sh" ;;
  *) echo "unknown mode: $mode (see the comment at the top of this script)" >&2; exit 2 ;;
esac
