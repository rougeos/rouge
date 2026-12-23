# A window that belongs to another program's (`<Window parent isModal>`, T1070), under our compositor:
# it is there with its parent from its first frame, holds it while the app answers, and lets go. With
# the dialog of a file app as an example: the focus in its list, and Escape for Quick Look first.
part window-parent 2
build() {
  (cd "$kit/packages/components/test/app" && for a in windowParent fileDialog; do timeout 120 node "$cli" build --entry $a.tsx --css app.css --out dist/$a.mjs || exit 1; done)
}
run() { timeout 240 python3 packages/components/test/window_parent.py; }
