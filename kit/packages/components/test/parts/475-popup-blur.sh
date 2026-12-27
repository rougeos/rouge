# The blur behind a menu that leaves its window (T1529): our compositor draws it behind the popup, at
# scale 1 and 2, the menu opaque where the blur is off, and what the app told of it, in its own
# requests. UNJUDGED without the compositor's binary.
part popup-blur 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry overlaySurfaces.tsx --css app.css --out dist/overlay_surfaces.mjs); }
run() { OS_PART=1 timeout 420 python3 packages/components/test/popup_blur.py; }
