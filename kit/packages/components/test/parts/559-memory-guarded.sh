# The question when memory runs out, with our compositor and a stand-in for the base's guard
# (desktop/apps/shell-questions, T2487 and T1485). UNJUDGED without the compositor's binary, which every shard
# fetches.
part memory-guarded 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/faults.tsx --css src/app.css --out test/app/dist/faults.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-questions/test/memoryGuarded.py; }
