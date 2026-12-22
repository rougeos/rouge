# What draws a window, as the inspect reports it and the log says: the GPU (lavapipe here) when it
# is asked for from the first frame, the CPU on the software painter (T042).
part drawn-on 4
run() { timeout 300 python3 packages/components/test/drawn_on.py; }
