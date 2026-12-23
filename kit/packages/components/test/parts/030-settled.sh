# No frame between an action and its settled picture (D70): the popups, then the prototypes.
part settled 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry clickFlash.tsx --css app.css --out dist/clickFlash.mjs); }
run() { timeout 300 python3 packages/components/test/settled.py; }
