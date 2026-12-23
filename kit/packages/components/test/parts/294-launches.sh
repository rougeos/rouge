# Launches that reach a running app: an app with an id is its one process on the session bus; a
# second start, and any call of the session, hand it a launch, checked before it reaches the app
# and refused by name when it is out of bounds; an app that runs without a window opens it on one
# (T486). Sway's session only: the bus is the same under our compositor.
part launches 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs); }
run() { timeout 240 python3 packages/components/test/launches.py; }
