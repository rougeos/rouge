# The desktop's painter against our compositor, at scale 1 and 2: pieces read back, refusals on
# our side, sets (T258). UNJUDGED without the compositor's binary, FAIL on main.
part painter 2
run() { timeout 300 python3 packages/components/test/painter.py; }
