#!/usr/bin/env python3
"""TEMPORARY (T2635): what Orca says, with its keys from our compositor, and what the app announces."""
import importlib.util, os, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
spec = importlib.util.spec_from_file_location("orca_walk", os.environ["ORCA_WALK"])
O = importlib.util.module_from_spec(spec)
spec.loader.exec_module(O)
from atspi import Client, said  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402

TAB, A, SPACE, SHIFT, LOGO, UP, LEFT, RIGHT, DOWN = 15, 30, 57, 42, 125, 103, 105, 106, 108


def walk(choice, variant, bus_log):
    name = f"{choice}-{variant}"
    place = tempfile.mkdtemp(prefix="so-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_TEST_READER_PID=os.environ["PID_FILE"])
    env.pop("WAYLAND_DISPLAY", None)
    open(os.environ["PID_FILE"], "w").write("1")
    log = open(os.path.join(O.OUT, f"{name}.compositor.log"), "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "walk", "--control",
                             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=log)
    control = os.path.join(place, "walk.control")
    app = w = None
    heard = lambda what: open(bus_log, errors="replace").read().count(f"member={what}")
    try:
        wait_for(lambda: os.path.exists(control))
        app = App(bundle=os.path.join(HERE, "app", "dist", f"saidOnce.{variant}.mjs"), size="700x560", painter="cpu", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "walk", "XDG_CURRENT_DESKTOP": "Rouge", "KIT_CHOICE": choice})
        app.wait_first_frame(30)
        app.wait_sockets()
        time.sleep(2)
        grabs = heard("SetKeyGrabs")
        w = O.Walk(name, {"WAYLAND_DISPLAY": "walk", "XDG_RUNTIME_DIR": place})
        print(f"READER {name}: SetKeyGrabs calls {heard('SetKeyGrabs') - grabs}", flush=True)
        client = Client(app.p.pid)

        def test_key(code, state=None):
            ask(control, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

        def key(code, held=None):
            if held:
                test_key(held, "press")
            test_key(code)
            if held:
                test_key(held, "release")

        def click(node, held=None):
            x, y, wide, high = find(app.tree(), node)["bounds"]
            at = next(v for v in ask(control, {"cmd": "windows"})["windows"] if v["mapped"])
            if held:
                test_key(held, "press")
            ask(control, {"cmd": "test_click", "x": int(at["x"] + x + min(wide / 2, 40)), "y": int(at["y"] + y + high / 2)})
            if held:
                test_key(held, "release")

        def step(what, act):
            before = heard("KeyEvent")
            with client.events() as e:
                w.do(what, act)
            w.steps[-1][1] = f"{what} | KeyEvent {heard('KeyEvent') - before} | announced {said(e.lines)}"

        step("Tab (to the button before)", lambda: key(TAB))
        if choice == "segmented":
            for what, act in (("Tab into the control", lambda: key(TAB)), ("Right", lambda: key(RIGHT)), ("Space on the second", lambda: key(SPACE)),
                              ("Right again", lambda: key(RIGHT)), ("Space on the third", lambda: key(SPACE)), ("Space on it again", lambda: key(SPACE)),
                              ("Left", lambda: key(LEFT)), ("Left again", lambda: key(LEFT)), ("Space on the first", lambda: key(SPACE)),
                              ("pointer press on the third", lambda: click("view-month")), ("Shift-Tab out", lambda: key(TAB, SHIFT)), ("Tab back", lambda: key(TAB))):
                step(what, act)
        else:
            ahead, back = (RIGHT, LEFT) if choice == "grid" else (DOWN, UP)
            for what, act in (("Tab into it, nothing chosen", lambda: key(TAB)), ("arrow", lambda: key(ahead)), ("arrow 2", lambda: key(ahead)), ("arrow back", lambda: key(back)),
                              ("Shift-arrow out", lambda: key(ahead, SHIFT)), ("Shift-arrow back", lambda: key(back, SHIFT)), ("Shift-arrow out", lambda: key(ahead, SHIFT)),
                              ("Shift-arrow out further", lambda: key(ahead, SHIFT)),
                              ("Command-press takes Alpha away", lambda: click("choice-alpha", LOGO)), ("Command-press adds Alpha", lambda: click("choice-alpha", LOGO)),
                              ("Command-press adds Echo", lambda: click("choice-echo", LOGO)), ("Command-press takes Echo away", lambda: click("choice-echo", LOGO)),
                              ("Select All", lambda: key(A, LOGO)), ("Select All again", lambda: key(A, LOGO)),
                              ("plain press on Bravo (from all)", lambda: click("choice-bravo")), ("plain press on Delta", lambda: click("choice-delta")),
                              ("Shift-press on Bravo (a range)", lambda: click("choice-bravo", SHIFT)), ("plain arrow from a range", lambda: key(ahead)),
                              ("Shift-arrow out", lambda: key(ahead, SHIFT)), ("Shift-Tab out", lambda: key(TAB, SHIFT)), ("Tab into it, two chosen", lambda: key(TAB))):
                step(what, act)
        w.end()
    finally:
        if w:
            import shutil
            shutil.copy(w.debug, os.path.join(O.OUT, f"{name}.debug.log"))
        if app:
            app.stop()
        comp.send_signal(signal.SIGTERM)
        comp.wait(10)


try:
    walk(*sys.argv[1:])
except Exception as e:  # noqa: BLE001
    import traceback
    print(f"BROKEN {sys.argv[1:]}: {traceback.format_exc()[-900:]}", flush=True)
os._exit(0)
