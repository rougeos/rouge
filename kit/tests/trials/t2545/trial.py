# T2545, a trial and not to land: each start of LibreOffice as the desktop makes it, and all that is
# told of it meanwhile, one line each in events.jsonl.
import glob, importlib.util, json, os, shlex, socket, subprocess, sys, threading, time

target, helper = sys.argv[1], sys.argv[2]
spec = importlib.util.spec_from_file_location("hc", "desktop/compositor/test/headless-check.py")
hc = importlib.util.module_from_spec(spec)
sys.argv = [sys.argv[0]]
spec.loader.exec_module(hc)

APP = "org.libreoffice.LibreOffice"
rt = os.environ["XDG_RUNTIME_DIR"]
work = "/tmp/t2545"
os.makedirs(work + "/shell.d", exist_ok=True)
out = open(os.path.join(os.environ["KIT_JOB_FILES"], "events.jsonl"), "w")
lock = threading.Lock()
now = lambda: int(time.monotonic() * 1000)

def note(**what):
    with lock:
        out.write(json.dumps({"t": now(), **what}) + "\n")
        out.flush()

path = work + "/bar.sock"
listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
listener.bind(path)
listener.listen(4)
probe = os.path.join(target, "examples", "probe-client")
open(work + "/shell.d/bar.shell", "w").write(f"command = {probe} --connect {path}\norder = 10\nfeed = yes\napps = yes\n")
comp, ctl, cenv, log = hc.start("pixman", target, rt, "wayland-t2545", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", work + "/shell.d"))
bar = hc.ShellProbe(listener)
bar("layer strip top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")

units = subprocess.Popen([helper, "units"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
threading.Thread(target=lambda: [note(helper=json.loads(l)) for l in units.stdout], daemon=True).start()

seen = {"feed": 0, "windows": None, "units": None}

def look():
    r = bar("feed")
    lines = json.loads(r)["lines"] if r.startswith("{") else []
    for l in lines[seen["feed"]:]:
        note(feed=json.loads(l))
    seen["feed"] = max(seen["feed"], len(lines))
    w = [{k: v.get(k) for k in ("id", "app_id", "title", "sandbox", "mapped")} for v in hc.ask(ctl, {"cmd": "windows"})["windows"]]
    if w != seen["windows"]:
        seen["windows"] = w
        note(windows=w)
    text = subprocess.run(["systemctl", "--user", "show", "app-*", "-p", "Id,ActiveState,SubState,MainPID,ControlGroup,ExecMainCode,ExecMainStatus,Result"], capture_output=True, text=True).stdout
    found = []
    for block in text.strip().split("\n\n"):
        u = dict(l.split("=", 1) for l in block.splitlines() if "=" in l)
        if not u.get("Id"):
            continue
        procs = []
        if u.get("ControlGroup"):
            for f in glob.glob("/sys/fs/cgroup" + u["ControlGroup"].replace("\\", "\\\\") + "/**/cgroup.procs", recursive=True):
                for pid in open(f).read().split():
                    try:
                        parent = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[1]
                        cmd = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")[0].decode(errors="replace").rsplit("/", 1)[-1]
                        procs.append(f"{pid}<{parent}:{cmd}")
                    except OSError:
                        pass
        u["procs"] = sorted(procs)
        found.append(u)
    if found != seen["units"]:
        seen["units"] = found
        note(units=found)

def pause(s, until=None):
    end = time.monotonic() + s
    while time.monotonic() < end:
        look()
        if until and until():
            return True
        time.sleep(0.2)
    return False

def windows():
    return [w for w in seen["windows"] or [] if w["mapped"]]

def entry(name):
    f = os.path.expanduser(f"~/.local/share/flatpak/exports/share/applications/{name}.desktop")
    return dict(l.split("=", 1) for l in open(f).read().split("\n[")[0].splitlines() if "=" in l)

doc = {"calc": ("spreadsheet", "<table:table table:name='a'/>"), "writer": ("text", "<text:p/>")}
files = {}
for kind, (mime, body) in doc.items():
    files[kind] = os.path.expanduser(f"~/{kind}." + ("fods" if kind == "calc" else "fodt"))
    open(files[kind], "w").write(f"<?xml version='1.0'?><office:document xmlns:office='urn:oasis:names:tc:opendocument:xmlns:office:1.0' xmlns:table='urn:oasis:names:tc:opendocument:xmlns:table:1.0' xmlns:text='urn:oasis:names:tc:opendocument:xmlns:text:1.0' office:version='1.2' office:mimetype='application/vnd.oasis.opendocument.{mime}'><office:body><office:{mime}>{body}</office:{mime}></office:body></office:document>")

starts = 0
def launch(kind, file=None):
    """As the launcher does: the person's press, a token that names the entry, and its transient unit."""
    global starts
    starts += 1
    name = f"{APP}.{kind}"
    hc.ask(ctl, {"cmd": "test_click", "x": 700, "y": 10})
    bar("pointer")
    token = bar(f"token last {name}").split()[-1]
    args = []
    for a in shlex.split(entry(name)["Exec"]):
        if a in ("%U", "%F", "%u", "%f"):
            args += ["file://" + file] if file else []
        else:
            args.append(a)
    unit = f"app-{name}@{starts}.service"
    note(step=f"start {name} as {unit}" + (" with a file" if file else ""), command=args[1:])
    subprocess.run(["systemd-run", "--user", "--quiet", f"--unit={unit}", "--slice=app.slice", "-p", "Type=exec", "-p", "ExitType=cgroup", "-p", "Restart=no",
                    "-p", "CollectMode=inactive-or-failed", "--setenv=WAYLAND_DISPLAY=wayland-t2545", f"--setenv=XDG_ACTIVATION_TOKEN={token}", "--", *args], check=True)

def running():
    return any("app-flatpak-" + APP in u["Id"] and any("soffice" in x or "oosplash" in x for x in u["procs"]) for u in seen["units"] or [])

def opens(title):
    ok = pause(150, lambda: any(title in (w["title"] or "") for w in windows()))
    pause(6)
    return ok

def close(how):
    note(step=f"close by {how}")
    for _ in range(8):
        if not windows():
            break
        top = windows()[-1]
        if how == "the close button":
            hc.ask(ctl, {"cmd": "close", "id": top["id"]})
        elif how == "Quit of the dock's menu":
            bar("feed-write " + (json.dumps({"apps": "quit", "by": "dock", "ids": [APP]}) + "\n").encode().hex())
        else:
            hc.ask(ctl, {"cmd": "test_focus", "id": top["id"]})
            at = next(v for v in hc.ask(ctl, {"cmd": "windows"})["windows"] if v["id"] == top["id"])
            hc.ask(ctl, {"cmd": "test_click", "x": at["x"] + at["width"] // 2, "y": at["y"] + at["height"] // 2})
            pause(1)
            for code, state in ((29, "down"), (16, "down"), (16, "up"), (29, "up")):
                hc.ask(ctl, {"cmd": "test_key", "code": code, "state": state})
        pause(8, lambda: not windows())
    note(step=f"closed by {how}", left=len(windows()))
    pause(30, lambda: not running())
    pause(10)
    return not windows() and not running()

def quiet():
    note(step="clear")
    subprocess.run(["flatpak", "kill", APP], capture_output=True)
    subprocess.run("systemctl --user stop 'app-*'; systemctl --user reset-failed", shell=True, capture_output=True)
    pause(4)

subprocess.run("systemctl --user set-environment WAYLAND_DISPLAY=wayland-t2545; dbus-update-activation-environment --systemd WAYLAND_DISPLAY=wayland-t2545", shell=True)
bad = 0
note(step="ROUND the first start of all, not judged")
launch("calc")
opens("Calc")
close("the close button")
quiet()
for how, more in (("the close button", False), ("Quit of the dock's menu", False), ("File > Exit (Ctrl+Q)", False), ("the close button", True)):
    name = how + (", Writer and a file beside" if more else "")
    note(step=f"ROUND {name}")
    launch("calc")
    up = opens("Calc")
    if more:
        launch("writer")
        up = opens("Writer") and up
        launch("calc", files["calc"])
        up = opens("calc.fods") and up
        pause(15)
    print(f"ROUND {name}: windows {[(w['app_id'], w['title']) for w in windows()]}")
    gone = close(how)
    print(f"ROUND {name}: came {up}, gone after the close {gone}")
    bad += not (up and gone)
    quiet()
subprocess.run("journalctl --user -n 200 --no-pager > $KIT_JOB_FILES/journal.txt", shell=True)
hc.stop(comp, log)
import shutil
shutil.copy(rt + "/wayland-t2545.log", os.environ["KIT_JOB_FILES"])
units.stdin.close()
print(f"TRIAL ended, {bad} rounds went wrong")
sys.exit(1 if bad else 0)
