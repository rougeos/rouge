# A dialog with no default button, and one that comes by itself: Return, Escape and clicks before,
# across and after its half second in sight (T2538).
part dialog-unasked 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dialogUnasked.tsx --css app.css --out dist/dialogUnasked.mjs); }
run() { timeout 300 python3 packages/components/test/dialog_unasked.py; }
