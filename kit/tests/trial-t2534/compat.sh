#!/bin/bash
# T2534, a trial that never lands: the three variables for every sandboxed app, with and without. From kit/.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t2534; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config/xdg/config XDG_DATA_HOME=$HOME/config/xdg/data
export XDG_DATA_DIRS=$HOME/config/xdg/data/flatpak/exports/share:/usr/local/share:/usr/share LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  : >"$O/apps"
  for app in org.kde.kcalc org.kde.kclock org.telegram.desktop com.calibre_ebook.calibre com.viber.Viber us.zoom.Zoom org.gnome.gedit md.obsidian.Obsidian; do
    if timeout 600 flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1; then echo "$app" >>"$O/apps"; else echo "NOT INSTALLED $app: $(tail -1 "$O/install.log" | cut -c1-200)"; continue; fi
    echo "APP $app runtime $(flatpak --user info --show-runtime "$app") version $(flatpak --user info "$app" | sed -n 's/^ *Version: *//p')"
    # Only this one variable is read out of the sandbox.
    echo "DIRS-TODAY $app: $(timeout 60 flatpak run --user --command=sh "$app" -c 'echo "${XDG_CONFIG_DIRS-unset}"' 2>&1 | tail -1 | cut -c1-200)"
  done
  timeout 1500 python3 -u -B "$here/compat.py" 2>&1 | grep -vE "^dbus-daemon|^$"; exit "${PIPESTATUS[0]}"
fi
for need in flatpak dbus-run-session fc-cache cargo; do command -v $need >/dev/null || { echo "BROKEN: missing $need"; exit 9; }; done
python3 -c "import PIL" || { echo "BROKEN: no PIL"; exit 9; }
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/fonts/rouge" "$XDG_DATA_HOME/dbus-1/services" "$HOME/config/desktop" "$O/pull"
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: compositor"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: portal"; exit 9; }
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. "$XDG_DATA_HOME/fonts/"; cp fonts/files/*.ttf "$XDG_DATA_HOME/fonts/rouge/"; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >"$XDG_DATA_HOME/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service"
dbus-run-session -- bash "$0" in >"$O/out.log" 2>&1; e=$?; cut -c1-900 "$O/out.log"; echo "ENDED $e"; grep -q "^WHOLE compat" "$O/out.log" || { echo "NOT WHOLE"; exit 1; }; exit $e
