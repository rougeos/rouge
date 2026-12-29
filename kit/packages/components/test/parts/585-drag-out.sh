# A row and a text dragged to another app's window, a drag let go over nothing and one ended by
# Escape, under our compositor (T1627). The GTK window is taken only with DRAG_TOOLKITS.
# UNJUDGED without the compositor's binary, which every shard fetches.
part drag-out 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dragOut.tsx --css app.css --out dist/dragOut.mjs && timeout 120 node "$cli" build --entry dropTarget.tsx --css app.css --out dist/dropTarget.mjs); }
run() { timeout 200 python3 packages/components/test/drag_out.py; }
