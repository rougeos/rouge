# Under our compositor, a drag of a shaped window's bar right after a click the app is slow to
# answer moves the window as far as the same drag alone, and once (T444). UNJUDGED without the
# compositor's binary.
part held-bar 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry heldBar.tsx --css app.css --out dist/heldBar.mjs); }
run() { timeout 300 python3 packages/components/test/held_bar.py; }
