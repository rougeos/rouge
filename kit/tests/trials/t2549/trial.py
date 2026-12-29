# T2549, a trial and not to land: the real LibreOffice from Flathub, started as the desktop starts it.
import importlib.util, json, os, shlex, socket, subprocess, sys, threading, time

target, helper = sys.argv[1], sys.argv[2]
spec = importlib.util.spec_from_file_location("hc", "desktop/compositor/test/headless-check.py")
hc = importlib.util.module_from_spec(spec)
sys.argv = [sys.argv[0]]
spec.loader.exec_module(hc)

APP, DOCK = "org.libreoffice.LibreOffice", "org.rouge.Shell.dock"
CALC, WRITER = APP + ".calc", APP + ".writer"
rt = os.environ["XDG_RUNTIME_DIR"]
work = "/tmp/t2549"
os.makedirs(work + "/shell.d", exist_ok=True)
path = work + "/bar.sock"
listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
listener.bind(path)
listener.listen(4)
probe = os.path.join(target, "examples", "probe-client")
open(work + "/shell.d/bar.shell", "w").write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\napp_menus = yes\ndock = {DOCK}\n")
comp, ctl, cenv, log = hc.start("pixman", target, rt, "wayland-t2549", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", work + "/shell.d"))
bar = hc.ShellProbe(listener)
bar(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
subprocess.run("systemctl --user set-environment WAYLAND_DISPLAY=wayland-t2549; dbus-update-activation-environment --systemd WAYLAND_DISPLAY=wayland-t2549", shell=True)

units = subprocess.Popen([helper, "units"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
runs = [None]

def read_units():
    for line in units.stdout:
        def find(v):
            if isinstance(v, dict):
                if "runs" in v and "ends" in v:
                    return v
                return next((r for r in map(find, v.values()) if r is not None), None)
            return None
        found = find(json.loads(line))
        if found is not None:
            runs[0] = found

threading.Thread(target=read_units, daemon=True).start()
snapshots = []

def lines():
    return [json.loads(l) for l in json.loads(bar("feed"))["lines"]]

def last(key):
    return next((l[key] for l in reversed(lines()) if key in l), None)

def look(mark=None):
    snapshots.append({"t": int(time.monotonic() * 1000), "mark": mark, "apps": last("apps") or [], "runs": runs[0]} if mark else {"t": int(time.monotonic() * 1000), "apps": last("apps") or [], "runs": runs[0]})

def pause(seconds, until=None):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        look()
        if until and until():
            return True
        time.sleep(0.25)
    return False

def windows():
    return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

def says(step):
    for w in windows():
        print("WINDOW", step, "|", w["app_id"], "|", w["title"], "| minimized", w["minimized"], flush=True)
    for d in last("windows") or []:
        print("DOCK", step, "|", d.get("id"), "|", d["title"], flush=True)
    for a in last("apps") or []:
        print("ROW", step, "|", a["id"], a["windows"], "of", a.get("of"), "own", a.get("ownWindows"), "opening", "opening" in a, flush=True)
    print("RUNS", step, "|", [(r["id"], r.get("sandbox"), r["state"]) for r in (runs[0] or {}).get("runs", [])], flush=True)

def press():
    for state in ("press", "release"):
        hc.ask(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 30, "state": state})
    time.sleep(0.3)

def say(word):
    press()
    bar("feed-write " + (json.dumps(word) + "\n").encode().hex())

starts = 0

def launch(name):
    """As the launcher does: the person's press, a token that names the entry, and its transient unit."""
    global starts
    starts += 1
    press()
    token = bar(f"token last {name}").split()[-1]
    f = os.path.expanduser(f"~/.local/share/flatpak/exports/share/applications/{name}.desktop")
    keys = dict(l.split("=", 1) for l in open(f).read().split("\n[")[0].splitlines() if "=" in l)
    args = [a for a in shlex.split(keys["Exec"]) if a not in ("%U", "%F", "%u", "%f", "@@u", "@@")]
    subprocess.run(["systemd-run", "--user", "--quiet", f"--unit=app-{name}@{starts}.service", "--slice=app.slice", "-p", "Type=exec", "-p", "ExitType=cgroup", "-p", "Restart=no",
                    "-p", "CollectMode=inactive-or-failed", "--setenv=WAYLAND_DISPLAY=wayland-t2549", f"--setenv=XDG_ACTIVATION_TOKEN={token}", "--", *args], check=True)

def titled(title):
    return next((w for w in windows() if title in (w["title"] or "")), None)

def opens(title, seconds=150):
    ok = pause(seconds, lambda: titled(title))
    pause(8)
    return ok

def no_dialogs():
    for w in windows():
        if w["app_id"] == "soffice":
            hc.ask(ctl, {"cmd": "close", "id": w["id"]})
    pause(4)

look("start-each-from-its-icon")
launch(CALC)
opens("Calc")
says("calc")
launch(WRITER)
opens("Writer")
no_dialogs()
says("calc+writer")

look("hide-calc")
say({"hide": "app", "window": titled("Calc")["id"]})
pause(4)
says("hide-calc")
say({"hide": "none"})
pause(3)

look("quit-calc")
say({"apps": "quit", "by": "dock", "ids": [CALC]})
pause(15)
says("quit-calc+15s")

look("calc-again")
launch(CALC)
opens("Calc")
no_dialogs()
says("calc-again")
look("close-calc")
hc.ask(ctl, {"cmd": "close", "id": titled("Calc")["id"]})
pause(15)
says("close-calc+15s")

look("start-libreoffice-itself")
launch(APP)
pause(1)
says("start-itself+1s")
pause(12)
says("start-itself+13s")

look("end")
json.dump(snapshots, open(os.path.join(os.environ["KIT_JOB_FILES"], "snapshots.json"), "w"))
subprocess.run(["flatpak", "kill", APP], capture_output=True)
units.stdin.close()
hc.stop(comp, log)
print("TRIAL ended")
