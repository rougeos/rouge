# The key into the menu bar (T2200, T1790): the desktop's program under our compositor, which gives
# the bar the keyboard at Control-Escape; the system menu opens, and Escape or the same key gives the
# window the keyboard back. Its Settings row opens an installed app, or brings its window forward.
# UNJUDGED without the compositor's binary (desktop/apps/shell-menubar).
part system-menu-key 4
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs)
}
run() { timeout 2000 python3 -u ../desktop/apps/shell-menubar/test/probe_first.py; }
