"""Trial (T1796): a text field of ours, as built today, under our compositor: what Command-C does
to selected text. Run from kit/, in the test session."""
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from compositor import COMPOSITOR, ask as request  # noqa: E402
from kitapp import App  # noqa: E402
from reading import node  # noqa: E402

rt = tempfile.mkdtemp(prefix="t1796-")
env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
env.pop("WAYLAND_DISPLAY", None)
log = open(os.path.join(rt, "compositor.log"), "w")
comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1280x800", "--renderer", "pixman", "--socket", "trial",
                         "--control", "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
ctl = os.path.join(rt, "trial.control")
for _ in range(200):
    if os.path.exists(ctl):
        break
    time.sleep(0.05)


def ask(**req):
    reply = request(ctl, req)
    if not reply.get("ok"):
        raise SystemExit(f"FAIL: the compositor refused {req}: {reply.get('error')}")
    return reply


a = App(bundle=os.path.join(KIT, "packages", "components", "test", "app", "dist", "fieldCaret.mjs"), size="600x720", n=0,
        painter="cpu", cwd=KIT, env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "trial"})
try:
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    w = next(w for w in ask(cmd="windows")["windows"] if w["mapped"])
    x, y, wide, high = node(a, "name")["bounds"]
    ask(cmd="test_click", x=int(w["x"] + x + wide / 2), y=int(w["y"] + y + high / 2))
    CTRL, LOGO, A, B, C, V = 29, 125, 30, 48, 46, 47

    def key(code, held=None):
        if held:
            ask(cmd="test_key", code=held, state="press")
        ask(cmd="test_key", code=code)
        if held:
            ask(cmd="test_key", code=held, state="release")
        time.sleep(0.4)

    def say(what):
        a.inspect.idle(5)
        print(f"{what}: {node(a, 'name').get('value')!r}", flush=True)

    say("at the start")
    key(A, CTRL)
    key(B)
    say("Control-A, then b typed (the input arrives)")
    key(A, CTRL)
    key(C, LOGO)
    say("Control-A, then Command-C")
    key(44, CTRL)
    say("then Control-Z (undo after the loss)")
    key(A, CTRL)
    key(V, LOGO)
    say("Control-A, then Command-V")
    print("PASS: the trial ran to its end")
finally:
    a.stop()
    comp.terminate()
