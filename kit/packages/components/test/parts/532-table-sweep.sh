# Selecting by dragging in a table: a sweep from a row's rest and from below the rows, an icon and name
# that drag the file, modifiers, Escape, and ten thousand rows at the edge (T3181). UNJUDGED without the
# compositor's binary, which every shard fetches.
part table-sweep 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tableSweep.tsx --css app.css --out dist/tableSweep.mjs); }
run() { timeout 400 python3 packages/components/test/table_sweep.py; }
