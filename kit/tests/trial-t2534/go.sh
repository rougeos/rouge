#!/bin/bash
# T2534, a trial that never lands: our writer and our portal with KDE's apps from Flathub, under our compositor.
# From kit/, as the job's user. The account's folders are where the image has them.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t2534; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config/xdg/config XDG_DATA_HOME=$HOME/config/xdg/data
export XDG_DATA_DIRS=$HOME/config/xdg/data/flatpak/exports/share:/usr/local/share:/usr/share LIBGL_ALWAYS_SOFTWARE=1
APPS="org.kde.kcalc org.qbittorrent.qBittorrent org.kde.kclock org.kde.dolphin"
step() { echo; echo "== $* ($(date -u +%T))"; }
bad=0; red() { echo "== BAD $*"; bad=1; }
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in $APPS; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "BROKEN: not installed: $app: $(tail -1 "$O/install.log")"; exit 9; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
    echo "MANIFEST $app: $(flatpak --user info --show-metadata "$app" | grep -nE "XDG_CONFIG_DIRS|QT_QPA_PLATFORMTHEME|PLASMA_INTEGRATION|^filesystems=" | tr '\n' ' ')"
    rt=$(flatpak --user info --show-runtime "$app")
    echo "RUNTIME $app $rt: $(flatpak --user info --show-metadata "$rt" | grep -nE "XDG_CONFIG_DIRS|QT_QPA_PLATFORMTHEME|PLASMA_INTEGRATION" | tr '\n' ' ')"
  done
  timeout 900 python3 -u -B "$here/survey.py" "$2" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$"; exit "${PIPESTATUS[0]}"
fi
for need in flatpak dbus-run-session fc-cache cargo node; do command -v $need >/dev/null || { echo "BROKEN: missing $need"; exit 9; }; done
python3 -c "import PIL, gi" || { echo "BROKEN: a Python module is missing"; exit 9; }
[ -w /usr/share/xdg-desktop-portal/portals ] && [ -w "$XDG_RUNTIME_DIR" ] || { echo "BROKEN: folders are not writable"; exit 9; }
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/fonts/rouge" "$XDG_DATA_HOME/dbus-1/services" "$HOME/config/desktop" "$O/pull"
step "build"
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the compositor does not compile"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the portal does not compile"; exit 9; }

