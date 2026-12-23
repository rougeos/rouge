# What a table tells its app about the rows in view (`onRowsInView`): at opening, scrolling, a
# change of height, a sort, another folder, no rows; never the same keys twice, nothing when
# nothing changed; selection and the keyboard as without it (T642).
part table-in-view 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableInView.tsx --css app.css --out dist/tableInView.mjs); }
run() { timeout 180 python3 packages/components/test/table_in_view.py; }
