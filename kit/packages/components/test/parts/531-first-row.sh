# Where the keyboard stands in a list, a table and a sidebar with no row chosen: the first row,
# brought into sight as it arrives (T2571).
part first-row 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstRow.tsx --css app.css --out dist/firstRow.mjs); }
run() { timeout 180 python3 packages/components/test/first_row.py; }
