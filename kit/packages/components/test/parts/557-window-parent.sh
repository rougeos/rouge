# A window that belongs to another program's (`<Window parent isModal>`, T1070), under our compositor:
# it is there with its parent from its first frame, holds it while the app answers, and lets go.
part window-parent 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry windowParent.tsx --css app.css --out dist/windowParent.mjs); }
run() { timeout 240 python3 packages/components/test/window_parent.py; }
