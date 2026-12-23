"""T935's trial, never to land. drive.py today|named APP...: starts each store app in its sandbox, presses its keys for
Open and for Save As, and keeps what is on the screen, what the app says, and what it asks of the portal."""
import json, os, re, signal, subprocess, sys, time
from pathlib import Path
from types import SimpleNamespace

root = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(root / "desktop/portal/test"))
import dialogs  # noqa: E402
from dialogs import Gio, GLib  # noqa: E402

mode, apps = sys.argv[1], sys.argv[2:]
out, work, front = Path(os.environ["KIT_JOB_FILES"]), Path(f"/tmp/t935/{sys.argv[1]}"), Path("/usr/share/xdg-desktop-portal")
work.mkdir(parents=True, exist_ok=True)
documents = Path.home() / "Documents"
documents.mkdir(exist_ok=True)
(documents / "one.txt").write_text("these are the words of one.txt\n")
print(f"\n######## {mode}: {'the two portal files as installed today' if mode == 'today' else 'the file dialogs named in both, and a stand-in that chooses'}")
for name, folder in (("rouge.portal", front / "portals"), ("rouge-portals.conf", front)):
    text = (root / "desktop/portal/units" / name).read_text()
    if mode == "named":
        text = text.replace("Interfaces=org.freedesktop.impl.portal.Settings;", "Interfaces=org.freedesktop.impl.portal.Settings;org.freedesktop.impl.portal.FileChooser;")
        text = text.replace("org.freedesktop.impl.portal.Settings=rouge\n", "org.freedesktop.impl.portal.Settings=rouge\norg.freedesktop.impl.portal.FileChooser=rouge\n")
    (folder / name).write_text(text)
    print(text.split("[", 1)[1].strip().replace("\n", " | "))

environment = {**os.environ, "WLR_BACKENDS": "headless", "WLR_RENDERER": "pixman", "WLR_LIBINPUT_NO_DEVICES": "1"}
(work / "sway").write_text("output HEADLESS-1 resolution 1200x800\nfocus_follows_mouse no\n")
runtime = Path(os.environ["XDG_RUNTIME_DIR"])
for old in [*runtime.glob("sway-ipc.*"), *runtime.glob("wayland-*")]:
    old.unlink()
sway = subprocess.Popen(["sway", "-c", str(work / "sway")], env=environment, stdout=subprocess.DEVNULL, stderr=open(work / "sway.log", "w"), start_new_session=True)


def wait(seconds, until=lambda: False):
    end = time.monotonic() + seconds
    while time.monotonic() < end and not until():
        while GLib.MainContext.default().iteration(False):
            pass
        serve()
        time.sleep(0.05)
    return bool(until())


files = None


def serve():
    """The person, in the stand-in: chooses one.txt, or saves under a new name."""
    for dialog in files.dialogs if files else []:
        if dialog.is_open:
            print("      the stand-in is asked:", dialog.kind, {key: dialog.details.get(key) for key in ("app", "title", "name")})
            dialog.choose(documents, "one.txt" if dialog.kind == "open" else "Saved.txt")


run = lambda *command, **more: subprocess.run(command, capture_output=True, text=True, **more).stdout
wait(10, lambda: list(runtime.glob("sway-ipc.*")) and list(runtime.glob("wayland-?")))
os.environ["SWAYSOCK"] = str(next(runtime.glob("sway-ipc.*")))
os.environ["WAYLAND_DISPLAY"] = next(runtime.glob("wayland-?")).name
if mode == "named":
    connect = lambda: Gio.DBusConnection.new_for_address_sync(os.environ["DBUS_SESSION_BUS_ADDRESS"], Gio.DBusConnectionFlags(9), None, None)
    files = dialogs.Files(SimpleNamespace(bus=SimpleNamespace(connect=connect)))
heard = open(work / "bus", "w+")
monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.portal.FileChooser'", "interface='org.freedesktop.portal.Request'", "type='error'"], stdout=heard, stderr=subprocess.DEVNULL)


