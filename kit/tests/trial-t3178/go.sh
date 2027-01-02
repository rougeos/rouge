#!/bin/bash
# T3178, a trial that never lands. From kit/, as the job's user. Argument: the output's scale.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t3178; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/tmp/t3178/run XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config/xdg/config XDG_DATA_HOME=$HOME/.local/share LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo GTK_USE_PORTAL=1 NO_AT_BRIDGE=1
mkdir -p -m 700 "$XDG_RUNTIME_DIR"
if [ "${1:-}" = in ]; then
  /usr/libexec/xdg-desktop-portal >"$O/portal.log" 2>&1 &
  sleep 1
  timeout 2400 python3 -u -B "$here/run.py" "${@:2}" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$" | cut -c1-900; exit "${PIPESTATUS[0]}"
fi
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: the compositor does not compile"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: the portal does not compile"; exit 9; }
(cd /src && tools/yarn workspace @rouge-kit/shell-painter build) >"$O/build.log" 2>&1 || { tail -30 "$O/build.log"; echo "the painter does not build: gray discs stand in"; }
printf '#!/bin/sh\ncd /src/desktop/apps/shell-painter\nexec /src/tools/yarn start >>%s 2>&1\n' "$O/painter.log" >"$O/painter"; chmod 755 "$O/painter"
ln -sf /src/desktop/portal/target/checked/rouge-gtk-style "$O/gtk-style"
cd /src/kit; mkdir -p "$O/pull" ~/.local/share/fonts/rouge ~/.local/share/dbus-1/services "$XDG_CONFIG_HOME"/gtk-3.0 "$XDG_CONFIG_HOME"/gtk-4.0 ~/config/desktop ~/.local/share/icons ~/.config
for v in 3.0 4.0; do printf '[Settings]\ngtk-decoration-layout=close,minimize,maximize:\n' >"$XDG_CONFIG_HOME/gtk-$v/settings.ini"; done
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. ~/.local/share/fonts/; cp fonts/files/*.ttf ~/.local/share/fonts/rouge/; fc-cache -f
mkdir -p "$O/portals"; cp /src/desktop/portal/units/rouge-portals.conf /src/desktop/portal/units/rouge.portal "$O/portals/"; export XDG_DESKTOP_PORTAL_DIR=$O/portals
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=/src/desktop/portal/target/checked/rouge-portal\n' >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
dbus-run-session -- bash "$here/go.sh" in "$@" >"$O/out.log" 2>&1; code=$?
cp "$O"/painter.log "$KIT_JOB_FILES"/ 2>/dev/null; cat "$O/out.log"; ls "$KIT_JOB_FILES" | wc -l
grep -q "^WHOLE: [1-9][0-9]* broken 0" "$O/out.log" || code=1
echo "ENDED $code"; exit $code
