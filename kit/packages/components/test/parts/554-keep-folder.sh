# A folder that another program keeps in the dock, over the dock's own socket (desktop/apps/shell-dock, T780):
# what it is told, what is refused, a program that ended, and a flood of calls while the dock is drawn.
# UNJUDGED without the compositor's binary.
part keep-folder 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell-dock/test/keepFolder.py; }
