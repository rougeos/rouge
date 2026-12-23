# A key and a click made while something moves reach the app when they are made, not with the
# window's next frame (T908).
part input-at-once 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry inputAtOnce.tsx --css app.css --out dist/inputAtOnce.mjs); }
run() { timeout 300 python3 packages/components/test/input_at_once.py; }
