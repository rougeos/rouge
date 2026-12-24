# Pictures too large to go up with a frame, in a window drawn on a GPU: told as shown only when they
# are drawn, and the one before stays until then (T1146).
part large-images 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry largeImages.tsx --css app.css --out dist/largeImages.mjs); }
run() { timeout 300 python3 packages/components/test/large_images.py; }
