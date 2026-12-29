# The arrows along the whole menu bar, the Control Center among its menus, in the desktop's one program
# under our compositor (desktop/apps/shell-menubar, T1790), and what a screen reader is told on the way. UNJUDGED
# without the compositor's binary, which every shard fetches.
part bar-walk 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell-menubar/test/bar_walk.py; }
