# A folder in the dock as it ships, in the desktop's one program under our compositor (desktop/apps/shell-dock,
# T774): its card and its menu with 1,000 files, what changes in it, opening, and what it costs while
# closed. The picture helper is a stand-in. UNJUDGED without the compositor's binary.
part folders 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 ../desktop/apps/shell-dock/test/folders.py; }
