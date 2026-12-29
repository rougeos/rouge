# A color and a size on the same spring are as far on their way as each other (T2346).
part color-motion 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry colorMotion.tsx --css app.css --out dist/colorMotion.mjs); }
run() { timeout 200 python3 packages/components/test/color_motion.py; }
