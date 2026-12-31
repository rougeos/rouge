# The way to another person on one's own locked screen, as the same program draws it, under our compositor
# (desktop/apps/lock, T2316): the button for somebody else, a change and what came of it, a screen that nobody picked,
# and the clock after an hour behind. UNJUDGED without the compositor's binary, which every shard fetches.
part between 5
build() { (cd "$kit/../desktop/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 240 python3 ../desktop/apps/lock/test/between.py; }
