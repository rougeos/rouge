# A window opens at the size the person left it (`<Window initialSize onResizeEnd>`): told once, when
# they let go of its edge, and given back to the next window, in the same process or another (T565).
part kept-size 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry keptSize.tsx --css app.css --out dist/keptSize.mjs); }
run() { timeout 240 python3 packages/components/test/kept_size.py; }
