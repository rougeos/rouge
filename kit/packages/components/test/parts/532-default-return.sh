# Return where nothing is chosen in a list, a table or a sidebar: the default button's, where there
# is one to press (T3071).
part default-return 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry defaultReturn.tsx --css app.css --out dist/defaultReturn.mjs); }
run() { timeout 300 python3 packages/components/test/default_return.py; }