def windows():
    found = []
    def walk(node):
        if node.get("pid") and node.get("type") in ("con", "floating_con"):
            found.append((node.get("app_id") or "", node.get("name") or "", f"{node['rect']['width']}x{node['rect']['height']}"))
        for child in node.get("nodes", []) + node.get("floating_nodes", []):
            walk(child)
    walk(json.loads(run("swaymsg", "-r", "-t", "get_tree") or "{}"))
    return found


def toolkit(app):
    """The toolkit's library that a process in this app's sandbox really has in its memory."""
    seen = set()
    for process in Path("/proc").glob("[0-9]*"):
        try:
            if f"name={app}\n" in (process / "root/.flatpak-info").read_text():
                seen |= set(re.findall(r"/(lib(?:gtk-[34]|Qt[56]Widgets|KF6KIOFileWidgets)\.so[.\d]*)", (process / "maps").read_text()))
        except OSError:
            pass
    return sorted(seen)


def heard_since(place):
    heard.flush()
    with open(work / "bus") as file:
        file.seek(place)
        lines = file.read()
    calls = re.findall(r"^method call .*?interface=(\S+); member=(\S+)", lines, re.M)
    errors = [f"{name.split('.')[-1]}: {text}" for name, text in re.findall(r"^error .*?error_name=(\S+).*?\n(?:   string \"(.*?)\"\n)?", lines, re.M) if "ortal" in text or "FileChooser" in text]
    return {"asked of the portal": [f"{interface.split('.')[-1]}.{member}" for interface, member in calls], "errors it was told": sorted(set(errors))}


def press(*keys):
    # Each run is a new keyboard to the app: without a pause its first key is lost (seen).
    subprocess.run(["wtype", "-s", "1000", *keys])


for app in apps:
    print(f"\n---- {mode}, {app}")
    said = open(work / f"{app}.log", "w+")
    process = subprocess.Popen(["flatpak", "run", "--user", app], stdout=said, stderr=said, start_new_session=True)
    print("starts:", wait(60, lambda: windows()))
    wait(4)
    print("its toolkit:", toolkit(app), " its windows:", windows())
    run("grim", str(out / f"{mode}-{app}-0-start.png"))
    for what, keys in (("1-open", ("-M", "ctrl", "-k", "o", "-m", "ctrl")), ("2-save", ("-M", "ctrl", "-M", "shift", "-k", "s", "-m", "shift", "-m", "ctrl"))):
        if what == "2-save":
            if app == "org.kde.kwrite":
                press("-M", "ctrl", "-k", "n", "-m", "ctrl")
                wait(1.5)
            press("some words of the person's")
            wait(1)
        before, place, lines = windows(), os.path.getsize(work / "bus"), os.path.getsize(work / f"{app}.log")
        press(*keys)
        wait(8)
        after = windows()
        run("grim", str(out / f"{mode}-{app}-{what}.png"))
        print(f"{what}: windows before {before}\n        after {after}{'' if [one[:2] for one in after] != [one[:2] for one in before] else '   (NOTHING NEW)'}")
        for title, seen in heard_since(place).items():
            print(f"        {title}: {seen}")
        with open(work / f"{app}.log") as log:
            log.seek(lines)
            print("        its log meanwhile:", [line for line in log.read().splitlines() if line.strip()][:12])
        # A dialog of its own is left with Escape, and the app is asked to go on.
        press("-k", "Escape")
        wait(1.5)
    print("its whole log:", Path(work / f"{app}.log").read_text()[:2500] or "(nothing)")
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    wait(10, lambda: not windows())
    process.kill()
print("\nin Documents:", {path.name: path.read_text()[:60] for path in sorted(documents.iterdir())})
(documents / "Saved.txt").unlink(missing_ok=True)
monitor.kill()
os.killpg(sway.pid, signal.SIGKILL)