run() { # its name, a folder, a command
  local t=$SECONDS; if (cd "$2" && bash -c "$3") >"$O/check.log" 2>&1; then echo "OK $1, $((SECONDS - t)) s"; else red "$1"; grep -E "^error|^FAIL|panicked|assert|left:|right:" -A 4 "$O/check.log" | head -40 | cut -c1-300; tail -15 "$O/check.log" | cut -c1-300; fi
  grep -E "^test result|^(PASS|FAIL|all passed|[0-9]+ failed)|^ℹ (tests|pass|fail)" "$O/check.log" | cut -c1-200 | awk '/^test result/||/^ℹ/||/failed|passed$/{print} /^PASS/{p++} /^FAIL/{f++; print} END{if(p||f) print "PASS lines " p+0 ", FAIL lines " f+0}' | head -25
}
fault() { # its name, a file, what is there, what is put, the check's command (from the repository), words that the red output must hold
  cp "/src/$2" "$O/kept"; python3 - "/src/$2" "$3" "$4" <<'PUT' || { red "not put: $1"; return; }
import sys
p, a, b = sys.argv[1:]; s = open(p).read(); assert s.count(a) == 1, s.count(a); open(p, "w").write(s.replace(a, b))
PUT
  (cd /src && bash -c "$5") >"$O/fault.log" 2>&1
  if grep -E "$6" "$O/fault.log" >"$O/hit"; then echo "RED $1: $(head -2 "$O/hit" | cut -c1-220 | tr '\n' ' ')"; else red "NOT CAUGHT $1"; tail -20 "$O/fault.log" | cut -c1-250; fi
  cp "$O/kept" "/src/$2"
}
step "unit tests and checks"
run "the portal's unit tests" /src/desktop/portal "cargo test --locked --profile checked"
run "the portal's clippy" /src/desktop/portal "cargo clippy --locked --release --all-targets -- -D warnings"
run "the portal's check with the real front end" /src/desktop/portal "python3 -I test/check.py --program target/checked/rouge-portal"
run "the compositor's toolkit tests" /src/desktop/compositor "cargo test --locked --profile checked --features test-hooks toolkit::"
run "the compositor's clippy" /src/desktop/compositor "cargo clippy --locked --profile checked --features test-hooks --all-targets -- -D warnings"
run "the colors are the tokens'" /src/kit "node --test packages/components/test/kde-colors.test.mjs"
(cd /src/desktop/portal && cargo build -q --locked --profile checked)
run "the style unit in a real user manager" /src/desktop/portal "python3 -I test/style.py --program target/checked/rouge-gtk-style"
step "faults in the checks"
fault "toolkit: the old line" desktop/compositor/src/toolkit.rs 'if self.controls && (!self.kde_theme || self.controls_module) =>' 'if self.controls =>' "cd desktop/compositor && cargo test --locked --profile checked --features test-hooks toolkit::" "panicked|with the theme"
fault "a color not from the tokens" desktop/portal/src/kde-colors.rs 'window: [229, 229, 229],' 'window: [230, 230, 230],' "cd kit && node --test packages/components/test/kde-colors.test.mjs" "✖|not ok"
fault "kdeglobals never written again (unit)" desktop/portal/src/bin/rouge-gtk-style.rs 'is_ok_and(|(old, _)| old == new)' 'is_ok_and(|(old, _)| !old.is_empty())' "cd desktop/portal && cargo test --locked --profile checked --bin rouge-gtk-style; cargo build --locked --profile checked && python3 -I test/style.py --program target/checked/rouge-gtk-style" "^FAIL.*KDE's file follows|panicked"
grep -E "^FAIL.*KDE" "$O/fault.log" | head -2 | cut -c1-220
fault "the portal answers the old value" desktop/portal/src/settings.rs '        show.send_replace(next);
' '' "cd desktop/portal && cargo build --locked --profile checked && python3 -I test/check.py --program target/checked/rouge-portal" "^FAIL.*answer is dark"
(cd /src/desktop/portal && cargo build -q --locked --profile checked) || red "the clean build after the faults"
step "fonts"
cd /src/kit
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. "$XDG_DATA_HOME/fonts/"; cp fonts/files/*.ttf "$XDG_DATA_HOME/fonts/rouge/"; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >"$XDG_DATA_HOME/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service"
apps() { step "apps: $1"; dbus-run-session -- bash "$0" in "$1" >"$O/$1.log" 2>&1; local e=$?; cut -c1-700 "$O/$1.log"; [ $e = 0 ] || red "apps $1: exit $e"; grep -q "^WHOLE $1" "$O/$1.log" || red "apps $1 not whole"; }
apps clean
# The faults in the real apps, each on KCalc alone.
for f in never old stale marker; do
  case $f in
    never) file=desktop/portal/src/bin/rouge-gtk-style.rs a='is_ok_and(|(old, _)| old == new)' b='is_ok_and(|(old, _)| !old.is_empty())' ;;
    old) file=desktop/portal/src/settings.rs a='        show.send_replace(next);
' b='' ;;
    stale) file=desktop/portal/src/settings.rs a='Some(Wake::Written) => sent.retain(|setting| !setting.namespace.starts_with(KDE)),' b='Some(Wake::Written) => {}' ;;
    marker) file= ;;
  esac
  if [ -n "$file" ]; then cp "/src/$file" "$O/kept-$f"; python3 -c 'import sys; p,a,b=sys.argv[1:]; s=open(p).read(); assert s.count(a)==1; open(p,"w").write(s.replace(a,b))' "/src/$file" "$a" "$b" || { red "not put $f"; continue; }
    (cd /src/desktop/portal && cargo build -q --locked --profile checked) || { red "build $f"; continue; }; fi
  step "apps with the fault: $f"; dbus-run-session -- bash "$0" in "$f" >"$O/$f.log" 2>&1
  if grep -q "^RED-SEEN" "$O/$f.log" && grep -q "^WHOLE $f" "$O/$f.log"; then grep -E "^(CHECK RED|RED-SEEN)" "$O/$f.log" | head -5 | cut -c1-250; else red "fault $f not caught"; tail -30 "$O/$f.log" | cut -c1-300; fi
  [ -z "$file" ] || { cp "$O/kept-$f" "/src/$file"; (cd /src/desktop/portal && cargo build -q --locked --profile checked) || red "the clean build after $f"; }
done
ls "$KIT_JOB_FILES" | wc -l; echo "ENDED bad=$bad"; exit $bad
