# `chooseFolder`'s window (T2943), under our compositor with a pretend portal: the dialog is asked over
# the window with the keyboard, else the one used last; a window that closes takes its request along.
part folder-choice 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry folderChoice.tsx --css app.css --out dist/folderChoice.mjs); }
run() { timeout 240 python3 packages/components/test/folder_choice.py; }
