# Undo, Redo, Cut, Copy, Paste and Select All from a menu reach the text field with the focus: from
# the menu bar, a submenu, a button's menu and a context menu, drawn in the window and in surfaces of
# their own (T1094).
part edit-menu 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry editMenu.tsx --css app.css --out dist/editMenu.mjs); }
run() { timeout 240 python3 packages/components/test/edit_menu.py; }
