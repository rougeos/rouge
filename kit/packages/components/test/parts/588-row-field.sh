# A field whose line is longer than its room, aligned at its end or its start: the caret stays in
# sight and the line rests at its start (T2791).
part row-field 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowField.tsx --css app.css --out dist/rowField.mjs); }
run() { timeout 180 python3 packages/components/test/row_field.py; }
