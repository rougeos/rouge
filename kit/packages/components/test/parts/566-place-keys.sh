# Shortcuts on a layout without Latin letters go by the key's place (T1797): Russian, Greek, Hebrew,
# Bulgarian and Bengali under our compositor, in a window, a piece of the shell and a popover. UNJUDGED
# without the compositor's binary, which every shard fetches.
part place-keys 3
build() {
  (cd "$kit/packages/components/test/app" &&
    timeout 120 node "$cli" build --entry placeKeys.tsx --css app.css --out dist/placeKeys.mjs)
}
run() { timeout 500 python3 packages/components/test/place_keys.py; }
