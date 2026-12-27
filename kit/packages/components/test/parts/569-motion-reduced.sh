# Reduce Motion, the desktop's own setting switched while an app runs: travel (`motion-move`) fades
# in at its new place, and the app is told (T1724).
part motion-reduced 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry motionReduced.tsx --css app.css --out dist/motion_reduced.mjs); }
run() { timeout 300 python3 packages/components/test/motion_reduced.py; }
