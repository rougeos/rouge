#!/usr/bin/env bash
# Run a command inside the headless sway session started by desktop/bench/session.sh, with a
# hard timeout. Run inside the machine.
#   tools/run.sh start [W H]       start the session (default 800x600 windows)
#   tools/run.sh stop
#   tools/run.sh [-t SECS] -- CMD  run CMD in the session (default timeout 120 s)
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
bench=$(cd "$here/../bench" && pwd)
export BENCH_STATE=${BENCH_STATE:-/tmp/rgtk-sess}
envf=$BENCH_STATE.env
case "${1:-}" in
start)
  "$bench/session.sh" start "${2:-800}" "${3:-600}" >"$envf"
  echo "session up: $(cat "$envf" | tr '\n' ' ')" ;;
stop)
  "$bench/session.sh" stop; rm -f "$envf" ;;
*)
  t=120
  if [ "${1:-}" = -t ]; then t=$2; shift 2; fi
  [ "${1:-}" = -- ] && shift
  # shellcheck disable=SC1090
  source "$envf"
  export PATH=/opt/node-v26.15.0/bin:$PATH GSK_RENDERER=${GSK_RENDERER:-cairo}
  exec timeout -k 5 "$t" "$@" ;;
esac
