# Where one line of text stands: a name in Hebrew or Arabic begins at the left, as the interface
# reads, in a label, a table and a list; what is wrapped, a field and what is cut stay as they were
# (T1363).
part text-edge 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry textEdge.tsx --css app.css --out dist/textEdge.mjs); }
run() { timeout 180 python3 packages/components/test/text_edge.py; }
