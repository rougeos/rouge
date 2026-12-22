# Off-screen pictures: pixels of two trees at two scales, too large, busy; which of the window
# frame's pieces the CPU painter draws (T258).
part pictures 4
run() { timeout 300 python3 packages/components/test/pictures.py; }
