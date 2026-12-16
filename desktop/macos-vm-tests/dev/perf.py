#!/usr/bin/env python3
"""Frame rates and CPU with a visible, active window, in the macOS test VM (Apple's paravirtual
Metal device; the figures compare the frameworks with each other on this machine only).

Frames: Rune and the React demo from Rune's inspect socket frame counter ("hello"); Native Shell
from its own performance monitor (NSH_FPS=1), whose panel is read through accessibility.
CPU: the whole process's CPU time (ps), before and after, for every app alike.

    perf.py [scenario ...]    results appended to ~/rouge-test/results/perf/perf.jsonl
"""
import json, os, re, socket, statistics, subprocess, sys, time

T = os.path.expanduser("~/rouge-test")
VMT = os.path.join(T, "bin", "vmt")
APP = os.path.join(T, "dev", "vm-app.sh")
OUT = os.path.join(T, "results", "perf")
os.makedirs(OUT, exist_ok=True)
SOCK = os.path.join(T, "tmp", "inspect.sock")
FULL = "1920x1130"


def sh(*a, env=None, timeout=60):
    return subprocess.run(list(a), capture_output=True, text=True, env=env, timeout=timeout).stdout


def start(app, screen, size="1000x760", extra=()):
    if os.path.exists(SOCK):
        os.remove(SOCK)
    e = dict(os.environ)
    if app.startswith("rune") or app.startswith("react"):
        e["INSPECT"] = SOCK
    args = [APP, "start", app, screen, f"DEMO_SIZE={size}"] + list(extra)
    if app == "nsh":
        args.append("NSH_FPS=1")
    r = sh(*args, env=e).split()
    pid, wid, x, y, w, h = (int(v) for v in r[:6])
    time.sleep(2.0)
    return {"pid": pid, "wid": wid, "x": x, "y": y, "w": w, "h": h, "app": app}


def stop():
    sh(APP, "stop")


def cpu_s(pid):
    t = sh("ps", "-o", "time=", "-p", str(pid)).strip()
    if not t:
        return None
    m = re.match(r"(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)", t)
    h, mi, s = m.groups()
    return (int(h or 0) * 3600) + int(mi) * 60 + float(s)


def frames(a):
    if a["app"] == "nsh":
        return None
    try:
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(3)
        s.connect(SOCK)
        s.sendall(b'{"jsonrpc":"2.0","id":1,"method":"hello"}\n')
        buf = b""
        while b"\n" not in buf:
            c = s.recv(65536)
            if not c:
                break
            buf += c
        s.close()
        return json.loads(buf.split(b"\n")[0])["result"]["frame"]
    except Exception:  # noqa: BLE001
        return None


def nsh_panel(a):
    """The NSH performance monitor's readings, from its panel's text through accessibility."""
    txt = sh(VMT, "texts", str(a["pid"]), "30")
    return " | ".join(l.strip() for l in txt.splitlines() if re.search(r"FPS|fps|CPU|ms|MB|MAX|frame", l))[:600]


def measure(a, seconds, action=None):
    f0, c0, t0 = frames(a), cpu_s(a["pid"]), time.time()
    if action:
        action()
    rest = seconds - (time.time() - t0)
    if rest > 0:
        time.sleep(rest)
    f1, c1, t1 = frames(a), cpu_s(a["pid"]), time.time()
    dt = t1 - t0
    r = {"seconds": round(dt, 2), "cpu_pct": round(100 * (c1 - c0) / dt, 1) if c0 is not None and c1 is not None else None,
         "cpu_ms": round(1000 * (c1 - c0), 1) if c0 is not None and c1 is not None else None}
    if f0 is not None and f1 is not None:
        r["frames"] = f1 - f0
        r["fps"] = round((f1 - f0) / dt, 1)
    if a["app"] == "nsh":
        r["nsh_monitor"] = nsh_panel(a)
    return r


def emit(rec):
    rec["time"] = time.strftime("%H:%M:%S")
    rec["load"] = [round(x, 2) for x in os.getloadavg()]
    with open(os.path.join(OUT, "perf.jsonl"), "a") as f:
        f.write(json.dumps(rec) + "\n")
    print(json.dumps(rec), flush=True)


