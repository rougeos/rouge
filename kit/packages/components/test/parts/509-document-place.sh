# A document opens with its caret, selection and scrolling where the person left them, and tells
# them as they move (T791).
part document-place 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry documentPlace.tsx --css app.css --out dist/documentPlace.mjs); }
run() { timeout 240 python3 packages/components/test/document_place.py; }
