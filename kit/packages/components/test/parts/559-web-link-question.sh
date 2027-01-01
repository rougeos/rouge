# The question whether a web page's link may open an app, in the desktop's one program under our compositor
# (desktop/apps/shell-questions, T2813), over a stand-in of the portal's socket. UNJUDGED without the
# compositor's binary, which every shard fetches.
part web-link-question 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-questions/test/web_link_question.py; }
