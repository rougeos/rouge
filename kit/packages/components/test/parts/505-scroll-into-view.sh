# An element brought into view along both axes in the frame that adds it, a sideways area's two
# ends, and the focus given to the first thing in an element (T779).
part scroll-into-view 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry scrollIntoView.tsx --css app.css --out dist/scrollIntoView.mjs); }
run() { timeout 120 python3 packages/components/test/scroll_into_view.py; }
