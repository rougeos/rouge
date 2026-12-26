# Middle truncation: a file's name keeps both its ends, cut between whole letters (emoji, accents,
# Hebrew), in a text, a table's column, a list and over two lines, light and dark; the whole name
# as the accessible name (T861).
part truncate-middle 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry truncateMiddle.tsx --css app.css --out dist/truncateMiddle.mjs); }
run() { timeout 300 python3 packages/components/test/truncate_middle.py; }
