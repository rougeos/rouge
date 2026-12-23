# What leaves with a fade stays where it was on screen, also when its box is centered again as it
# leaves (T338).
part leaving-place 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry leavingPlace.tsx --css app.css --out dist/leavingPlace.mjs); }
run() { timeout 120 python3 packages/components/test/leaving_place.py; }
