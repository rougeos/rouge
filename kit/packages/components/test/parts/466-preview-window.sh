# Preview's new keys under our compositor, with either shortcut key (apps/preview/test/window.py, T3165).
part preview-window 2
build() {
  (cd "$kit/../apps/preview" &&
    timeout 120 node "$cli" build --entry test/window.tsx --css src/app.css --out ../../build/preview-window/app.mjs)
}
run() { timeout 200 python3 ../apps/preview/test/window.py; }
