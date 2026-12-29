#!/bin/bash
# T2534, a trial that never lands: names.py, clean and then with the old portal. From kit/.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t2534; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config/xdg/config XDG_DATA_HOME=$HOME/config/xdg/data
export XDG_DATA_DIRS=$HOME/config/xdg/data/flatpak/exports/share:/usr/local/share:/usr/share LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  : >"$O/apps"
  for app in org.kde.kcalc org.kde.kclock; do
    if timeout 600 flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1; then echo "$app" >>"$O/apps"; else echo "NOT INSTALLED $app: $(tail -1 "$O/install.log" | cut -c1-200)"; continue; fi
    echo "APP $app $(uname -m) runtime $(flatpak --user info --show-runtime "$app") version $(flatpak --user info "$app" | sed -n 's/^ *Version: *//p')"
  done
  timeout 1500 python3 -u -B "$here/names.py" "$2" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$"; exit "${PIPESTATUS[0]}"
fi
for need in flatpak dbus-run-session fc-cache cargo; do command -v $need >/dev/null || { echo "BROKEN: missing $need"; exit 9; }; done
python3 -c "import PIL, gi" || { echo "BROKEN: a Python module is missing"; exit 9; }
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/fonts/rouge" "$XDG_DATA_HOME/dbus-1/services" "$HOME/config/desktop" "$O/pull"
build() { (cd "/src/desktop/$1" && cargo build -q --locked --profile checked "${@:2}") >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: $1"; exit 9; }; }
build compositor --features test-hooks --bins
build portal
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. "$XDG_DATA_HOME/fonts/"; cp fonts/files/*.ttf "$XDG_DATA_HOME/fonts/rouge/"; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >"$XDG_DATA_HOME/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service"
apps() { dbus-run-session -- bash "$0" in "$1" >"$O/$1.log" 2>&1; local e=$?; cut -c1-600 "$O/$1.log"; echo "apps $1: exit $e"; grep -q "^WHOLE $1" "$O/$1.log" || { echo "NOT WHOLE $1"; bad=1; }; }
bad=0
apps clean
sed -i 's/is_kde_written || !setting/true || !setting/' /src/desktop/portal/src/settings.rs
grep -q 'true || !setting' /src/desktop/portal/src/settings.rs || { echo "NOT PUT the fault"; exit 1; }
build portal
apps always
echo "ENDED bad=$bad"; exit $bad
