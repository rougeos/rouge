# A React list with 60, 80 and 100 rows in view waits for no row in a flick either way (T1576).
part tall-list 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tallList.tsx --css app.css --out dist/tallList.mjs); }
run() { timeout 240 python3 packages/components/test/tallList.py; }
