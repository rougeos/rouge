# A few screens drawn by the GPU painter (lavapipe here) against the CPU painter, which nearly
# every other check uses (T042).
part gpu-pictures 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry gradients.tsx --css app.css --out dist/gradients.mjs); }
run() { timeout 300 python3 packages/components/test/gpu_pictures.py; }
