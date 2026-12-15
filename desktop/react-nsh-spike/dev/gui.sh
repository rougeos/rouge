#!/usr/bin/env bash
# Runs a packaged app in the spike's headless sway session (inside the Linux machine) and drives it
# with real input. Uses the session and AT-SPI tools of the earlier Native Shell proof
# (branch spike/kit-nsh: desktop/bench/session.sh, desktop/kit-spike-nsh/tools/a11y.py), extracted
# under $KIT, and dev/vptr.py (that proof's virtual pointer and keyboard, key delay configurable).
#   gui.sh start | launch EXE LOG | stop-app | input-start | click X Y | type TEXT | shot FILE | act APP NAME | tree APP | stop
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
KIT=${KIT:-$here/kit}
export BENCH_STATE=${BENCH_STATE:-$here/session}
envf=$here/session.env
[ -f "$envf" ] && { set -a; . "$envf"; set +a; }
fifo=$BENCH_STATE/vptr.fifo
case "$1" in
start)
  eval "$("$KIT/desktop/bench/session.sh" start "${2:-900}" "${3:-700}")"
  env | grep -E '^(WAYLAND_DISPLAY|XDG_RUNTIME_DIR|SWAYSOCK|DBUS_SESSION_BUS_ADDRESS)=' >"$envf" ;;
launch)
  GSK_RENDERER=${GSK_RENDERER:-cairo} setsid nohup "$2" >"$3" 2>&1 &
  echo $! >"$BENCH_STATE/app.pid"; echo $! ;;
stop-app)
  [ -f "$BENCH_STATE/app.pid" ] && kill "$(cat "$BENCH_STATE/app.pid")" 2>/dev/null || true
  rm -f "$BENCH_STATE/app.pid" ;;
input-start)
  pkill -f "vptr.py $fifo" 2>/dev/null || true
  rm -f "$fifo"
  PYTHONPATH=$HOME/nsh/vptr nohup timeout 7200 python3 "$here/dev/vptr.py" "$fifo" "$HOME/nsh/us.xkb" >"$BENCH_STATE/vptr.log" 2>&1 &
  for _ in $(seq 50); do grep -q ready "$BENCH_STATE/vptr.log" 2>/dev/null && break; sleep 0.1; done
  cat "$BENCH_STATE/vptr.log" ;;
click) printf 'move %s %s\nclick\n' "$2" "$3" >"$fifo"; sleep 0.2 ;;
type) printf 'type %s\n' "$2" >"$fifo" ;;
shot) grim -g "0,0 ${W:-900}x${H:-700}" "$2" ;;
act) python3 -W ignore "$KIT/desktop/kit-spike-nsh/tools/a11y.py" act "$2" "$3" ;;
tree) python3 -W ignore "$KIT/desktop/kit-spike-nsh/tools/a11y.py" tree "$2" "${3:-40}" ;;
stop)
  "$0" stop-app
  pkill -f "vptr.py $fifo" 2>/dev/null || true
  "$KIT/desktop/bench/session.sh" stop
  rm -f "$envf" ;;
esac
