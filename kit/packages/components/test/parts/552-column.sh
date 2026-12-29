# The Control Center as it ships, in the desktop's one program under our compositor
# (desktop/apps/shell-controls, T1732): the clock, the keyboard, its tiles and bars over stand-ins of the
# services. UNJUDGED without the compositor's binary, which every shard fetches.
part column 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-controls/test/column.py; }
