# Preview's window takes its picture's size, and the same one each time, at rest and with every
# processor busy (T3150). The window check's own run is ten starts each; here, three.
part preview-window 9
build() {
  (cd "$kit/../apps/preview" && timeout 120 node "$cli" build --out ../../build/preview-window/app.mjs)
}
run() { PREVIEW_STARTS=3 timeout 250 python3 ../apps/preview/test/window.py; }
