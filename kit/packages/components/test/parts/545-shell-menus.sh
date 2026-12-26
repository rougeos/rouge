# Menus out of a bar of the shell that never takes the keyboard, under our compositor: each in a
# surface of its own under the bar, picked by keys and by a press, closed by Escape, by a press on
# the window, the title or the bar, moved from title to title by the pointer and by Right, and gone
# with the bar when it is taken away or the scale changes, the keyboard on the window after each
# (T879). UNJUDGED without the compositor's binary.
part shell-menus 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry shellMenus.tsx --css app.css --out dist/shell_menus.mjs); }
run() { timeout 300 python3 packages/components/test/shell_menus.py; }
