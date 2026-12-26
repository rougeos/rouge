"""Trial (T1796): two GTK 4 windows under our compositor, patched to give Command as Control to
the one named org.trial.Other. Does it copy, and what happens to a key held over a change of
window. Run from kit/: python3 trial-t1796/gtk.py TOOLKITS_ROOT COMPOSITOR"""
import json
import os
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "desktop", "compositor", "test", "toolkits"))
import toolkits  # noqa: E402

root, binary = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
rt = tempfile.mkdtemp(prefix="t1796-")
env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_TRIAL_COMMAND="1")
env.pop("WAYLAND_DISPLAY", None)
log = open(os.path.join(rt, "compositor.log"), "w")
comp = subprocess.Popen([binary, "--headless", "--size", "1280x800", "--socket", "toolkits", "--control",
                         "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
path = os.path.join(rt, "toolkits.control")
for _ in range(200):
    if os.path.exists(path):
        break
    time.sleep(0.05)
ctl = toolkits.Control(path)
LINES = []


def ask(**req):
    reply = ctl.ask(req)
    if not reply.get("ok"):
        raise SystemExit(f"FAIL: the compositor refused {req}: {reply.get('error')}")
    return reply


def read(name, stream):
    for line in stream:
        LINES.append(f"{name}: {line.decode().strip()}")


def windows():
    return {w["app_id"]: w for w in ask(cmd="windows")["windows"] if w["mapped"]}


apps = []
for name in ("org.trial.Ours", "org.trial.Other"):
    p = subprocess.Popen([sys.executable, os.path.join(HERE, "entry.py"), name],
                         env=toolkits.client_env(root, rt, []), stdout=subprocess.PIPE,
                         stderr=open(os.path.join(rt, name + ".log"), "w"))
    apps.append(p)
    threading.Thread(target=read, args=(name.split(".")[-1], p.stdout), daemon=True).start()
    for _ in range(600):
        if name in windows():
            break
        time.sleep(0.05)
    time.sleep(1)


def click(name):
    """A click in a part of the named window that no other covers."""
    w = windows()[name]
    others = [o for n, o in windows().items() if n != name]
    for fx, fy in ((0.5, 0.75), (0.05, 0.9), (0.95, 0.9), (0.05, 0.5), (0.95, 0.5), (0.5, 0.95)):
        x, y = w["x"] + w["width"] * fx, w["y"] + w["height"] * fy
        if not any(o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"] for o in others):
            ask(cmd="test_click", x=int(x), y=int(y))
            time.sleep(0.4)
            if not windows()[name]["focused"]:
                raise SystemExit(f"FAIL: {name} did not get the keyboard")
            return
    # The one on top covers it where we looked: say so.
    ask(cmd="test_click", x=int(w["x"] + 8), y=int(w["y"] + 8))
    time.sleep(0.4)
    if not windows()[name]["focused"]:
        raise SystemExit(f"FAIL: {name} did not get the keyboard: {windows()}")


CODES = {"a": 30, "b": 48, "c": 46, "v": 47, "d": 32, "e": 18, "right": 106, "cmd": 125}


def down(k):
    ask(cmd="test_key", code=CODES[k], state="press")
    time.sleep(0.15)


def up(k):
    ask(cmd="test_key", code=CODES[k], state="release")
    time.sleep(0.15)


def tap(k):
    down(k)
    up(k)


def step(title):
    time.sleep(0.6)
    for line in LINES:
        print("   ", line)
    LINES.clear()
    print(f"== {title}", flush=True)


print("windows:", {n: (w["x"], w["y"], w["width"], w["height"]) for n, w in windows().items()})
step("1. the input arrives: abc typed into Other")
click("org.trial.Other")
for k in "abc":
    tap(k)
step("2. Command-A, Command-C, Right, Command-V in Other (expect abcabc)")
down("cmd")
tap("a")
tap("c")
up("cmd")
tap("right")
down("cmd")
tap("v")
up("cmd")
step("3. Command held in Other, the pointer moves the keyboard to Ours, V, release, D")
click("org.trial.Other")
down("cmd")
click("org.trial.Ours")
tap("v")
up("cmd")
tap("d")
step("4. back to Other: E (no modifier may be left)")
click("org.trial.Other")
tap("e")
step("5. Command held in Ours, the keyboard moves to Other, V (the reverse)")
click("org.trial.Ours")
down("cmd")
click("org.trial.Other")
tap("v")
up("cmd")
tap("d")
step("6. Command-V in Ours, not swapped (Ours sees Super, and GTK does nothing with it)")
click("org.trial.Ours")
down("cmd")
tap("v")
up("cmd")
step("end")
for p in apps + [comp]:
    p.terminate()
print("PASS: the trial ran to its end")
