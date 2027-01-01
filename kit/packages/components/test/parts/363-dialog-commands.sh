# An open dialog takes the window's commands: by key and menu item behind it, what goes on (the edit
# keys in its field, Quit), a dialog over a dialog, and what comes back as it closes (T3058).
part dialog-commands 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dialogCommands.tsx --css app.css --out dist/dialogCommands.mjs); }
run() { timeout 240 python3 packages/components/test/dialog_commands.py; }
