# Surface elements (a web view's): one that takes another's place, or comes back to it, is told its
# size and drawn at it (T688). On the GPU painter (lavapipe here), the only one that draws them.
part surfaces 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry surfaces.tsx --css app.css --out dist/surfaces.mjs); }
run() { timeout 120 python3 packages/components/test/surfaces.py; }
