# An app's window shape against our compositor, at scale 1 and 2: the region, the controls and
# the radius declared, a stopped app moved by its region, the probe's bound (T258). UNJUDGED
# without the compositor's binary, FAIL on main.
part shape 2
run() { timeout 300 python3 packages/components/test/shape.py; }
