# Software's keys, pressed in its window: Find, Back, Close Window and Quit, and Command-Q and
# Command-W under our compositor (T3035). That half is UNJUDGED without the compositor's binary.
part software-window 2
build() {
  (cd "$kit/../apps/app-store" &&
    timeout 120 node "$cli" build --entry test/window.tsx --css src/app.css --out ../../build/software-window/app.mjs)
}
run() { timeout 250 python3 ../apps/app-store/test/window.py; }
