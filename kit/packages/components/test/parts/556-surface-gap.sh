# What the launcher and the lock screen do to the bar's animation when they share its program, as
# against a program of their own: the longest wait between two of the bar's frames (T808).
part surface-gap 3
build() { (cd "$kit/apps/prototypes/test/app" && timeout 120 node "$cli" build --entry surfaceGap.tsx --css app.css --out dist/surfaceGap.mjs); }
run() { timeout 200 python3 apps/prototypes/test/surface_gap.py; }
