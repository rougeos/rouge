# A menu at a small window's bottom right, in the window and in a popup of its own, under our
# compositor on the checks' painter: it leaves the window, keys, the pointer, a press on a row,
# Escape, a press on the window, on the desktop, rows added while open, the window closing with
# it open (T535). The popup's path is UNJUDGED until the backend is built with its
# overlay-surfaces feature (the renderer's proposed popup patches), all of it without the
# compositor's binary.
part overlay-surfaces 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry overlaySurfaces.tsx --css app.css --out dist/overlay_surfaces.mjs); }
run() { OS_PART=1 timeout 300 python3 packages/components/test/overlay_surfaces.py; }
