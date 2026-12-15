#!/usr/bin/env bash
# Debug aid: start a dev mode for a few seconds and print its stderr. Inside a session.
#   opt/renderers/dev-smoke.sh preact|solid [SECONDS]
set -uo pipefail
mkdir -p run
entry=app/src/main.tsx; [ "$1" = solid ] && entry=opt/renderers/solid/main.tsx
RR_RENDERER=$1 DEMO_DB=run/dev-smoke.db timeout "${2:-12}" node opt/renderers/launch-dev.mjs --dev "$entry" -- --inspect-socket run/dev-smoke.sock 2>run/dev-smoke.err >/dev/null
tail -c 4000 run/dev-smoke.err
