# Rows of a table that open: the chevron, the arrows, the selection a closing row takes, a range and
# typing over both levels, what a row says, and the menu inside such a table (T1661).
part table-rows 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableRows.tsx --css app.css --out dist/tableRows.mjs); }
run() { timeout 240 python3 packages/components/test/table_rows.py; }
