#!/usr/bin/env bash
# Trial only (T1123): does this Mac's GPU draw the held frames? Pictures into the job's logs.
cd "$(dirname "$0")/../.."
RUNE_CPU_FIRST=off node packages/canvas/node/cli.mjs snapshot apps/prototypes/windows --only Held --out "$KIT_CI_LOGS/held" >"$KIT_CI_LOGS/held.log" 2>&1
code=$?
tail -12 "$KIT_CI_LOGS/held.log"; echo "held-frames: exit $code"
exit $code
