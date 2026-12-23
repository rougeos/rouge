# Scroll views that open where the person left them, from the first frame: down, sideways, one
# inside the other and both ways, in a page built again and in a window that opens (T549).
part scroll-place 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry scrollPlace.tsx --css app.css --out dist/scrollPlace.mjs); }
run() { timeout 120 python3 packages/components/test/scroll_place.py; }
