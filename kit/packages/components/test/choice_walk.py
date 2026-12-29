#!/usr/bin/env python3
"""TEMPORARY (T2623): what Orca says of a choice and of a folder's count, with the order of its events."""
import importlib.util, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
spec = importlib.util.spec_from_file_location("orca_walk", os.environ["ORCA_WALK"])
O = importlib.util.module_from_spec(spec)
spec.loader.exec_module(O)
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402

CTRL, TAB, SHIFT, LOGO, UP, LEFT, RIGHT, DOWN = 29, 15, 42, 125, 103, 105, 106, 108
A, OPEN, BACK = 30, 24, 26


def walk(choice):
    place = tempfile.mkdtemp(prefix="cw-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "walk", "--control",
                             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    control = os.path.join(place, "walk.control")
    app = None
    try:
        wait_for(lambda: os.path.exists(control))
        w = O.Walk(choice, {"WAYLAND_DISPLAY": "walk", "XDG_RUNTIME_DIR": place})
        w.note("(the app starts)")
        app = App(bundle=os.path.join(HERE, "app", "dist", "readerChoice.mjs"), size="700x560", painter="cpu", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "walk", "XDG_CURRENT_DESKTOP": "Rouge", "KIT_CHOICE": choice})
        app.wait_first_frame(30)
        app.wait_sockets()
        time.sleep(3)

        def key(code, held=None):
            if held:
                ask(control, {"cmd": "test_key", "code": held, "state": "press"})
            ask(control, {"cmd": "test_key", "code": code})
            if held:
                ask(control, {"cmd": "test_key", "code": held, "state": "release"})

        def click(item, held=None):
            x, y, wide, high = find(app.tree(), f"choice-{item}")["bounds"]
            at = next(v for v in ask(control, {"cmd": "windows"})["windows"] if v["mapped"])
            if held:
                ask(control, {"cmd": "test_key", "code": held, "state": "press"})
            ask(control, {"cmd": "test_click", "x": int(at["x"] + x + min(wide / 2, 40)), "y": int(at["y"] + y + high / 2)})
            if held:
                ask(control, {"cmd": "test_key", "code": held, "state": "release"})

        nxt, prv = (RIGHT, LEFT) if choice == "grid" else (DOWN, UP)
        for what, act in (("arrow", lambda: key(nxt)), ("arrow 2", lambda: key(prv)),
                          ("shift-arrow", lambda: key(nxt, SHIFT)), ("shift-arrow again", lambda: key(nxt, SHIFT)),
                          ("shift back", lambda: key(prv, SHIFT)), ("command-click takes Change away", lambda: click("change", LOGO)),
                          ("command-click adds it", lambda: click("change", LOGO)), ("select all", lambda: key(A, LOGO)),
                          ("press on Study", lambda: click("study"))):
            w.do(f"CHOICE {what}", act)
        inside = {"study": 1, "change": 5}
        for n, folder in enumerate(["study", "change"] * 3):
            if n:
                w.do("choose the other", lambda: key(prv if folder == "change" else nxt))
            w.do(f"ENTER {folder} ({inside[folder]})", lambda: key(OPEN, LOGO), 3)
            w.do(f"IN {folder} first arrow", lambda: key(nxt))
            w.do(f"BACK from {folder}", lambda: key(BACK, LOGO), 3)
        w.end()
        text = open(w.debug, errors="replace").read()
        shutil.copy(w.debug, os.path.join(O.OUT, f"{choice}.debug.log"))
        marks = re.findall(r"^(\d\d:\d\d:\d\d\.\d+) - (?:vvvvv START (PRIORITY-\d) OBJECT EVENT (\S+)|SPEECH OUTPUT: '(.*?)')", text, re.M)
        for i, (at, what, _) in enumerate(w.steps):
            if what.startswith("ENTER study") or what.startswith("ENTER change"):
                until = w.steps[i + 1][0]
                print(f"TRACE {choice} {what}: " + " > ".join(f"{p[-1]} {e.replace('OBJECT:', '')}" if e else f"SAY {s!r}" for t, p, e, s in marks if at <= t < until), flush=True)
    finally:
        if app:
            app.stop()
        comp.send_signal(signal.SIGTERM)
        comp.wait(10)


for c in sys.argv[1:]:
    try:
        walk(c)
    except Exception as e:  # noqa: BLE001
        print(f"BROKEN {c}: {e!r}", flush=True)
os._exit(0)
