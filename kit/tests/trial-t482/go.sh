#!/bin/bash
# T482, a trial that never lands: real apps from Flathub under our compositor, with our portal. From kit/, as the job's user.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t482; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo
export XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
step() { echo; echo "== $* ($(date -u +%T))"; }
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  base=$(flatpak --user remote-ls flathub --all --columns=ref 2>/dev/null | grep -E "riverbankcomputing.PyQt.BaseApp/$(uname -m)/6\.[0-9]+$" | sort -V | tail -1); echo "$base" >"$O/pyqt"
  # An app on an older GNOME, whose GTK has no @media: the first of the store's with that runtime.
  old=$(flatpak --user remote-ls flathub --app --columns=application,runtime 2>/dev/null | grep -E "org.gnome.Platform/$(uname -m)/48$" | grep -E "^(io.github|dev|com.github|org.gnome)" | sort | head -1 | cut -f1); echo "$old" >"$O/old"
  [[ " ${PARTS:-today} " == *" today "* ]] || only="org.gnome.Calculator org.gnome.TextEditor org.gnome.gedit org.pulseaudio.pavucontrol $old"
  [ "${PARTS:-}" != "rust accent" ] || only=org.gnome.gedit
  [ "${PARTS:-}" != qtfile ] || only="org.kde.kcalc org.qbittorrent.qBittorrent org.kde.dolphin org.kde.kclock $base"
  [ "${PARTS:-}" != ours ] || only="org.kde.kcalc org.qbittorrent.qBittorrent org.kde.dolphin org.kde.kclock $base"
  for app in ${only:-$(python3 -B "$here/survey.py" names) $base}; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
  done
  # As the image's global override (os/files/flatpak-ceiling/ceiling): the two style files, and nothing more.
  flatpak --user override --filesystem=xdg-config/gtk-4.0/gtk.css:ro --filesystem=xdg-config/gtk-3.0/gtk.css:ro
  for part in ${PARTS:-today start qt}; do [ "$part" = rust ] && continue
    step "part $part"; timeout 1100 python3 -u -B "$here/survey.py" "$part" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$"; echo "PART $part: exit ${PIPESTATUS[0]}"
  done
  exit 0
fi
for need in flatpak dbus-run-session dbus-monitor fc-cache cargo; do command -v $need >/dev/null || { echo "BROKEN: missing $need"; exit 9; }; done
python3 -c "import PIL, gi" || { echo "BROKEN: a Python module is missing"; exit 9; }
[ -w /usr/share/xdg-desktop-portal/portals ] && [ -w "$XDG_RUNTIME_DIR" ] || { echo "BROKEN: folders are not writable"; exit 9; }
step "build"
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the compositor does not compile"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the portal does not compile"; exit 9; }
step "fonts"
cd /src/kit; mkdir -p "$O/pull" ~/.local/share/fonts/rouge ~/.local/share/dbus-1/services "$XDG_CONFIG_HOME/desktop"
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. ~/.local/share/fonts/; cp fonts/files/*.ttf ~/.local/share/fonts/rouge/; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
if [[ " ${PARTS:-} " == *" rust "* ]]; then
  step "part rust"; seen=0
  check() { # its name, a folder, a command: what it says when it fails, and its counts
    local t=$SECONDS; if (cd "$2" && bash -c "$3") >"$O/check.log" 2>&1; then seen=$((seen + 1)); echo "OK $1, $((SECONDS - t)) s"; else echo "FAILED $1"; tail -60 "$O/check.log" | cut -c1-300; fi
    grep -E "^test result|^(PASS|FAIL|all passed|[0-9]+ failed)" "$O/check.log" | cut -c1-220 | sort | uniq -c | sort -rn | head -25
  }
  check "the portal's unit tests" /src/desktop/portal "cargo test --locked --profile checked"
  check "the portal's clippy" /src/desktop/portal "cargo clippy --locked --release --all-targets -- -D warnings"
  check "the helper's unit tests" /src/kit/system "cargo test --locked --release"
  check "the helper's clippy" /src/kit/system "cargo clippy --locked --release --all-targets -- -D warnings"
  check "the helper's appearance" /src/kit/system "cargo build --locked --release && python3 tests/appearance.py target/release"
  systemctl --user is-system-running
  check "the style unit" /src/desktop/portal "python3 -I test/style.py --program target/checked/rouge-gtk-style"
  # The faults: each is put in, its line is seen red, and the file is as it was again.
  cd /src/desktop/portal
  fault() { # its name, a file, what is there, what is put, the check's command, the words of the line that turns red
    cp "$2" "$O/kept"; python3 - "$2" "$3" "$4" <<'PUT' || { echo "NOT PUT $1"; return; }
import sys
p, a, b = sys.argv[1:]; s = open(p).read(); assert s.count(a) == 1, s.count(a); open(p, "w").write(s.replace(a, b))
PUT
    bash -c "$5" >"$O/fault.log" 2>&1; if grep -E "FAIL|panicked|failed" "$O/fault.log" | grep -q "$6"; then seen=$((seen + 1)); echo "RED $1"; else echo "NOT CAUGHT $1"; tail -20 "$O/fault.log" | cut -c1-250; fi
    cp "$O/kept" "$2"
  }
  S=src/bin/rouge-gtk-style.rs; T="cargo test --locked --profile checked --bin rouge-gtk-style"
  fault "colors whatever the person says" $S 'Some(&true.into())' 'Some(&true.into()) || true' "$T" our_colors_are_there
  fault "the switch is taken away at each run" $S 'if !is_on {' 'if true {' "$T" a_run_that_changes_the_colors
  fault "an accent of their own is not looked at" $S '.is_none_or(is_ours)' '.is_none_or(|a| is_ours(a) || true)' "$T" our_colors_are_there
  fault "a limit on how often" units/rouge-portal-gtk-style.service 'StartLimitIntervalSec=0' '' "python3 -I test/style.py --program target/checked/rouge-gtk-style" "however often"
  fault "nobody watches" units/rouge-portal-gtk-style.path 'config/desktop/appearance.json' 'config/desktop/other.json' "python3 -I test/style.py --program target/checked/rouge-gtk-style" "while the session runs"
  (cd /src/desktop/portal && cargo build -q --locked --profile checked)
  echo "PART rust: exit $([ "$seen" = 11 ] && echo 0 || echo 1)"; echo "WHOLE rust: $seen"
fi 2>&1 | tee "$O/rust.log"
dbus-run-session -- bash "$0" in >"$O/out.log" 2>&1; cat "$O/rust.log" >>"$O/out.log" 2>/dev/null; cat "$O/out.log" | cut -c1-1500
# It ran whole, or it says so.
bad=0; for part in ${PARTS:-today start qt}; do grep -q "^PART $part: exit 0" "$O/out.log" && grep -q "^WHOLE $part: [1-9]" "$O/out.log" || { echo "NOT WHOLE: $part"; bad=1; }; done
ls "$KIT_JOB_FILES" | wc -l; echo "ENDED bad=$bad"; exit $bad
