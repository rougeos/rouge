# A window drawn by the card tells the desktop only what changed, and enough of it: under our
# compositor, the screen after each step is the one told whole (T1568).
part told 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry told.tsx --css app.css --out dist/told.mjs); }
run() { timeout 200 node packages/components/test/told.mjs; }
