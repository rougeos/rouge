# The message of a click in a window that does not answer, in the desktop's one program under our compositor
# (desktop/apps/shell-questions, T2857), with the compositor's test client and a stand-in of the service
# manager. UNJUDGED without the compositor's binary, which every shard fetches.
part stuck-question 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ ! -x "$kit/target/addon/kit-system-fake-units" ] && command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system -p kit-system-fake-units) || true
  fi
}
run() { timeout 250 python3 ../desktop/apps/shell-questions/test/stuck_question.py; }
