# A start that cannot load its app (a missing or unreadable bundle, one that throws while loading,
# in a built app and in dev mode) ends within a second with the path and a failing code (T384), and
# so does one whose first frame never comes: its first render throws, or its own start is rejected
# (T306).
part start-failures 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry startFailure.tsx --css app.css --out dist/startFailure.mjs); }
run() { timeout 300 python3 packages/cli/test/start_failures.py; }
