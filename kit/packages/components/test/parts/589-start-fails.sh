# An app that the person opened and that closed before it showed a window, in the desktop's one program
# under our compositor (desktop/apps/shell-questions, T2794), over a stand-in of the service manager.
# UNJUDGED without the compositor's binary, which every shard fetches.
part start-fails 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 250 python3 ../desktop/apps/shell-questions/test/start_fails.py; }
