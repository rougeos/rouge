# A name edited in its row of a table (`edit`): opening, committing, canceling and refusing, by the
# keyboard and by a press elsewhere; the field kept through a sort, an added row, a scroll and an
# inactive window; a removed row (T754). Then why a name is refused: where the reason is drawn, what
# it follows, and what an assistive client hears (T887).
part table-edit 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableEdit.tsx --css app.css --out dist/tableEdit.mjs); }
run() {
  local n=0
  timeout 240 python3 packages/components/test/table_edit.py || n=$?
  timeout 180 python3 packages/components/test/table_edit_error.py || n=$((n + $?))
  return "$n"
}
