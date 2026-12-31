# A field whose line is longer than its room, aligned at its end or its start: the caret stays in
# sight and the line rests at its start (T2791). Then what a field tells as the person leaves it
# (T2973).
part row-field 16
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowField.tsx --css app.css --out dist/rowField.mjs) &&
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry fieldLeave.tsx --css app.css --out dist/fieldLeave.mjs)
}
run() {
  local n=0
  timeout 180 python3 packages/components/test/row_field.py || n=$?
  timeout 180 python3 packages/components/test/field_leave.py || n=$((n + $?))
  return "$n"
}
