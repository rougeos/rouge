# How a closed menu leaves: it fades on the standard exit while the next press and the next key go
# where they would without it, one that another menu replaces or that goes with its page goes at
# once, and an overlay that leaves is drawn under the one that opens (T760).
part menu-exit 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry menuExit.tsx --css app.css --out dist/menuExit.mjs); }
run() { timeout 240 python3 packages/components/test/menu_exit.py; }
