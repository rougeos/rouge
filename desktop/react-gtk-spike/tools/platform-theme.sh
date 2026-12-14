#!/usr/bin/env bash
# Does a style installed outside the app reach a GTKX app with no CSS of its own? Runs the
# minimal app (APP_MIN, no stylesheet) three times: as is, with the style as a GTK theme
# (GTK_THEME, themes folder), and with it as the user stylesheet (XDG_CONFIG_HOME/gtk-4.0/gtk.css).
# Needs the 800x600 session. Screenshots in results/d49-*.png. Scratch files under /tmp only.
set -u
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
css="$here/platform-theme/gtk.css"
scratch=/tmp/rgtk-theme; rm -rf "$scratch"
mkdir -p "$scratch/data/themes/PlatformTest/gtk-4.0" "$scratch/config/gtk-4.0" "$scratch/empty"
cp "$css" "$scratch/data/themes/PlatformTest/gtk-4.0/gtk.css"
cp "$css" "$scratch/config/gtk-4.0/gtk.css"
cd "${APP_DIR:-$HOME/rgtk/app}"
run() { # name, env...
  local name=$1; shift
  "$here/kill.sh"
  setsid env "$@" APP_MIN=1 NODE_ENV=production "$here/run.sh" -t 20 -- node dist/bundle.mjs >"$scratch/$name.log" 2>&1 </dev/null &
  sleep 3
  "$here/run.sh" -t 10 -- grim -g "0,0 800x600" "$res/d49-$name.png"
  grep -i -E "theme|adwaita|warn" "$scratch/$name.log" | head -3
  "$here/kill.sh"
}
run plain XDG_CONFIG_HOME="$scratch/empty"
run gtk-theme XDG_CONFIG_HOME="$scratch/empty" XDG_DATA_HOME="$scratch/data" GTK_THEME=PlatformTest
run user-css XDG_CONFIG_HOME="$scratch/config"
rm -rf "$scratch"
