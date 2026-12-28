# The system's question about what an app may do in the desktop's one program under our compositor
# (apps/shell-questions, T1734), over a stand-in of the base's service. UNJUDGED without the
# compositor's binary, which every shard fetches.
part questions 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 apps/shell-questions/test/questions.py; }
