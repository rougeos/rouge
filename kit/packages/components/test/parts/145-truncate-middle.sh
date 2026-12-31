# Middle truncation: a file's name keeps both its ends, cut between whole letters (emoji, accents,
# Hebrew), in a text, a table's column, a list and over two lines, light and dark; the whole name
# as the accessible name (T861). A name over
# two lines breaks at its words, with the cut on the second (T1603).
part truncate-middle 7
build() { (cd "$kit/packages/components/test/app" && for e in truncateMiddle truncateWords; do timeout 120 node "$cli" build --entry $e.tsx --css app.css --out dist/$e.mjs || exit 1; done); }
run() { timeout 300 python3 packages/components/test/truncate_middle.py; }
