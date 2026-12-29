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
os.makedirs(work, exist_ok=True)
comp, ctl, cenv, log = hc.start("pixman", target, rt, "wayland-t2549", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
subprocess.run("systemctl --user set-environment WAYLAND_DISPLAY=wayland-t2549; dbus-update-activation-environment --systemd WAYLAND_DISPLAY=wayland-t2549", shell=True)

def windows():
    return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

def shows(step, title=None, seconds=120):
    end = time.monotonic() + seconds
    while title and time.monotonic() < end and not any(title in (w["title"] or "") for w in windows()):
        time.sleep(0.5)
    time.sleep(8)
    for w in windows():
        print("WINDOW", step, "|", repr(w["app_id"]), repr(w["title"]), (w["sandbox"] or {}).get("engine"), (w["sandbox"] or {}).get("app"), f'{w["width"]}x{w["height"]}', flush=True)

def start(*args):
    subprocess.Popen(["flatpak", "run", *args], env=dict(os.environ, WAYLAND_DISPLAY="wayland-t2549"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

def keys(title, *codes):
    w = next((w for w in windows() if title in (w["title"] or "")), None)
    if w is None:
        print("NO WINDOW", title)
        return
    hc.ask(ctl, {"cmd": "test_focus", "id": w["id"]})
    hc.ask(ctl, {"cmd": "test_click", "x": w["x"] + w["width"] // 2, "y": w["y"] + w["height"] // 2})
    time.sleep(1)
    for state, order in (("down", codes), ("up", codes[::-1])):
        for c in order:
            r = hc.ask(ctl, {"cmd": "test_key", "code": c, "state": state})
            assert r["ok"], r

# Each part from its own command, as its entry has it; then the other beside it, in the one process.
for first, second in ((None, None), ("calc", "writer"), ("writer", "calc")):
    subprocess.run(["flatpak", "kill", APP], capture_output=True)
    time.sleep(4)
    if first is None:
        start(APP)
        shows("start-center", "LibreOffice", 150)
        continue
    title = {"calc": "Calc", "writer": "Writer"}
    start(APP, f"--{first}")
    shows(first, title[first])
    start(APP, f"--{second}")
    shows(f"{first}+{second}", title[second])
    # A dialog of the part last started: Find and Replace (Ctrl+H).
    keys(title[second], 29, 35)
    shows(f"dialog-of-{second}")
subprocess.run(["flatpak", "kill", APP], capture_output=True)
hc.stop(comp, log)
print("TRIAL ended")
