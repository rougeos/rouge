# What a list and an icon grid with no items show in the place of their text (`emptyContent`): the
# button takes its keys, and the focus goes to the control when the button goes (T2440).
part list-empty 8
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry listEmpty.tsx --css app.css --out dist/listEmpty.mjs); }
run() { timeout 180 python3 packages/components/test/list_empty.py; }
