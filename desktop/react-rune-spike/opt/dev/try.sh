#!/usr/bin/env bash
# Run inside the machine from ~/rr-opt: start a variant's command in its own sway session for a
# few seconds and print the end of its stderr (does it reach React's first frame?).
#   opt/dev/try.sh SECONDS CMD...
set -uo pipefail
secs=$1; shift
export SESS_STATE=$PWD/sess-try RUNE_CPU_FIRST=only RR_MARKS=1 DEMO_DB=$PWD/run/try.db DEMO_TAB=${DEMO_TAB:-basics}
eval "$(dev/session.sh start 1)"
mkdir -p run
timeout "$secs" "$@" > run/try.out 2> run/try.err
echo "exit $?"
dev/session.sh stop >/dev/null 2>&1
tail -c 2500 run/try.err
