# A pinch on the canvas with more steps than can be drawn stops with the fingers, ends at the pinch's
# scale, and draws the entry anew for none of them (T3229). Our compositor only (sway cannot make a
# pinch): UNJUDGED without its binary, FAIL on main.
part canvas-pinch 8
run() { timeout 200 python3 apps/canvas/test/pinch_zoom.py; }
