# A one-off walk of "Busy tabs: Try it" (T3159) with a real pointer.
import os, subprocess, sys, time, traceback
from pathlib import Path
root = Path(__file__).resolve().parents[3]
kit = root / "kit"
sys.path.insert(0, str(kit / "tests" / "lib"))
from kitapp import App, centre, pointer
from driving import click, key
from reading import walk

out = Path(os.environ["KIT_JOB_FILES"])
bundle = root / "build" / "try-canvas.mjs"
bundle.parent.mkdir(exist_ok=True)
subprocess.run(["node", "--input-type=module", "-e",
    "import {bundleCanvas} from './packages/canvas/node/snapshot.mjs'; await bundleCanvas(['../apps/terminal'], process.argv[1]); process.exit(0)",
    str(bundle)], cwd=kit, check=True, timeout=180)
env = {"KIT_LANG": "en", "KIT_CANVAS_MODE": "snapshot", "KIT_CANVAS_ONLY": "Busy tabs: Try it", "KIT_CANVAS_ONE_PER_FILE": "", "KIT_CANVAS_NOW": "", "KIT_CANVAS_HELD": "1"}
app = App(bundle=str(bundle), cwd=str(root / "apps" / "terminal"), size="1100x900", env=env)
failed = []

def drawn(id):
    try:
        return app.inspect.drawn(id)
    except Exception:
        return None

def opacity(id):
    d = drawn(id)
    return None if not d else round(d.get("opacity", 1), 2)

def check(name, ok, *said):
    print("PASS" if ok else "FAIL", name, *said, flush=True)
    if not ok:
        failed.append(name)

def shot(step):
    app.inspect.snapshot(str(out / f"{step}.png"))

def over(id):
    x, y = centre(app, id)
    pointer("move", int(x), int(y))
    time.sleep(0.5)

def away():
    over("busy-reduced")

def marks():
    return [t for t in ("shell", "build", "agent", "server") if drawn(f"terminal-busy-{t}")]

def states(tab):
    return f"mark box {opacity(f'terminal-tabs-{tab}-trailing')}, cross {opacity(f'terminal-tabs-{tab}-cross')}"

def run(ms):
    click(app, f"busy-run-{ms}")
    t0, on, off = time.time(), None, None
    while time.time() - t0 < ms / 1000 + 2.5:
        seen = drawn("terminal-busy-shell")
        at = round(time.time() - t0, 2)
        if seen and on is None: on = at
        if not seen and on is not None and off is None: off = at
        time.sleep(0.03)
    return on, off

try:
    app.wait_first_frame(); app.wait_sockets(); app.inspect.idle(5); time.sleep(1)
    app.action("snap-start"); time.sleep(4)
    check("start", marks() == ["build", "agent"], marks()); shot("1-start")
    for tab in ("build", "agent"):
        over(f"terminal-tabs-{tab}")
        check(f"pointer-{tab}", opacity(f"terminal-tabs-{tab}-trailing") == 0 and opacity(f"terminal-tabs-{tab}-cross") == 1, states(tab))
        shot(f"2-pointer-{tab}")
    away()
    check("pointer-gone", opacity("terminal-tabs-build-trailing") == 1 and opacity("terminal-tabs-build-cross") == 0, states("build"))
    check("run-0.3", run(300)[0] is None)
    check("run-0.9", run(900)[0] is None)
    on, off = run(1200); check("run-1.2", on and off and off - on > 0.85, on, off)
    on, off = run(4000); check("run-4", on and off and on < 1.5, on, off)
    click(app, "busy-set-agent-waiting"); away(); time.sleep(1.6)
    check("agent-waits", marks() == ["build"], marks()); shot("3-agent-waits")
    click(app, "busy-set-log-command"); away(); time.sleep(1.6)
    check("one-pane", marks() == ["build", "server"], marks())
    click(app, "terminal-tabs-server"); time.sleep(0.5); away()
    check("in-front", marks() == ["build", "server"], marks()); shot("4-one-pane-in-front")
    lows = []
    t0 = time.time()
    while time.time() - t0 < 6:
        lows.append(opacity("terminal-busy-server")); time.sleep(0.04)
    lows = [v for v in lows if v is not None]
    check("moves", min(lows) < 0.4 and max(lows) == 1, min(lows), max(lows))
    click(app, "busy-reduced"); time.sleep(1)
    f0 = app.inspect.frames(); lows = []
    time.sleep(6); f1 = app.inspect.frames()
    check("reduced-still", marks() == ["build", "server"] and opacity("terminal-busy-server") == 1, "frames in 6 s:", f0, f1); shot("5-reduce-motion")
    app.inspect.call("appearance", dark=True); time.sleep(0.6); shot("6-dark")
    over("terminal-tabs-build"); shot("7-dark-pointer"); away()
    click(app, "busy-look-ring"); time.sleep(0.6); shot("8-dark-ring-reduced")
    click(app, "busy-reduced"); app.inspect.call("appearance", dark=False); time.sleep(0.6); shot("9-ring")
    click(app, "busy-look-dot")
    click(app, "terminal-tabs-build-close"); time.sleep(1.2); away()
    check("closed", not drawn("terminal-tabs-build") and marks() == ["server"], marks()); shot("10-closed")
    click(app, "terminal-tabs-new"); time.sleep(1.2); shot("11-new")
except Exception as e:
    traceback.print_exc(); failed.append("walk"); shot("failed")
    print([n["id"] for n in walk(app.tree()) if n.get("id")][:150])
finally:
    app.stop()
sys.exit(1 if failed else 0)
