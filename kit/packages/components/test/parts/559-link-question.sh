# The question whether an app may be linked to a development environment, in the desktop's one program
# under our compositor (desktop/apps/shell-questions, T2357), over a stand-in of the environments service.
# UNJUDGED without the compositor's binary, which every shard fetches.
part link-question 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-questions/test/link_question.py; }
