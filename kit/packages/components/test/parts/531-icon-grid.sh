# The icon grid under our compositor: arrows in both directions, Shift and Command, type to select,
# the scroll keys, Space to the window's command, presses and the empty ground, a change of width,
# cut names and pictures, ten thousand items, and a screen reader's grid (T777). UNJUDGED without the
# compositor's binary, which every shard fetches.
part icon-grid 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry iconGrid.tsx --css app.css --out dist/iconGrid.mjs); }
run() { timeout 600 python3 packages/components/test/icon_grid.py; }
