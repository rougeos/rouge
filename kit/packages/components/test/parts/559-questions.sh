# The system's question about what an app may do in the desktop's one program under our compositor
# (desktop/apps/shell-questions, T1734), over a stand-in of the base's service. UNJUDGED without the
# compositor's binary, which every shard fetches.
part questions 2
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 ../desktop/apps/shell-questions/test/questions.py; }
