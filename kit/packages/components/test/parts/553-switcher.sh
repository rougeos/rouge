# The row of apps of Command-Tab as it ships, in the desktop's one program under our compositor
# (apps/shell-switcher, T2208): shown while the key is held, its order and selection, a press on an app,
# none at a tap, and how soon it is there. UNJUDGED without the compositor's binary.
part switcher 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 apps/shell-switcher/test/switcher.py; }
