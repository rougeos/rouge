# The empty state: centered with its spaces and strengths, in narrow and low panes with long texts,
# read by a screen reader, and quiet while the answer is not known (T951).
part empty-state 8
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry emptyState.tsx --css app.css --out dist/emptyState.mjs); }
run() { timeout 200 python3 packages/components/test/empty_state.py; }
