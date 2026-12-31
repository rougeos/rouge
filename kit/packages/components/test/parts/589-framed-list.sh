# The framed list (`<List variant="framed">`): its height, keys, presses, the room at its ends, 150
# items and what a screen reader is told (T2834).
part framed-list 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry framedList.tsx --css app.css --out dist/framedList.mjs); }
run() { timeout 180 python3 packages/components/test/framed_list.py; }
