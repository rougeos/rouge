"""What a person does to an app, and waiting for what follows: keys, typing, clicks. The input is
real, through the session's own virtual keyboard and pointer (input.sh, kitapp.pointer)."""
import os, subprocess, time

from kitapp import Inspect, InspectError, centre, pointer

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


# False in a script that needs the whole of each pause, which then says why.
ENDS_AT_REST = True


def inputs(kind):
    """How many inputs of `kind` have reached each of this script's apps (the inspect request `busy`)."""
    said = {}
    for app in Inspect.met.values():
        try:
            said[app] = app.call("busy", wait=0.2)["inputs"][kind]
        except (OSError, ValueError, KeyError, InspectError):
            pass  # not running, or not yet
    return said


def answered(send, kind, count, pause):
    """`send()`, then the wait for what it does: until `count` more inputs of `kind` have reached an app
    and that app is at rest, and `pause` seconds at the most. All of them when the input reaches none of
    the apps (a shortcut of the compositor's, another program), so a check that nothing happens still
    gives it the time to."""
    if not ENDS_AT_REST:
        send()
        return time.sleep(pause)
    before = inputs(kind)
    send()
    end = time.monotonic() + pause
    while (left := end - time.monotonic()) > 0:
        if app := next((a for a, n in inputs(kind).items() if n >= before.get(a, 0) + count), None):
            try:
                return app.call("idle", wait=left, timeout=left)
            except (OSError, ValueError, InspectError):
                break  # not at rest within the pause, or gone with this input
        time.sleep(0.005)
    time.sleep(max(0, end - time.monotonic()))


def key(*names):
    answered(lambda: subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", *names], check=True, timeout=10), "key_up", len(names), 0.25)


def typed(text):
    answered(lambda: subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "type", text], check=True, timeout=10), "key_up", len(text), 0.3)


def click(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    answered(lambda: pointer("click"), "release", 1, 0.25)


def wait_for(pred, tries=12):
    """`pred()` once it holds, trying for about two seconds (the app's state arrives in a later
    frame than the input that changed it); its last value otherwise."""
    for _ in range(tries):
        v = pred()
        if v:
            return v
        time.sleep(0.15)
    return pred()


def modclick(a, id, mod):
    """A click with a modifier held (`shift`, `ctrl`: Control is the shortcut modifier on Linux)."""
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    held = subprocess.Popen(["wtype", "-M", mod, "-s", "700", "-m", mod])
    time.sleep(0.3)
    pointer("click")
    held.wait(timeout=5)
    time.sleep(0.25)


def chord(mod, k):
    answered(lambda: subprocess.run(["wtype", "-M", mod, "-k", k, "-m", mod], check=True, timeout=10), "key_up", 1, 0.25)
