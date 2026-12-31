# The hand-over of a sign-in (desktop/apps/lock, T2765): the sign-in screen's compositor and the person's, whose last
# and first pictures are one, and a move with no empty picture. UNJUDGED without the compositor's binary.
part arrival 9
build() { (cd "$kit/../desktop/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 280 python3 ../desktop/apps/lock/test/arrival.py; }
