# A blurred panel stays blurred in a group that fades, tilts or stretches, on the GPU painter
# (lavapipe here), which draws such a group on its own first (T1123).
part blur-layers 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry blurLayers.tsx --css app.css --out dist/blurLayers.mjs); }
run() { timeout 120 python3 packages/components/test/blur_layers.py; }
