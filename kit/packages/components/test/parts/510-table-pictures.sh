# Pictures in a table's rows: fitted in the icon's place at their own shape, the icon where there is
# none, one row's record sent for one that arrives, selection and the keyboard as without (T642).
part table-pictures 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tablePictures.tsx --css app.css --out dist/tablePictures.mjs); }
run() { timeout 180 python3 packages/components/test/table_pictures.py; }
