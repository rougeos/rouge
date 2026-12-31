#!/bin/bash
# T2535, a trial that never lands. From kit/, as the job's user.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t2535; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo
export XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in com.google.Chrome org.chromium.Chromium org.mozilla.firefox org.gnome.Calculator org.gnome.gedit md.obsidian.Obsidian; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version):" | tr -s ' ' | tr '\n' ' '; echo
  done
  timeout 1500 python3 -u -B "$here/look.py" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$" | cut -c1-900; exit "${PIPESTATUS[0]}"
fi
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: the compositor does not compile"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -40; echo "BROKEN: the portal does not compile"; exit 9; }
# The bridge as the image ships it (desktop/compositor/test/x11/run.sh).
top=/src; el=$top/os/elements/rouge/xwayland-satellite.bst
repo=$(sed -n 's/^  url: github:\(.*\)$/\1/p' "$el"); pin=$(sed -n 's/^  ref: .*-g\([0-9a-f]\{40\}\)$/\1/p' "$el")
args=$(sed -n 's/^ExecStart=.* -listenfd 3 *//p' $top/os/services/x11/units/rouge-x11@.service)
git init -q "$O/sat" && cd "$O/sat" && git fetch -q --depth 1 "https://github.com/$repo" "$pin" && git checkout -q FETCH_HEAD && for p in $top/os/patches/xwayland-satellite/*.patch; do git apply "$p"; done
RUSTUP_TOOLCHAIN=$(sed -n 's/^channel = "\(.*\)"$/\1/p' $top/desktop/compositor/rust-toolchain.toml) CARGO_TARGET_DIR=$O/sat-target cargo build -q --release --locked --bin xwayland-satellite >"$O/build.log" 2>&1 || { tail -20 "$O/build.log"; echo "the bridge does not build"; }
printf '#!/bin/sh\nexec %s "$@" %s\n' "$O/sat-target/release/xwayland-satellite" "$args" >"$O/bridge"; chmod 755 "$O/bridge"
cd /src/kit; mkdir -p "$O/pull" ~/.local/share/fonts/rouge ~/.local/share/dbus-1/services "$XDG_CONFIG_HOME/desktop"
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. ~/.local/share/fonts/; cp fonts/files/*.ttf ~/.local/share/fonts/rouge/; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
dbus-run-session -- bash "$0" in >"$O/out.log" 2>&1; code=$?
cat "$O/out.log"; ls "$KIT_JOB_FILES" | wc -l
grep -q "^WHOLE: [1-9]" "$O/out.log" || code=1
! grep -q "^BROKEN" "$O/out.log" || code=1
echo "ENDED $code"; exit $code
