# A name edited in its place in a grid of icons and in a list (`edit`), under our compositor:
# opening, committing, canceling and refusing, by the keyboard and by a press elsewhere; the field
# kept through items moving, a scroll and a change of width; a removed item (T2382). UNJUDGED
# without the compositor's binary, which every shard fetches.
part item-edit 10
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry itemEdit.tsx --css app.css --out dist/itemEdit.mjs); }
run() { timeout 600 python3 packages/components/test/item_edit.py; }
