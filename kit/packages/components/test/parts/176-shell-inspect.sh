# The inspect interface on a shell surface: its tree holds its content, idle, a press, what it
# draws, the errors for what it does not take, and its picture from the display (T543).
part shell-inspect 10
run() { timeout 300 python3 packages/components/test/shell_inspect.py; }
