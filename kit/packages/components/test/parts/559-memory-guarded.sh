# The question when memory runs out, with our compositor and a stand-in for the base's guard
# (apps/shell-questions, T2487 and T1485). UNJUDGED without the compositor's binary, which every shard
# fetches.
part memory-guarded 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 apps/shell-questions/test/memoryGuarded.py; }
