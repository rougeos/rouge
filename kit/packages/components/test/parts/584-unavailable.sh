# An item that cannot be used says so to an assistive client, in the icon grid, a list and a table (T2463).
part unavailable 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry unavailable.tsx --css app.css --out dist/unavailable.mjs); }
run() { timeout 120 python3 packages/components/test/unavailable.py; }
