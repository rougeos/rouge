# An element's accessible description, and a window's name, as an assistive client reads them over
# AT-SPI (T544, T376).
part description 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry description.tsx --css app.css --out dist/description.mjs); }
run() { timeout 120 python3 packages/components/test/description.py; }
