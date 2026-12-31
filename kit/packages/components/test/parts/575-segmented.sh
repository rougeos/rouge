# The segmented control's pill: at rest over its segment, stretching toward a new one, turned around
# without a jump, and nothing travelling with reduced motion (T1893).
part segmented 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry segmented.tsx --css app.css --out dist/segmented.mjs); }
run() { timeout 300 python3 packages/components/test/segmented.py; }