def gesture(a, name):
    fx = sh(VMT, "find", str(a["pid"]), "Row 1").splitlines()
    m = re.search(r"frame=\((-?\d+),", fx[0]) if fx else None
    x = int(m.group(1)) + 40 if m else a["x"] + a["w"] // 3
    sh(VMT, "scroll", name, str(x), str(a["y"] + a["h"] // 2))


def ax_press(a, key):
    return lambda: sh(VMT, "act", str(a["pid"]), key, "AXPress")


def run(name, app, screen, seconds=4.0, size="1000x760", extra=(), action=None, runs=2, settle=0.0):
    for i in range(runs):
        a = start(app, screen, size, extra)
        time.sleep(settle)
        act = action(a) if action else None
        r = measure(a, seconds, act)
        emit({"scenario": name, "app": app, "screen": screen, "size": size, "run": i, **r})
        stop()
        time.sleep(0.5)


def repeat(fn, n, period):
    def go():
        for _ in range(n):
            fn()
            time.sleep(period)
    return go


SCEN = {
    # continuous animation with a backdrop blur over it
    "anim": lambda: [run("anim+blur", "rune", "visual", extra=["DEMO_SPIN=1"]),
                     run("anim+blur", "react", "motion"),
                     run("anim+blur", "nsh", "visuals")],
    "anim-full": lambda: [run("anim+blur", "rune", "visual", size=FULL, extra=["DEMO_SPIN=1"]),
                          run("anim+blur", "react", "motion", size=FULL),
                          run("anim+blur", "nsh", "visuals", size=FULL)],
    "anim-noblur": lambda: [run("anim, no blur", "rune", "visual", extra=["DEMO_SPIN=1", "DEMO_NOBLUR=1"])],
    # a spring: Rune's demo springs once a second by itself; NSH's sheet is pressed once a second
    "spring": lambda: [run("spring", "rune", "visual", extra=["DEMO_AUTO=spring", "DEMO_AUTO_PERIOD=1.0"]),
                       run("spring", "nsh", "motion", action=lambda a: repeat(ax_press(a, "m-sheet"), 4, 0.9))],
    # scrolling the large list with a real flick (coasting)
    "scroll": lambda: [run("scroll flick", "rune", "big", seconds=3, action=lambda a: (lambda: gesture(a, "flick-mid"))),
                       run("scroll flick", "react", "big", seconds=3, action=lambda a: (lambda: gesture(a, "flick-mid"))),
                       run("scroll flick", "nsh", "basics", seconds=3, action=lambda a: (lambda: gesture(a, "flick-mid")))],
    "scroll-full": lambda: [run("scroll flick", "rune", "big", seconds=3, size=FULL, action=lambda a: (lambda: gesture(a, "flick-mid"))),
                            run("scroll flick", "react", "big", seconds=3, size=FULL, action=lambda a: (lambda: gesture(a, "flick-mid"))),
                            run("scroll flick", "nsh", "basics", seconds=3, size=FULL, action=lambda a: (lambda: gesture(a, "flick-mid")))],
    # idle, window visible and active
    "idle": lambda: [run("idle", app, sc, seconds=6, settle=2) for app, sc in [("rune", "tasks"), ("react", "tasks"), ("nsh", "tasks")]],
    # a task toggled through accessibility (one-row change), CPU over 1 s
    "toggle": lambda: [run("task toggle", "rune", "tasks", seconds=1.0, settle=2, runs=3, action=lambda a: ax_press(a, "check-1")),
                       run("task toggle", "react", "tasks", seconds=1.0, settle=2, runs=3, action=lambda a: ax_press(a, "check-3")),
                       run("task toggle", "nsh", "tasks", seconds=1.0, settle=2, runs=3, action=lambda a: ax_press(a, "task-1-done"))],
    # the cost of N text fields on one screen: CPU over a flick of the screen, after settling
    "fields": lambda: [run(f"fields {n} {kind}", app, sc, seconds=3, settle=1, runs=1, extra=ex,
                           action=lambda a: (lambda: sh(VMT, "scroll", "flick-mid", str(a["x"] + a["w"] // 2), str(a["y"] + a["h"] // 2))))
                       for n in (1, 20, 200)
                       for kind, app, sc, ex in [("hosted", "rune-hosted", "many", [f"DEMO_FIELDS={n}"]),
                                                 ("rune-drawn", "rune", "many", [f"DEMO_FIELDS={n}", "DEMO_MANY_RUNE=1"]),
                                                 ("nsh", "nsh", "fields", [f"DEMO_FIELDS={n}"])]],
}

if __name__ == "__main__":
    for s in sys.argv[1:] or list(SCEN):
        SCEN[s]()
    stop()
