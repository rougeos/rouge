# Each state that the locked screen's program is told is answered as drawn while its background moves, with a
# graphics driver that shows one picture after the other (apps/lock, T2556). UNJUDGED without the compositor's
# binary, which every shard fetches.
part lock-drawn 5
build() { (cd "$kit/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 240 python3 apps/lock/test/drawn.py; }
