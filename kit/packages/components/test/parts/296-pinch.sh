# Two fingers that spread or close on the touchpad zoom an app: `onZoom` gets the pinch (T1025).
# Our compositor only (sway cannot make a pinch): UNJUDGED without its binary, FAIL on main.
part pinch 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry pinch.tsx --css app.css --out dist/pinch.mjs); }
run() { timeout 120 python3 packages/components/test/pinch.py; }
