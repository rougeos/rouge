# Where a field's caret is, told to its app as it moves and asked by code; a long text that opens at
# the offset and the caret its app kept (T791).
part field-caret 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry fieldCaret.tsx --css app.css --out dist/fieldCaret.mjs); }
run() { timeout 180 python3 packages/components/test/field_caret.py; }
