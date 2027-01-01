part assistive 4
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/launcherHeard.tsx --css src/app.css --out test/app/dist/launcherHeard.mjs) &&
    (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowCount.tsx --css app.css --out dist/rowCount.mjs) &&
    (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry readerChoice.tsx --css app.css --out dist/readerChoice.mjs)
}
run() { timeout 300 python3 packages/components/test/assistive.py; }
