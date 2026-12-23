# The compositor ended under an app of ours (SIGTERM, SIGKILL), on both painters, with and without
# our objects on the window's connection: the app ends with a status of its own and a line that
# says why, never a signal or a core (T623). UNJUDGED without the compositor's binary, FAIL on main.
part compositor-gone 2
run() { timeout 900 python3 packages/components/test/compositor_gone.py; }
