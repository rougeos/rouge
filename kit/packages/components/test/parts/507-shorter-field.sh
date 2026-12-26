# A field that gets shorter keeps the line with its caret in view, with no key pressed: a text with
# a notice under or above it, and the last row of a form; on both painters (T900).
part shorter-field 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry shorterField.tsx --css app.css --out dist/shorterField.mjs); }
run() { timeout 180 python3 packages/components/test/shorter_field.py; }
