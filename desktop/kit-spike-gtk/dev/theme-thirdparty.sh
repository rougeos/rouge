#!/usr/bin/env bash
# D49: can a platform theme restyle other people's GTK 4 apps? Three routes, screenshots of each:
#  1. a plain GTK 4 app (gtk4-demo) with our theme installed as a named GTK theme (GTK_THEME);
#  2. a libadwaita app (GNOME Calculator) with the same GTK_THEME (libadwaita ignores it);
#  3. the libadwaita app with our CSS as the user stylesheet (~/.config/gtk-4.0/gtk.css), which
#     GTK loads on top of everything, libadwaita included.
# Everything lives in a throwaway XDG folder; nothing in the real home folder changes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/gtk-session/env
res=$here/../results
X=/tmp/gtk-session/xdg-theme
rm -rf $X; mkdir -p $X/data/themes/Rouge/gtk-4.0 $X/config/gtk-4.0
cp "$here/../crates/demo/src/theme.css" $X/data/themes/Rouge/gtk-4.0/gtk.css
shot() { sleep 12; grim "$res/d49-$1.png"; }
run() { setsid env XDG_DATA_HOME=$X/data XDG_CONFIG_HOME=$X/config GSK_RENDERER=cairo "$@" >/dev/null 2>&1 < /dev/null & echo $!; }
stop() { kill "$1" 2>/dev/null || true; pkill -x gnome-calculato || true; sleep 1; }

p=$(run gtk4-demo); shot gtk4-demo-default; stop $p
p=$(run env GTK_THEME=Rouge gtk4-demo); shot gtk4-demo-our-theme; stop $p
p=$(run env GTK_THEME=Rouge gtk4-widget-factory); shot widget-factory-our-theme; stop $p
p=$(run gnome-calculator); shot calculator-default; stop $p
p=$(run env GTK_THEME=Rouge gnome-calculator); shot calculator-gtk-theme; stop $p
cp "$here/../crates/demo/src/theme.css" $X/config/gtk-4.0/gtk.css
p=$(run gnome-calculator); shot calculator-user-css; stop $p
echo "libadwaita stderr with GTK_THEME set:"
env XDG_DATA_HOME=$X/data GTK_THEME=Rouge timeout 4 gnome-calculator 2>&1 | grep -i -E "theme|adwaita" | head -3 || true
pkill -x gnome-calculato || true; pkill -x gtk4-demo || true; pkill -x gtk4-widget-fac || true
