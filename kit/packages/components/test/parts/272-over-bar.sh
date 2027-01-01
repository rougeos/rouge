# A control drawn over a bar that moves the window keeps its press on our compositor, wherever it
# is in the tree, and what is drawn under the bar does not (T3014). UNJUDGED without the
# compositor's binary, FAIL on main.
part over-bar 2
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry overBar.tsx --css app.css --out dist/overBar.mjs)
}
run() { timeout 250 python3 packages/components/test/over_bar.py; }
