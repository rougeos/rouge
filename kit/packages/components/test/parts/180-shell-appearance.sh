# The system's appearance on a shell surface beside a window: light, dark, a change while shown, an
# answer after the show, no answer, under a stand-in Settings portal (T330).
part shell-appearance 3
run() { timeout 300 python3 packages/components/test/shell_appearance.py; }
