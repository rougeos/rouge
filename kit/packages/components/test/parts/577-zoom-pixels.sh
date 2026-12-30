# A zoom view's picture is painted where the view reports it, read from the screen at scales 1, 1.5
# and 2 (test/zoom_pixels.py, T1118). Our compositor only, as the pinch's check: UNJUDGED without its
# binary, FAIL on main.
part zoom-pixels 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry zoomPixels.tsx --css app.css --out dist/zoomPixels.mjs); }
run() { timeout 400 python3 packages/components/test/zoom_pixels.py; }
