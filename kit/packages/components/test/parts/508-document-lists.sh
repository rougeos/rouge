# A document's title and its lists, typed, pressed, copied and undone (T791).
part document-lists 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry documentLists.tsx --css app.css --out dist/documentLists.mjs); }
run() { timeout 300 python3 packages/components/test/document_lists.py; }
