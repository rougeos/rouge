# Autocorrect: a prose field corrects a slip when its word ends, the first word typed at once after
# the field's first focus; Undo and Backspace right after give the typed word back, and it is not
# corrected again there; fields that check, are off, secure or search never correct (T343).
part autocorrect 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry autocorrect.tsx --css app.css --out dist/autocorrect.mjs); }
run() { timeout 300 python3 packages/components/test/autocorrect.py; }
