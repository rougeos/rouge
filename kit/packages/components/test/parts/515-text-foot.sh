# A press under the last line of a text area goes to the end of the text, and a drag from there
# selects from the end (T901).
part text-foot 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry textFoot.tsx --css app.css --out dist/textFoot.mjs); }
run() { timeout 120 python3 packages/components/test/text_foot.py; }
