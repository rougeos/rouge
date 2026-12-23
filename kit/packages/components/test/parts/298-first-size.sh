# A window that takes its size from its document and makes a picture at the size it is shown
# (useViewSize): the app is told that size alone, and makes one picture (T865).
part first-size 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstSize.tsx --css app.css --out dist/firstSize.mjs); }
run() { timeout 240 python3 packages/components/test/first_size.py; }
