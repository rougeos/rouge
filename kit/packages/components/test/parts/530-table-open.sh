# Opening a table's row by the pointer, the keyboard and an assistive client: a folder link is
# entered and never chosen, and asking to select a row opens nothing.
part table-open 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableOpen.tsx --css app.css --out dist/tableOpen.mjs); }
run() { timeout 180 python3 packages/components/test/table_open.py; }
