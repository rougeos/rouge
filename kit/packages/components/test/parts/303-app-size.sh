# An app gives its open window a size (`<Window size>`): the same dialog, with its parent, its hold
# and its focus, grows and shrinks, each frame whole, and nothing is told of it (T2309).
part app-size 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry appSize.tsx --css app.css --out dist/appSize.mjs); }
run() { timeout 420 python3 packages/components/test/app_size.py; }
