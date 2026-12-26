#!/bin/bash
# T1844, never to land: apps built on wxWidgets from Flathub, under our compositor without a screen: which libraries they
# have at their first window, what they are taken for, and what they look like before and after the rule.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
at() { echo; echo "=== $1 ($(date -u +%T))"; }
if [ "${1:-}" != in ]; then
  for need in flatpak dbus-run-session fc-cache python3; do command -v $need >/dev/null || { echo "missing: $need"; exit 1; }; done
  at "packages, and the compositor before and after"
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor || exit 1
   cp src/toolkit.rs "$O/toolkit.rs"; git -C /src fetch -q --depth 1 origin "$BASE" && git -C /src show FETCH_HEAD:desktop/compositor/src/toolkit.rs >src/toolkit.rs; diff "$O/toolkit.rs" src/toolkit.rs | grep -c '^<'
   cargo build --locked --release --bins --examples 2>&1 | tail -1; mkdir -p "$O/before"; cp target/release/rouge-compositor "$O/before/"
   cp -r target/release/examples "$O/before/examples"
   at "the step app_scaled on the compositor before: it must fail"
   timeout 600 python3 -I test/headless-check.py --renderer pixman --only app_scaled --target target/release >"$O/red.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/red.log") pass"; grep -E "^FAIL|Traceback" "$O/red.log" | cut -c1-330
   cp "$O/toolkit.rs" src/toolkit.rs; touch src/toolkit.rs
   at "the compositor after"
   cargo build --locked --release --bins --examples 2>&1 | tail -1
   timeout 600 python3 -I test/headless-check.py --renderer all --only app_scaled,toolkits --target target/release >"$O/green.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/green.log") pass"; grep -E "^FAIL|Traceback|libwx" "$O/green.log" | cut -c1-330)
  (cd /src/desktop/portal && cargo build --locked --profile checked 2>&1 | tail -1)
  mkdir -p ~/.local/share/dbus-1/services ~/config/desktop
  printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=/bin/sh -c "exec /src/desktop/portal/target/checked/rouge-portal --folder %s 2>>%s"\n' "$HOME/config/desktop" "$O/service.log" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
  cp /src/desktop/portal/units/rouge.portal /usr/share/xdg-desktop-portal/portals/; cp /src/desktop/portal/units/rouge-portals.conf /usr/share/xdg-desktop-portal/
  dbus-run-session -- bash "$0" in; exit
fi
at "the apps"
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
for app in org.tenacityaudio.Tenacity org.filezillaproject.Filezilla org.aegisub.Aegisub net.poedit.Poedit org.gnome.gedit; do
  flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
  flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
done
mkdir -p ~/.local/share/fonts; cp /src/kit/fonts/files/*.ttf ~/.local/share/fonts/ 2>/dev/null; fc-cache -f; fc-list | grep -c Inter
at "real apps"; timeout 1100 python3 -u -B "$here/apps.py" 2>&1 | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"; echo "apps: exit ${PIPESTATUS[0]}"
at "scrolling"; timeout 400 python3 -u -B "$here/scroll.py" 2>&1 | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"; echo "scroll: exit ${PIPESTATUS[0]}"
tail -5 "$O/service.log"; at end
