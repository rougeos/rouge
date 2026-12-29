# The split view: who grows with the window, who gives way, the two dividers under the pointer, what
# the app is told and gives back (T822).
part split-view 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry splitView.tsx --css app.css --out dist/splitView.mjs); }
run() { timeout 240 python3 packages/components/test/split_view.py room_checks drag_checks kept_checks; }
