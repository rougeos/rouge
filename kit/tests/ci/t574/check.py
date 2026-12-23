"""T574: an app that runs without a window, in the unit kit-react writes, under a real user manager:
it follows the graphical session, and a launch opens its window after the compositor was killed and
came back four times within a minute.

  check.py REPO COMPOSITOR LAUNCHER   (XDG_RUNTIME_DIR: the manager's)

The compositor's unit has the shape of specs/34-session.md, section 3, but no start limit of its own:
with that limit the session ends at the fourth death in a minute, and there is nothing to launch in."""
import json, os, shutil, signal, socket, subprocess, sys, time

REPO, COMPOSITOR, LAUNCHER = sys.argv[1:4]
RT, HOME, ID = os.environ["XDG_RUNTIME_DIR"], os.path.expanduser("~"), "com.rougeos.Files"
UNITS, BUS = f"{HOME}/.config/systemd/user", f"{HOME}/.local/share/dbus-1/services"
APP, COMP, SOCK = f"app-{ID}.service", "rouge-compositor.service", "wayland-7"
ENV = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=f"unix:path={RT}/bus")
TIMES = 4
LOG = f"{RT}/units.log"
failed = []


def run(*argv, timeout=30, cwd=None):
    p = subprocess.run(argv, env=ENV, cwd=cwd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def ctl(*a):
    return run("systemctl", "--user", *a)


def props(unit, *names):
    out = ctl("show", *(f"-p{n}" for n in names), unit)[1]
    return dict(l.split("=", 1) for l in out.splitlines() if "=" in l)


def wait_for(pred, timeout, step=0.02):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        v = pred()
        if v:
            return v
        time.sleep(step)
    return None


def check(name, ok, said):
    print(("PASS " if ok else "FAIL ") + name, json.dumps(said), flush=True)
    if not ok:
        failed.append(name)


def windows():
    try:
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(3)
            s.connect(f"{RT}/{SOCK}.control")
            s.sendall(b'{"cmd":"windows"}\n')
            return [w for w in json.loads(s.makefile().readline())["windows"] if w.get("mapped")]
    except (OSError, ValueError, KeyError):
        return None


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def active(unit):
    p = props(unit, "ActiveState", "MainPID")
    return int(p.get("MainPID", 0)) if p.get("ActiveState") == "active" else 0


def case(name, change=None, drop_in=None):
    """The app's three files as kit-react writes them (`change`: the unit's text changed, `drop_in`: a
    drop-in for it), the session started, the compositor killed four times, then a launch."""
    print(f"## {name}", flush=True)
    out = f"{RT}/files"
    shutil.rmtree(out, ignore_errors=True)
    code, said = run(LAUNCHER, "service-files", "--installed", f"{REPO}/apps/files", "--launcher", LAUNCHER, "--out", out, cwd=f"{REPO}/apps/files")
    assert code == 0, said
    unit = open(f"{out}/systemd/user/{APP}").read()
    write(f"{UNITS}/{APP}", change(unit) if change else unit)
    write(f"{BUS}/{ID}.service", open(f"{out}/dbus-1/services/{ID}.service").read())
    shutil.rmtree(f"{UNITS}/{APP}.d", ignore_errors=True)
    write(f"{UNITS}/{APP}.d/80-log.conf", f"[Service]\nStandardOutput=append:{LOG}\nStandardError=append:{LOG}\n")
    open(LOG, "w").close()
    n = len(failed)
    if drop_in:
        write(f"{UNITS}/{APP}.d/90-check.conf", drop_in)
    wants = f"{UNITS}/graphical-session.target.wants/{APP}"
    os.makedirs(os.path.dirname(wants), exist_ok=True)
    if not os.path.lexists(wants):
        os.symlink(f"../{APP}", wants)
    ctl("daemon-reload")
    run("gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus", "--method", "org.freedesktop.DBus.ReloadConfig")
    ctl("reset-failed")
    code, said = ctl("start", COMP)
    try:
        app = wait_for(lambda: active(APP), 20)
        p = props(APP, "After", "PartOf", "NRestarts", "Result")
        check(f"{name}: started with the session, no window", code == 0 and app and windows() == [], {"start": [code, said[-300:]], "app": app, "windows": windows(), "result": p.get("Result")})
        if not app:
            return
        check(f"{name}: after the session's target and part of it", all("graphical-session.target" in p.get(k, "").split() for k in ("After", "PartOf")), {"PartOf": p.get("PartOf")})
        t0, rounds = time.monotonic(), []
        for _ in range(TIMES):
            pid, old = active(COMP), active(APP)
            t = time.monotonic()
            os.kill(pid, signal.SIGKILL)
            stopped = wait_for(lambda: active(APP) != old, 5, 0.01)
            stop_s = time.monotonic() - t
            back = wait_for(lambda: active(COMP) not in (0, pid) and ctl("is-active", "graphical-session.target")[0] == 0, 15)
            again = wait_for(lambda: active(APP) not in (0, old), 15)
            rounds.append({"stopped_s": round(stop_s, 2) if stopped else None, "compositor": bool(back), "app": bool(again), "s": round(time.monotonic() - t, 2)})
        took = time.monotonic() - t0
        check(f"{name}: killed {TIMES} times in a minute, the app stopped and came back each time", took < 60 and all(r["compositor"] and r["app"] and r["stopped_s"] is not None for r in rounds),
              {"took_s": round(took, 1), "rounds": rounds, "app": props(APP, "ActiveState", "SubState", "Result", "NRestarts")})
        t = time.monotonic()
        call = run("gdbus", "call", "--session", "--timeout", "25", "--dest", ID, "--object-path", "/" + ID.replace(".", "/"),
                   "--method", "org.freedesktop.Application.Activate", "@a{sv} {}", timeout=40)
        answered = time.monotonic() - t
        shown = wait_for(windows, 15)
        check(f"{name}: then a launch opens its window", call[0] == 0 and shown and shown[0]["app_id"] == ID,
              {"answer": [call[0], call[1][-300:]], "answered_s": round(answered, 2), "window_s": round(time.monotonic() - t, 2) if shown else None, "since_first_kill_s": round(time.monotonic() - t0, 1),
               "window": shown and {k: shown[0].get(k) for k in ("app_id", "title", "width", "height")}})
        ctl("stop", COMP)
        gone = wait_for(lambda: not active(APP), 10)
        check(f"{name}: stops with the session", bool(gone), props(APP, "ActiveState", "SubState", "Result"))
    except Exception as e:
        check(f"{name}: ran to its end", False, repr(e))
    finally:
        if len(failed) > n:
            print("    the app's unit said:", open(LOG, errors="replace").read()[-1500:], flush=True)
            print("    ", ctl("status", "--no-pager", APP, COMP)[1][-1500:], flush=True)
        ctl("stop", COMP, APP)
        wait_for(lambda: not active(APP) and not active(COMP), 10)


write(f"{UNITS}/{COMP}", f"""[Unit]
Upholds=graphical-session.target
Before=graphical-session.target
Wants=graphical-session-pre.target
After=graphical-session-pre.target
StartLimitIntervalSec=0

[Service]
Slice=session.slice
Type=notify
NotifyAccess=main
StandardOutput=append:{RT}/compositor.log
StandardError=append:{RT}/compositor.log
ExecStart={COMPOSITOR} --headless --size 1200x800 --renderer pixman --socket {SOCK} --control --no-shell-folders --wallpaper none
ExecStopPost=-/bin/sh {REPO}/os/files/test-session/compositor-stopped
ExecStopPost=-/usr/bin/systemctl --user stop graphical-session.target
Restart=on-failure
RestartSec=1
""")
write(f"{UNITS}/graphical-session.target.d/50-rouge-compositor.conf", open(f"{REPO}/os/files/test-session/graphical-session.target.conf").read())
ctl("set-environment", "RUNE_CPU_FIRST=only", "DO_NOT_TRACK=1", "PATH=" + os.environ["PATH"])

only = sys.argv[4:]
CASES = {
    "as written": {},
    "without its two lines": {"change": lambda u: "\n".join(l for l in u.split("\n") if l not in ("After=graphical-session.target", "PartOf=graphical-session.target"))},
    "with the old start limit": {"drop_in": "[Unit]\nStartLimitBurst=3\nStartLimitIntervalSec=60\n"},
}
for n, how in CASES.items():
    if not only or n in only:
        case(n, **how)
print(f"{len(failed)} failed", failed, flush=True)
sys.exit(1 if failed else 0)
