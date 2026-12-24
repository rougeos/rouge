# The material of a shell surface under our compositor, at scale 1 and 2: told with its own corners,
# blurred, its shadow kept out from under it, opaque where the blur is off or the corners cannot be
# drawn, on a curve, and closed and opened again (T1068). UNJUDGED without the compositor's binary, so
# it is in shard 2.
part surface-material 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry surfaceMaterial.tsx --css app.css --out dist/surfaceMaterial.mjs); }
run() { timeout 300 python3 packages/components/test/surface_material.py; }
