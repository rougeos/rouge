# The pages of a PDF in Quick Look over a list that keeps the keyboard: their sizes, Page Up and Page
# Down, the thumbnails and the choice to show them (test/quick_look_pages.py, T102).
part quick-look-pages 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry quickLookPages.tsx --css app.css --out dist/quick_look_pages.mjs); }
run() { timeout 240 python3 packages/components/test/quick_look_pages.py; }
