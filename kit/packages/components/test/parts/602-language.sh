# A language changed while the program runs: the tree, the menus and the picture are those of a
# program started in it, and what a person typed and chose stays (T2957).
part language 5
build() { (cd "$kit/packages/components/test/language" && timeout 120 node "$cli" build --entry src/main.tsx --css ../app/app.css --out dist/app.mjs); }
run() { timeout 280 python3 packages/components/test/language.py; }
