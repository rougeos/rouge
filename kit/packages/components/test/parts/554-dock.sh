# The dock as it ships, in the desktop's one program under our compositor (apps/shell-dock, T780): the
# room it keeps, its apps and how each is, a press, the menu, what is kept over a restart, and nothing
# drawn at rest. UNJUDGED without the compositor's binary.
part dock 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 apps/shell-dock/test/dock.py; }
