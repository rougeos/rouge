# A text field that opens with part of its text selected (initialSelection, T639): typing replaces
# just that part; whole emoji sequences and combining marks; an empty range and one past the end;
# a render does not reset the person's selection; a click's caret wins. Not run on macOS: the same
# steps by hand there (test/initial_selection.py).
part initial-selection 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry initialSelection.tsx --css app.css --out dist/initialSelection.mjs); }
run() { timeout 300 python3 packages/components/test/initial_selection.py; }
