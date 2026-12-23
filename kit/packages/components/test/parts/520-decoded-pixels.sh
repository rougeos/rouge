# Image elements that draw decoded pixels: the fits, the release, what a page's pixels cost, and 200
# pictures dropped with no release (T642).
part decoded-pixels 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry decodedPixels.tsx --css app.css --out dist/decodedPixels.mjs); }
run() { timeout 180 python3 packages/components/test/decoded_pixels.py; }
