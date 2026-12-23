# What a table with no rows shows in the place of its text (`emptyContent`): the header stays, the
# button takes its keys, and the focus goes to the table when the button goes.
part table-empty 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableEmpty.tsx --css app.css --out dist/tableEmpty.mjs); }
run() { timeout 180 python3 packages/components/test/table_empty.py; }
