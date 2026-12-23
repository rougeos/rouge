# A zoomed page of each kind scrolls to its four edges, keeps the point under the pointer, and a
# scroll during or right after a zoom is not undone (T674).
part canvas-zoom 2
run() { timeout 300 python3 apps/canvas/test/zoom.py; }
