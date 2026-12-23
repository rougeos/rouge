# A click held behind a slow answer, then a flick at once: the click lands on the row it was made
# on, and the flick glides as far as an unheld one (T444).
part held-scroll 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry heldScroll.tsx --css app.css --out dist/heldScroll.mjs); }
run() { timeout 300 python3 packages/components/test/held_scroll.py; }
