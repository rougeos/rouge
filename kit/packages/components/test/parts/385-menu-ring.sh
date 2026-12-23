# No focus ring around a menu, a select's list or a web view's surface after a key press: the
# picture with the keyboard's focus is the one with the pointer's (T697).
part menu-ring 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry surfaceRing.tsx --css app.css --out dist/surfaceRing.mjs); }
run() { timeout 180 python3 packages/components/test/menu_ring.py; }
