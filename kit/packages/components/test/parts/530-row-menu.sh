# The menu of a table's rows: which rows a secondary press and the menu key are about, where the menu
# opens, the outline of the pressed row, and a row that goes while its menu is open (T1670).
part row-menu 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowMenu.tsx --css app.css --out dist/rowMenu.mjs); }
run() { timeout 240 python3 packages/components/test/row_menu.py; }
