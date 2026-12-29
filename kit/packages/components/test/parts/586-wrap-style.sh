# Text that asks for lines of about equal length, or for no short last line, breaks where it must, at
# every width and while its box is resized (T1602).
part wrap-style 3
run() { timeout 120 python3 packages/components/test/wrap_style.py; }
