# A finger scroll under our compositor, at scale 1 and 2, moves a list by exactly the points the
# compositor sent, and a wheel click by the renderer's line (T369). UNJUDGED without the
# compositor's binary, FAIL on main.
part scroll-points 2
run() { timeout 300 python3 packages/components/test/scroll_points.py; }
