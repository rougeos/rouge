# A change made with `instantly` beside an ordinary one, in one frame: the one lands at once and the other
# moves, in the app's own window, in a second one, and in one handler (T2394).
part instantly 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry instantly.tsx --css app.css --out dist/instantly.mjs); }
run() { timeout 200 python3 packages/components/test/instantly.py; }
