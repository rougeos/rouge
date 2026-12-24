part assistive 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowCount.tsx --css app.css --out dist/rowCount.mjs); }
run() { timeout 300 python3 packages/components/test/assistive.py; }
