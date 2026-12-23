# An app at rest gives its empty JavaScript memory back once, and never while the person or a motion
# is at its window, nor while it works (T1086).
part rest 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rest.tsx --css app.css --out dist/rest.mjs); }
run() { timeout 240 python3 packages/components/test/rest.py; }
