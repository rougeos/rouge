# Shared helpers for the spike's test scripts. Source from a script in dev/.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${BIN:-$HERE/target/release}"
RES="$HERE/results"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"

ctl() { "$BIN/spikectl" --control "$XDG_RUNTIME_DIR/$1.ctl" "${@:2}"; }

# start_comp NAME LOGFILE ARGS... : start a compositor in its own D-Bus
# session bus (dbus-run-session), wait until its control socket answers.
start_comp() {
  local name="$1" log="$2"; shift 2
  rm -f "$XDG_RUNTIME_DIR/$name" "$XDG_RUNTIME_DIR/$name.ctl"
  dbus-run-session -- "$BIN/compositor-spike" --socket "$name" "$@" >"$log" 2>&1 &
  for _ in $(seq 1 100); do
    if ctl "$name" info >/dev/null 2>&1; then return 0; fi
    sleep 0.1
  done
  echo "compositor $name did not start; log:" >&2; cat "$log" >&2; return 1
}

# comp_pid NAME : pid of the compositor process serving socket NAME
comp_pid() { ctl "$1" info | python3 -c 'import json,sys; print(json.load(sys.stdin)["pid"])'; }

# wait_window NAME APP_ID [TIMEOUT_S] : wait until a window with this app id has content
wait_window() {
  local name="$1" app="$2" t="${3:-20}"
  for _ in $(seq 1 $((t * 10))); do
    if ctl "$name" list 2>/dev/null | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['app_id']=='$app' and x['width']>0]; sys.exit(0 if w else 1)"; then return 0; fi
    sleep 0.1
  done
  echo "window $app did not appear in $name" >&2; return 1
}

# window_id NAME APP_ID
window_id() { ctl "$1" list | python3 -c "import json,sys; print([x for x in json.load(sys.stdin)['windows'] if x['app_id']=='$2'][0]['id'])"; }

stop_comp() { ctl "$1" quit >/dev/null 2>&1 || true; }
