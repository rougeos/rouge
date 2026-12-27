#!/bin/bash
# T1844, never to land: an ordinary GTK 3 window with our larger text, without a rule for its lists and with each.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"; export XDG_RUNTIME_DIR=/run/user/$(id -u)
if [ "${1:-}" != in ]; then
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor && cargo build --locked --release --bins 2>&1 | tail -1)
  (cd /src/desktop/portal && cargo build --locked --profile checked 2>&1 | tail -1)
  mkdir -p ~/.local/share/fonts; cp /src/kit/fonts/files/*.ttf ~/.local/share/fonts/ 2>/dev/null; fc-cache -f
  dbus-run-session -- bash "$0" in; exit
fi
timeout 300 python3 -u -B "$here/window.py" 2>&1 | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"
