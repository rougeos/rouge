# What a context menu around a terminal needs (T2989): a press that the program got opens no menu, the
# selection is told, the menu tells when it opens and closes, and tabs say what chose them.
part terminal-menu 8
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry terminalMenu.tsx --css app.css --out dist/terminalMenu.mjs); }
run() { timeout 240 python3 packages/components/test/terminal_menu.py; }
