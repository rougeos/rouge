# At no drawn frame is more of a zoom view's content out of the view than its edges allow, in named
# cases and in 40 random ones from a fixed seed (test/zoom_jump.py, T1118; how to run more:
# docs/zoom.md). Our compositor only, as the pinch's check: UNJUDGED without its binary, FAIL on main.
# It takes about 220 s on the runners of both architectures.
part zoom-jump 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry zoomJump.tsx --css app.css --out dist/zoomJump.mjs); }
run() { timeout 600 python3 packages/components/test/zoom_jump.py; }
