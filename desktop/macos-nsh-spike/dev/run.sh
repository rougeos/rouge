#!/usr/bin/env bash
# Builds the NSH demo if needed and launches it, as an ordinary app (it takes the focus, nothing is
# inserted into it). Everything (the NSH CLI, crates, build output, the demo's database and data
# folder) stays under the main checkout's gitignored build/macos-nsh/.
#
#   dev/run.sh                 the demo, Basics tab (counter, AppKit text field, 10,000-row list)
#   dev/run.sh tasks           the SQLite task list (its new-task field is an AppKit field)
#   dev/run.sh text            right-to-left and left-to-right AppKit fields
#   dev/run.sh controls        heading, switch, checkbox, slider, select, button, password and
#                              multi-line fields, a polite live region, a 30-row scroll view
#   dev/run.sh scroll          a 1,000-row list, and a 50-row list nested in a 40-row list: feel
#                              NSH's momentum and edge bounce by hand
#   dev/run.sh fields [N]      N AppKit text fields on one screen (default 20)
#   dev/run.sh minimal         the minimal app (a label and a button)
#   dev/run.sh a11y            the in-process accessibility self-test, to results/selftest/
#   dev/run.sh a11y-external   dumps every screen through the system AX API, to results/ax-external/
#                              (needs the terminal to have Accessibility permission already; the
#                              window must be on the active Space to be seen)
#   dev/run.sh measure         memory, instances, start-up, idle and fields, to results/measure.jsonl
#
# The scroll reference in plain AppKit is the Rune job's `dev/run.sh scroll-appkit` (branch
# spike/macos-rune, desktop/macos-rune-spike).
set -euo pipefail
. "$(dirname "$0")/env.sh"
mode="${1:-}"
demo="$SPIKE_BUILD/out/nshdemo.app"
minimal="$SPIKE_BUILD/out-minimal/nshmin.app"
case "$mode" in
  a11y) exec "$SPIKE_DIR/dev/selftest.sh" ;;
  a11y-external) exec "$SPIKE_DIR/dev/ax-external.sh" ;;
  measure) exec "$SPIKE_DIR/dev/measure.sh" all --runs 3 ;;
  scroll-trace)
    # The in-process flick trace (dev/axinject/src/scrolltrace.rs), to results/scroll/. It needs
    # the window on screen: on this machine's runs it was not, and the list did not move.
    cd "$SPIKE_BUILD/run"
    HOME="$SPIKE_BUILD/home" APP_DB="$SPIKE_BUILD/run/scroll.db" DEMO_TAB=scroll DEMO_SIZE=700x760 \
    AXI_INACTIVE=1 AXI_OUT="$SPIKE_DIR/results/scroll" AXI_MODE=scroll AXI_DELAY=3 \
    DYLD_INSERT_LIBRARIES="$SPIKE_BUILD/bin/libaxinject.dylib" \
      exec "$SPIKE_BUILD/out/nshdemo.app/Contents/MacOS/nshdemo" ;;
  minimal)
    [ -d "$minimal" ] || "$SPIKE_DIR/dev/build.sh" minimal
    cd "$SPIKE_BUILD/run"
    HOME="$SPIKE_BUILD/home" exec "$minimal/Contents/MacOS/nshmin" ;;
esac
[ -d "$demo" ] || "$SPIKE_DIR/dev/build.sh" demo
cd "$SPIKE_BUILD/run"
# The app's data and log folders are under $HOME (nsh.json), so HOME points inside build/.
export HOME="$SPIKE_BUILD/home" APP_DB="${APP_DB:-$SPIKE_BUILD/run/demo.db}"
exe="$demo/Contents/MacOS/nshdemo"
case "$mode" in
  "")       exec "$exe" ;;
  tasks)    DEMO_TAB=tasks exec "$exe" ;;
  text)     DEMO_TAB=text exec "$exe" ;;
  controls) DEMO_TAB=controls exec "$exe" ;;
  scroll)   DEMO_TAB=scroll exec "$exe" ;;
  fields)   DEMO_TAB=fields DEMO_FIELDS="${2:-20}" exec "$exe" ;;
  *) echo "unknown mode: $mode (see the comment at the top of $0)" >&2; exit 2 ;;
esac
