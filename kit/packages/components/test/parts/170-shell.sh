# Shell surfaces: a background, a bar that reserves its height, an overlay presses go through, a
# panel that holds the keyboard while shown, the window's app id (T242).
part shell 3
run() { timeout 300 python3 packages/components/test/shell.py; }
