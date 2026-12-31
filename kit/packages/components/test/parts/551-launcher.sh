# The launcher as it ships, in the desktop's one program under our compositor (desktop/apps/shell-launcher,
# T972): its key, the letters typed at once, starting an app, one that does not start, and the program
# with its launcher broken for good. UNJUDGED without the compositor's binary, which every shard fetches.
part launcher 7
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/faults.tsx --css src/app.css --out test/app/dist/faults.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell-launcher/test/launcher.py; }
