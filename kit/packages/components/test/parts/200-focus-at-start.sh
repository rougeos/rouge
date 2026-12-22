# A field that asks for the focus at start has it once its window is active, in the first frame
# or mounted later, under sway and under our compositor (UNJUDGED without its binary) (T353).
part focus-at-start 2
run() { timeout 480 python3 packages/components/test/focus_at_start.py; }
