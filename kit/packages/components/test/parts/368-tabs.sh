# The tabs: input, closing and the focus, scrolling, resizing, names, a screen reader and right to left (T2814).
part tabs 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry tabs.tsx --css app.css --out dist/tabs.mjs); }
run() { timeout 600 python3 packages/components/test/tabs.py; }
