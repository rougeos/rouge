# Icons drawn in colors in a table's and a list's rows and in the icon grid's tiles, at three scales: as
# the renderer draws them alone, the pale one on the accent, a thumbnail over them as before (T2386).
part drawn-icons 10
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry drawnIcons.tsx --css app.css --out dist/drawnIcons.mjs); }
run() { timeout 300 python3 packages/components/test/drawn_icons.py; }
