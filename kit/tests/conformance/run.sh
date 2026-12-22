#!/usr/bin/env bash
# The conformance suite in one command (Linux, inside the build machine): builds the demo's
# production bundle, starts a headless session at scale 1, runs tests/conformance/run.py with
# any arguments given, and stops the session.
#   tests/conformance/run.sh [--only GROUP,...]
# The groups are the keys of TESTS at the end of run.py; without --only, all of them run
# (`accessibility` runs inside `assistive`; `single`, the single-context variant, since T042:
# it is the check of the renderer patch that variant needs).
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
export DO_NOT_TRACK=1
# The fonts in use head the log, so two machines' runs compare at a glance; none, no run.
node packages/cli/node/fonts.mjs check "the conformance suite"
node packages/cli/node/fonts.mjs describe
(cd apps/demo && timeout 120 node ../../packages/cli/node/cli.mjs build)
# Our scrolling physics headless, for the scroll-replay check. KIT_SCROLL_TRACE names one built
# elsewhere (CI builds it once and hands it to this job), and then nothing is compiled here.
if [ -z "${KIT_SCROLL_TRACE:-}" ]; then
  # kit-node-host named beside it: the module's features, so the crates it built are reused (T418).
  cargo build --release -q -p kit-node-host -p kit-backend-rune --example scroll_trace
  export KIT_SCROLL_TRACE=${CARGO_TARGET_DIR:-$root/target}/release/examples/scroll_trace
fi
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
# The first-frame check alone switches through every entry of the components and prototypes
# (about three minutes).
timeout 900 python3 tests/conformance/run.py "$@"
