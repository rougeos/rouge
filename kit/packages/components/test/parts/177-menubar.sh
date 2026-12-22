# The menu bar as it ships (apps/shell-menubar, T430): shown along the top, 28 high, its height
# reserved, never the keyboard, the focused app's name following a fake feed, the clock following
# the session's zone. Read from the display's pixels, since a shell app's tree lists its surfaces
# only: the name's and the clock's words and the battery are not checked; T543 gives the tree the
# surfaces' content, and the checks of the texts and the battery replace these then.
part menubar 1
build() {
  (cd "$kit/apps/shell-menubar" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 180 python3 apps/shell-menubar/test/menubar.py; }
