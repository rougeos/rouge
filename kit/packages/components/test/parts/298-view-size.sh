# The size of an element a component reads (useViewSize): at first, as the window is resized, moved,
# hidden and shown at another scale, and no frame while it stands still (T865).
part view-size 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry viewSize.tsx --css app.css --out dist/viewSize.mjs); }
run() { timeout 180 python3 packages/components/test/view_size.py; }
