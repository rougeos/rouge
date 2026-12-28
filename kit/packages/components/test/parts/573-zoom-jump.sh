# At no drawn frame is more of a zoom view's content out of the view than its edges allow, in named
# cases and in random ones from a fixed seed (test/zoom_jump.py, T1118). Our compositor only, as
# the pinch's check: UNJUDGED without its binary, FAIL on main.
part zoom-jump 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry zoomJump.tsx --css app.css --out dist/zoomJump.mjs); }
run() { timeout 900 python3 packages/components/test/zoom_jump.py; }
