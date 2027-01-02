# An app that needs the computer's commands and is not linked, opened in the desktop's one program under our
# compositor (desktop/apps/shell-questions, D585), over stand-ins of the base's services. UNJUDGED without
# the compositor's binary, which every shard fetches.
part needs-link 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-questions/test/needs_link.py; }
