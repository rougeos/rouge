# The menu bar as it ships (apps/shell-menubar, T430): shown along the top, 28 high, its height
# reserved, never the keyboard; the focused app's name following a fake feed, the clock following
# the session's zone and the battery read from a fake power-supply folder, each read as words from
# the inspect tree, which holds a shell surface's content (T543).
part menubar 1
build() {
  (cd "$kit/apps/shell-menubar" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 180 python3 apps/shell-menubar/test/menubar.py; }
