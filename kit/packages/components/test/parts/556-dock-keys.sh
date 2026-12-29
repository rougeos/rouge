# The dock by the keyboard (desktop/apps/shell-dock, T2613): Control-F3, the arrows and letters along it, an item's
# menu and folder, and the ways out, with real keys under our compositor. UNJUDGED without the compositor's binary.
part dock-keys 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 ../desktop/apps/shell-dock/test/keys.py; }
