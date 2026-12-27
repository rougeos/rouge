# A dialog in a window too low for it: the title and the buttons stay in view, what is between them
# scrolls, and the keyboard brings each choice into view (T860).
part dialog-height 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dialogHeight.tsx --css app.css --out dist/dialogHeight.mjs); }
run() { timeout 180 python3 packages/components/test/dialog_height.py; }
