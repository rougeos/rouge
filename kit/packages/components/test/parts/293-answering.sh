# An app whose code is stuck, under our compositor: it is found not answering, is shown so once, by its
# own window, which can still be closed; one that is loading or slow is not (T662). UNJUDGED without the
# compositor's binary.
part answering 2
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry lifetime.tsx --css app.css --out dist/lifetime.mjs \
    && timeout 120 node "$cli" build --entry severalWindows.tsx --css app.css --out dist/severalWindows.mjs)
}
run() { timeout 240 python3 packages/components/test/answering.py; }
