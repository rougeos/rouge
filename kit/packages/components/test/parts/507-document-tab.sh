# Tab in the text of a document: typed there, with Control-Tab and Shift-Tab as the ways out (T791).
part document-tab 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry documentTab.tsx --css app.css --out dist/documentTab.mjs); }
run() { timeout 120 python3 packages/components/test/document_tab.py; }
