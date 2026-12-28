# A plate of a shell surface that fades in, grows and leaves, under our compositor, on both of its
# renderers: the blur behind it is seen as far as the plate is painted, in each picture on the way
# (T2491). UNJUDGED without the compositor's binary.
part surface-follows 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry surfaceFollows.tsx --css app.css --out dist/surfaceFollows.mjs); }
run() { timeout 200 python3 packages/components/test/surface_follows.py; }
