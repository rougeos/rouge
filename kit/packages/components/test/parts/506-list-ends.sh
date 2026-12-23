# A list that follows its end, in a window whose width and height change in one step: at its end it
# stays there, short of it it does not jump there (T307).
part list-ends 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry listEnds.tsx --css app.css --out dist/listEnds.mjs); }
run() { timeout 600 python3 packages/components/test/list_ends.py; }
