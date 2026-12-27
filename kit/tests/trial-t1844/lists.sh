#!/bin/bash
# T1844, never to land: the check of GTK 3's lists, seen red and green; many kinds of lists with each wording of the rule; real apps.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
at() { echo; echo "=== $1 ($(date -u +%T))"; }; P=/src/desktop/portal; S=$P/src/bin/rouge-gtk-style.rs
if [ "${1:-}" != in ]; then
  uname -m; rpm -q gtk3
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor && cargo build --locked --release --bins 2>&1 | tail -1)
  cd $P; at "the check with the rule"; cargo build --locked --profile checked 2>&1 | tail -1; cargo test --locked --profile checked --bin rouge-gtk-style 2>&1 | grep -E "^test |test result"
  python3 test/lists.py --program target/checked/rouge-gtk-style; echo "exit $?"
  cp $S "$O/kept.rs"
  for kind in none wide; do
    at "the check with a program that is wrong: $kind"
    if [ $kind = none ]; then sed -i -e "s|^const LISTS|#[allow(dead_code)] const LISTS|" -e 's/RAISED, LISTS, FIREFOX\]),/RAISED, FIREFOX]),/' $S; else sed -i 's/"combobox button cellview/"combobox cellview/' $S; fi
    git -C /src diff --stat -- $S | tail -1; cargo build --locked --profile checked --target-dir "$O/$kind" 2>&1 | tail -1
    python3 test/lists.py --program "$O/$kind/checked/rouge-gtk-style"; echo "exit $?"; cp "$O/kept.rs" $S
  done
  mkdir -p ~/.local/share/fonts ~/.local/share/applications; cp /src/kit/fonts/files/*.ttf ~/.local/share/fonts/; fc-cache -f
  for n in Notes Letters; do printf '[Desktop Entry]\nType=Application\nName=%s\nExec=true %%f\nIcon=accessories-text-editor\nMimeType=text/plain;\n' $n >~/.local/share/applications/org.example.$n.desktop; done; update-desktop-database ~/.local/share/applications 2>/dev/null
  dbus-run-session -- bash "$0" in "$@"; exit
fi
quiet() { grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"; }
at "kinds of lists"; timeout 400 python3 -u -B "$here/cases.py" 2>&1 | quiet
if [ "${2:-}" = apps ]; then
  at "real apps"; flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in org.tenacityaudio.Tenacity org.gimp.GIMP org.inkscape.Inkscape; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
  done
  timeout 900 python3 -u -B "$here/cases.py" apps 2>&1 | quiet
fi
at end
