# Text that is not a field, selected with the pointer: what is selected, and a highlight that is seen
# (T187).
part label-selection 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry labelSelection.tsx --css app.css --out dist/labelSelection.mjs); }
run() { timeout 240 python3 packages/components/test/label_selection.py; }
