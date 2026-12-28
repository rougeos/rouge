# Pasting into a piece of the shell, under our compositor: what an app copied and what the piece did,
# windows beside it and of the same program, and an app that never sends what it offers (T2429).
# UNJUDGED without the compositor's binary, which every shard fetches.
part paste-surfaces 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry pasteSurfaces.tsx --css app.css --out dist/pasteSurfaces.mjs); }
run() { timeout 300 python3 packages/components/test/paste_surfaces.py; }
