# Several shell surfaces of one program: two and five, opened and closed while the others stay, each
# with its own level, size, pointer, keyboard, display and scale; one replaced by a new name (T808).
# The cases under our compositor are UNJUDGED without its binary, which every shard fetches.
part several-surfaces 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry severalSurfaces.tsx --css app.css --out dist/severalSurfaces.mjs); }
run() { timeout 300 python3 packages/components/test/several_surfaces.py; }
