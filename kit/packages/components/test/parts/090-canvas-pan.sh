# The code example pages move under two fingers from anywhere on them, in the owner's window
# size; a long line still scrolls inside its code view (T159).
part canvas-pan 3
run() { timeout 300 python3 apps/canvas/test/pan.py; }
