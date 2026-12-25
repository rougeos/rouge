# A press beside an open menu in an app that is slow to answer, under our compositor: in the menu's
# window, in a surface of its own and out of a bar of the shell, the press that closes the menu
# never reaches what is under it, and one made after it does (T1553).
part slow-press 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry slowPress.tsx --css app.css --out dist/slow_press.mjs); }
run() { timeout 420 python3 packages/components/test/slow_press.py; }
