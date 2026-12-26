# Quick Look over a list: Space and Escape, the arrows still the list's, presses that stop at the
# panel, a late picture dropped and its file closed (T102).
part quick-look 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry quickLook.tsx --css app.css --out dist/quick_look.mjs); }
run() { timeout 240 python3 packages/components/test/quick_look.py; }
