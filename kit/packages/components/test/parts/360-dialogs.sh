# A dialog's controls are large and its title one line; a popover's and the window's controls are
# regular; a size written out wins (T286).
part dialogs 3
run() { timeout 300 python3 packages/components/test/dialogs.py; }
