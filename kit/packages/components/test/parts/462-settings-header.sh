# Settings on our compositor: a page's header lies over the bar that moves the window, and its Back
# button keeps its press (T3013). UNJUDGED without the compositor's binary, FAIL on main.
part settings-header 2
build() {
  (cd "$kit/../apps/settings" &&
    timeout 120 node "$cli" build --entry test/header.tsx --css src/app.css --out ../../build/settings-header/app.mjs)
}
run() { timeout 200 python3 ../apps/settings/test/header.py; }
