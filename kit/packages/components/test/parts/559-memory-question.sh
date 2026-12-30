# The question when memory runs out in the desktop's one program under our compositor
# (desktop/apps/shell-questions, T2487), over a stand-in for the compositor's lines about it. UNJUDGED without
# the compositor's binary, which every shard fetches.
part memory-question 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell-questions/test/memory.py; }
