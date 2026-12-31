# A menu or a list longer than the room a window leaves it, in the window and in a popup of its own:
# every row reachable by the wheel, the keys and the pointer resting at an end, the highlighted row
# never under a strip, nothing chosen on a strip; one that fits takes no scroll (T1543).
part long-menus 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry longMenus.tsx --css app.css --out dist/long_menus.mjs); }
run() { timeout 420 python3 packages/components/test/long_menus.py; }
