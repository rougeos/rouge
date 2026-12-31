# The desktop's one program (desktop/apps/shell, T809): a part that fails is mounted again or left out while
# the menu bar stays; the bar away keeps its space; the program killed under our compositor is back
# with no window moved (UNJUDGED without the compositor's binary, which every shard fetches).
part desktop-program 2
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/faults.tsx --css src/app.css --out test/app/dist/faults.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell/test/program.py; }
