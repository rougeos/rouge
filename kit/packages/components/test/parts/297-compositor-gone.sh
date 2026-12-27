# The compositor ended under an app of ours (SIGTERM, SIGKILL), on both painters, with and without
# our objects on the window's connection, and with a window that the desktop knows by name: the app ends with a status of its own and a line that
# says why, never a signal or a core (T623). Also with the compositor ended
# while the app is starting (T1583). UNJUDGED without the compositor's binary, FAIL on main.
part compositor-gone 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry windowNames.tsx --css app.css --out dist/windowNames.mjs); }
run() { timeout 1200 python3 packages/components/test/compositor_gone.py; }
