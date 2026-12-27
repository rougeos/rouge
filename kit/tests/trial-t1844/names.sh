#!/bin/bash
# T2065, never to land: LibreOffice's windows in the menu bar and in the strip, before and after.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
APP=org.libreoffice.LibreOffice
if [ "${1:-}" != in ]; then
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor || exit 1; cp src/feed.rs "$O/feed.rs"
   git -C /src fetch -q --depth 1 origin main && git -C /src show FETCH_HEAD:desktop/compositor/src/feed.rs >src/feed.rs; echo "lines of the change taken out: $(diff "$O/feed.rs" src/feed.rs | grep -c '^<')"
   cargo build --locked --release --features test-hooks --bins --examples 2>&1 | tail -1; mkdir -p "$O/before"; cp target/release/rouge-compositor "$O/before/"
   echo "=== app_states without the change: it must fail"
   timeout 600 python3 -I test/headless-check.py --renderer pixman --only app_states --target target/release >"$O/red.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/red.log") pass"; grep -E "^FAIL|Traceback|Error" "$O/red.log" | cut -c1-900
   cp "$O/feed.rs" src/feed.rs; touch src/feed.rs; cargo build --locked --release --features test-hooks --bins --examples 2>&1 | tail -3
   echo "=== with it"
   timeout 1200 python3 -I test/headless-check.py --renderer all --only app_states,focus_feed,activation,named_app --target target/release >"$O/green.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/green.log") pass"; grep -E "^FAIL|Traceback|Error|T2065|not as its window" "$O/green.log" | cut -c1-900; [ "$(grep -c ^PASS "$O/green.log")" -gt 100 ]) || exit 1
  cd /src/kit; for a in shell dev-strip; do (cd apps/$a && node ../../packages/cli/node/cli.mjs build --entry src/main.tsx --css src/app.css --out dist/app.mjs 2>&1 | tail -1); done; ls -la target/addon | head
  dbus-run-session -- bash "$here/names.sh" in; exit
fi
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user install -y --noninteractive flathub $APP >"$O/install.log" 2>&1 || { echo "not installed: $(tail -1 "$O/install.log")"; exit 1; }
flatpak --user info $APP | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
echo "its entries:"; grep -HE "^(Name|StartupWMClass)=" ~/.local/share/flatpak/exports/share/applications/$APP*.desktop | sed 's|.*/||' | sort -u | head -30
for kind in before after; do timeout 500 python3 -u -B "$here/names.py" $kind 2>&1; done | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"
