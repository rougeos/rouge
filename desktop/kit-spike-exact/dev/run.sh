#!/usr/bin/env bash
# Launch an Exact Linux binary in the headless session (dev/session.sh), in the background.
#
#   dev/run.sh APP [VAR=value ...]   APP is demo, min or tasks (its built binary under the app's
#                                    .exact target); extra variables go into its environment
#   dev/run.sh stop                  stop every app started here
#
# Logs go to /tmp/exact-session/APP.log. Apps live in ~/exact-spike/apps/APP in the machine.
set -euo pipefail
. /tmp/exact-session/env
RT=/tmp/exact-session
if [ "${1:-}" = stop ]; then
  [ -f "$RT/apps.pids" ] && while read -r p; do kill "$p" 2>/dev/null || true; done < "$RT/apps.pids"
  rm -f "$RT/apps.pids"; exit 0
fi
app=$1; shift
bin=$(cat "$HOME/exact-spike/apps/$app/.bin")
# RUN_PREFIX (for example "taskset -c 3") goes before the binary.
env EXACT_FEEDBACK=0 "$@" setsid ${RUN_PREFIX:-} "$bin" > "$RT/$app.log" 2>&1 < /dev/null &
echo $! >> "$RT/apps.pids"
echo "$app pid $!"
