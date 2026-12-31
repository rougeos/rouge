# A zoom view at the fit of its width, over a column of pages of mixed shapes: moves to a page, a
# sidebar, a page that gets its height late (test/zoom_pages.py, T2816).
part zoom-pages 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry zoomPages.tsx --css app.css --out dist/zoom_pages.mjs); }
run() { timeout 180 python3 packages/components/test/zoom_pages.py; }
