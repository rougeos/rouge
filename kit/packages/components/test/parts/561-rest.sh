# An app at rest gives its empty JavaScript memory back once, and never while the person or a motion
# is at one of its windows, nor while it works (T1086).
part rest 1
build() {
  (cd "$kit/packages/components/test/app" && for name in rest restWindows; do
    timeout 120 node "$cli" build --entry $name.tsx --css app.css --out dist/$name.mjs || exit 1
  done)
}
run() { timeout 240 python3 packages/components/test/rest.py; }
