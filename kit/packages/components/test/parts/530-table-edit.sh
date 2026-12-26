# A name edited in its row of a table (`edit`): opening, committing, canceling and refusing, by the
# keyboard and by a press elsewhere; the field kept through a sort, an added row, a scroll and an
# inactive window; a removed row (T754).
part table-edit 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableEdit.tsx --css app.css --out dist/tableEdit.mjs); }
run() { timeout 240 python3 packages/components/test/table_edit.py; }
