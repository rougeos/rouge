# The menu bar as it ships (apps/shell-menubar, T430): shown along the top, 28 high, its height
# reserved, never the keyboard, the focused app's name from a fake feed, the clock in the
# session's zone, the battery only with one.
part menubar 1
build() {
  (cd "$kit/apps/shell-menubar" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 180 python3 apps/shell-menubar/test/menubar.py; }
