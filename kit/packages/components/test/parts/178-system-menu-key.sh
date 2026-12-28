# The key into the menu bar (T2200, T1790): the desktop's program under our compositor, which gives
# the bar the keyboard at Control-Escape; the system menu opens, and Escape or the same key gives the
# window the keyboard back. UNJUDGED without the compositor's binary (apps/shell-menubar).
part system-menu-key 4
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 240 python3 apps/shell-menubar/test/menu_key.py; }
