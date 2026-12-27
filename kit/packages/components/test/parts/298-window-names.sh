# A window that is opened again is where it was, with the size it had: after a close and after the app's
# next start, by its `id` (`<Window id isRestorable>`, T426). The desktop is told which window it is before
# the window's first commit. UNJUDGED without our compositor's binary.
part window-names 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry windowNames.tsx --css app.css --out dist/windowNames.mjs); }
run() { timeout 240 python3 packages/components/test/window_names.py; }
