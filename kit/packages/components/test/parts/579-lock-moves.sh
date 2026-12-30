# How the locked screen's program comes and goes with it, under our compositor (desktop/apps/lock, T2220): it grows as
# the screen opens and comes back as it locks, and nothing of a move is seen where the screen locks with none.
# UNJUDGED without the compositor's binary, which every shard fetches.
part lock-moves 8
build() { (cd "$kit/../desktop/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 240 python3 ../desktop/apps/lock/test/moves.py; }
