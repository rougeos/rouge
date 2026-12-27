# A press held still, on a part of a template list's row and on an element outside a list (T872).
part long-press 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry longPress.tsx --css app.css --out dist/longPress.mjs); }
run() { timeout 120 python3 packages/components/test/long_press.py; }
