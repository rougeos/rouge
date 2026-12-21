#!/bin/sh
# The memory of 1, 3 and 5 background pieces on a machine running our image with a real GPU (T323):
# for each count, starts a second, private compositor of the image (headless, its own runtime
# folder and socket, no shell folders) with that many copies of the installed background piece,
# waits for them to settle, prints shell_memory_report.mjs's tables for that compositor and its
# children, then stops it and removes its folder. The session's own compositor and pieces are not
# touched. Run as the session's user, beside shell_memory_report.mjs:
#
#   sh shell_memory_lab.sh                       counts 1 3 5, renderer gles, 2560x1440
#   sh shell_memory_lab.sh -n "1 3" -r pixman -s 1920x1080 -e KIT_THREAD=interface
#
# Each count takes about 30 seconds. Nothing is written outside a folder under /tmp, removed at
# the end; no network.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
counts="1 3 5"; renderer=gles; size=2560x1440; settle=25
while [ $# -gt 0 ]; do
  case $1 in
    -n) counts=$2; shift 2 ;;
    -r) renderer=$2; shift 2 ;;
    -s) size=$2; shift 2 ;;
    -t) settle=$2; shift 2 ;;
    -e) export "${2?}"; echo "# env $2"; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
# The image's paths; T323_COMPOSITOR and T323_PIECE replace them (the script's own check, in kit's
# container).
compositor=${T323_COMPOSITOR:-/usr/libexec/rouge-compositor}
piece=${T323_PIECE:-/usr/bin/node /usr/lib/rouge/kit/kit-react.mjs start --app /usr/lib/rouge/apps/background --bundle /usr/lib/rouge/apps/background/dist/app.mjs}

for n in $counts; do
  rt=$(mktemp -d /tmp/t323-XXXXXX)
  chmod 700 "$rt"
  set --
  i=0
  while [ "$i" -lt "$n" ]; do set -- "$@" --shell "$piece"; i=$((i + 1)); done
  env -u WAYLAND_DISPLAY -u NOTIFY_SOCKET XDG_RUNTIME_DIR="$rt" \
    "$compositor" --headless --size "$size" --renderer "$renderer" --socket t323 --no-shell-folders "$@" >"$rt/log" 2>&1 &
  comp=$!
  sleep "$settle"
  echo "######## $n piece(s), renderer $renderer, $size, compositor pid $comp"
  kids=""
  if kill -0 "$comp" 2>/dev/null; then
    kids=$(node "$here/shell_memory_report.mjs" --children-of "$comp" --pids-only || true)
    node "$here/shell_memory_report.mjs" --children-of "$comp" || true
  else
    echo "the compositor ended early"
  fi
  echo "-- the compositor's log, its last lines:"
  tail -n 15 "$rt/log" | cut -c1-300
  kill "$comp" 2>/dev/null || true
  i=0
  while kill -0 "$comp" 2>/dev/null && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
  kill -9 "$comp" 2>/dev/null || true
  # Its pieces, should any outlive it.
  sleep 1
  for k in $kids; do [ "$k" = "$comp" ] || kill -9 "$k" 2>/dev/null || true; done
  rm -rf "$rt"
done
