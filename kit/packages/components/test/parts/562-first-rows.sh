# The record of which presented frame first showed which rows (KIT_FIRST_ROWS; T1441): under our
# compositor, in a cold start and a window opened again, rows that are right at once, come later, replace
# an earlier listing or are there with no opacity are told apart; without the variable the display is
# asked about no frame. UNJUDGED without the compositor's binary.
part first-rows 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry firstRows.tsx --css app.css --out dist/firstRows.mjs); }
run() { timeout 240 python3 packages/components/test/first_rows.py; }
