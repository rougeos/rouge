# A list whose selection its app gives: the arrows go on from the row it selected, at opening and
# after the app selects another, and the keyboard's focus shows on that row (T763).
part given-selection 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry givenSelection.tsx --css app.css --out dist/givenSelection.mjs); }
run() { timeout 120 python3 packages/components/test/given_selection.py; }
