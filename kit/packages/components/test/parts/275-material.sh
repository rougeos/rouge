# An app's window material against our compositor, at scale 1 and 2: the frame's rectangle told,
# translucent: following the compositor's answer on and off, the rectangle after a resize, and
# nothing asked elsewhere (T530); the frame's background painted by the compositor, with the
# wallpaper's color, and by the app while it moves on a curve (T815). UNJUDGED without the
# compositor's binary, FAIL on main.
part material 2
run() { timeout 300 python3 packages/components/test/material.py; }
