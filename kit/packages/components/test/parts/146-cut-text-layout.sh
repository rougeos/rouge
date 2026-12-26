# The control that shows a cut name whole changes nothing in the layout around it: a box sized by its
# content, in height or in width, is the same picture with it and without it (T957).
part cut-text-layout 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry cutTextLayout.tsx --css app.css --out dist/cutTextLayout.mjs); }
run() { timeout 120 python3 packages/components/test/cut_text_layout.py; }
