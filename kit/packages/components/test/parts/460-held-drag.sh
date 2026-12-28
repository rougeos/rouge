# A drag whose every motion sends the app an event, with the input hold and without it: the knob
# never jumps, a release made during a stall is not lost, and the release's delay (T444).
part held-drag 10
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry backToBack.tsx --css app.css --out dist/backToBack.mjs); }
run() { timeout 300 python3 packages/components/test/held_drag.py; }
