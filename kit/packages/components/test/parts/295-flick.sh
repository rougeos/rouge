# A flick under our compositor goes as far when the app reads its movements late (a frame's worth
# together, or all at once after the lift) as when it reads them at once (T404). UNJUDGED without
# the compositor's binary, FAIL on main.
part flick 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry flick.tsx --css app.css --out dist/flick.mjs); }
run() { timeout 300 python3 packages/components/test/flick.py; }
