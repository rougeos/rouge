# The Trash in the dock (desktop/apps/shell-dock, T2884): none until Files has said how it is, each state as drawn and
# spoken, who may say it, Files gone and back, and the two things Files is asked. UNJUDGED without the
# compositor's binary.
part dock-trash 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 ../desktop/apps/shell-dock/test/trash.py; }
