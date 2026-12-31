# Pages of mixed shapes with their thumbnails: Page keys, the sidebar midway, the strip by keyboard
# and by its names (test/pages.py, T2816).
part pages 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry pages.tsx --css app.css --out dist/pages.mjs); }
run() { timeout 180 python3 packages/components/test/pages.py; }
