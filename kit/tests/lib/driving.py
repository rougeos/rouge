"""What a person does to an app, and waiting for what follows: keys, typing, clicks. The input is
real, through the session's own virtual keyboard and pointer (input.sh, kitapp.pointer)."""
import os, subprocess, time

from kitapp import centre, pointer
from reading import chosen, is_menu_row

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


def key(*names):
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", *names], check=True, timeout=10)
    time.sleep(0.25)


def typed(text):
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "type", text], check=True, timeout=10)
    time.sleep(0.3)


def click(a, id):
    chooses = is_menu_row(a.tree(), id)
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer("click")
    if chooses:
        chosen(a, id)
    time.sleep(0.25)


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
    subprocess.run(["wtype", "-M", mod, "-k", k, "-m", mod], check=True, timeout=10)
    time.sleep(0.25)
