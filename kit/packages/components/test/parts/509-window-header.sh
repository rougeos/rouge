# A window's header under our compositor: the title on the window's center, through a change too,
# with the window's controls under it; presses, keys and the mouse's back and forward buttons (T545).
# UNJUDGED without the compositor's binary.
part window-header 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry windowHeader.tsx --css app.css --out dist/windowHeader.mjs); }
run() { timeout 240 python3 packages/components/test/window_header.py; }
