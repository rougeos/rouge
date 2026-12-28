# The split view: who grows with the window, who gives way, the two dividers by pointer and by keys,
# what the app is told and gives back, hiding and coming back (T822).
part split-view 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry splitView.tsx --css app.css --out dist/splitView.mjs); }
run() { timeout 300 python3 packages/components/test/split_view.py; }
