# A window takes the size it is asked, on sway and on our compositor, and a size below its minimum
# is given the minimum and said in its log (T410).
part window-size 2
run() { timeout 180 python3 packages/components/test/window_size.py; }
