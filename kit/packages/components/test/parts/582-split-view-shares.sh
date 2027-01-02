# The split view's panes with shares (T3162): three that keep their ratios, the divider between two
# of them under the pointer and the keys, what is kept, given back, and a double press (T3163).
part split-view-shares 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry splitView.tsx --css app.css --out dist/splitView.mjs); }
run() { timeout 150 python3 packages/components/test/split_view.py shares_checks even_checks; }
