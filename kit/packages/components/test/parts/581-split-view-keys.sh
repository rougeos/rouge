# The split view: panes that slide away and back, the dividers by keys, what they say, where the focus
# goes, and the room that the sidebar's divider shares with its scroll bar (T822, T2426).
part split-view-keys 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry splitView.tsx --css app.css --out dist/splitView.mjs); }
run() { timeout 180 python3 packages/components/test/split_view.py slide_checks keys_checks focus_checks sidebar_checks; }
