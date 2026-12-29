# T2549, a trial and not to land: the names LibreOffice from Flathub exports, and what its windows call themselves.
import glob, importlib.util, os, subprocess, sys, time

target = sys.argv[1]
spec = importlib.util.spec_from_file_location("hc", "desktop/compositor/test/headless-check.py")
hc = importlib.util.module_from_spec(spec)
sys.argv = [sys.argv[0]]
spec.loader.exec_module(hc)

APP = "org.libreoffice.LibreOffice"
rt = os.environ["XDG_RUNTIME_DIR"]
inst = os.path.expanduser("~/.local/share/flatpak")
exported = f"{inst}/app/{APP}/current/active/export/share/applications"
print("current ->", os.readlink(f"{inst}/app/{APP}/current"), "active ->", os.readlink(f"{inst}/app/{APP}/current/active"))
for f in sorted(glob.glob(exported + "/*")):
    keys = [l for l in open(f).read().split("\n[")[0].splitlines() if l.startswith(("Exec=", "X-Flatpak=", "StartupWMClass=", "NoDisplay="))]
    print("ENTRY", os.path.basename(f), "link" if os.path.islink(f) else "file", keys)

work = "/tmp/t2549"
os.makedirs(work + "/shell.d", exist_ok=True)
import json, socket
DOCK = "org.rouge.Shell.dock"
path = work + "/dock.sock"
listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
listener.bind(path)
listener.listen(4)
probe = os.path.join(target, "examples", "probe-client")
open(work + "/shell.d/dock.shell", "w").write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\ndock = {DOCK}\n")
comp, ctl, cenv, log = hc.start("pixman", target, rt, "wayland-t2549", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", work + "/shell.d"))
dock = hc.ShellProbe(listener)
dock(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
subprocess.run("systemctl --user set-environment WAYLAND_DISPLAY=wayland-t2549; dbus-update-activation-environment --systemd WAYLAND_DISPLAY=wayland-t2549", shell=True)

def last(key):
    return next((l[key] for l in reversed([json.loads(l) for l in json.loads(dock("feed"))["lines"]]) if key in l), None)

def shows(step, title=None, seconds=120):
    end = time.monotonic() + seconds
    while title and time.monotonic() < end and not any(title in (w["title"] or "") for w in last("windows") or []):
        time.sleep(0.5)
    time.sleep(10)
    for w in last("windows") or []:
        print("DOCK", step, "|", w.get("id"), "|", w["title"], flush=True)
    for a in last("apps") or []:
        print("ROW", step, "|", a["id"], a["windows"], "of", a.get("of"), "onlyParts", a.get("onlyParts"), flush=True)

def start(*args):
    subprocess.Popen(["flatpak", "run", *args], env=dict(os.environ, WAYLAND_DISPLAY="wayland-t2549"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

subprocess.run(["flatpak", "kill", APP], capture_output=True)
start(APP)
shows("start-center", "LibreOffice", 150)
subprocess.run(["flatpak", "kill", APP], capture_output=True)
time.sleep(5)
start(APP, "--calc")
shows("calc", "Calc")
start(APP, "--writer")
shows("calc+writer", "Writer")
# (A window with a dialog is not asked: LibreOffice's own dialogs of a first start go first.)
for w in hc.ask(ctl, {"cmd": "windows"})["windows"]:
    if w["app_id"] == "soffice":
        hc.ask(ctl, {"cmd": "close", "id": w["id"]})
time.sleep(5)
shows("dialogs-closed")
# Quit of the dock's menu on Calc, by a press on the dock.
for state in ("press", "release"):
    hc.ask(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 30, "state": state})
time.sleep(1)
dock("feed-write " + (json.dumps({"apps": "quit", "by": "dock", "ids": [APP + ".calc"]}) + "\n").encode().hex())
shows("after-quit-calc")
subprocess.run(["flatpak", "kill", APP], capture_output=True)
hc.stop(comp, log)
print("TRIAL ended")
