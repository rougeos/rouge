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


fifo = work / "input"
fifo.unlink(missing_ok=True)
os.mkfifo(fifo)
vinput = subprocess.Popen(["/tmp/t935/vinput", str(fifo), "1200", "800"], stdout=subprocess.DEVNULL, stderr=open(work / "vinput.log", "w"))
hands = open(fifo, "w")


def hand(*lines):
    for line in lines:
        hands.write(line + "\n")
        hands.flush()
        time.sleep(0.03)


def press(*keys):
    """A shortcut, or one key. Each run is a new keyboard to the app: without a pause its first key is lost (seen)."""
    held = [part for key in keys[:-1] for part in ("-M", key)]
    subprocess.run(["wtype", "-s", "1000", *held, *(["-k", keys[-1]]), *(part for key in keys[:-1] for part in ("-m", key))])


def words(text):
    subprocess.run(["wtype", "-s", "1000", text])


def click(x, y):
    hand(f"move {x} {y}", "click")


# The pointer is there before the first app.
hand("move 600 790")
# Where gedit's own buttons are: it does not hear these shortcuts (seen).
BUTTONS = {("org.gnome.gedit", "1-open"): (169, 47), ("org.gnome.gedit", "2-save"): (1116, 47)}
NEW = {"org.gnome.TextEditor": "t", "org.kde.kwrite": "n"}


for app in apps:
    print(f"\n---- {mode}, {app}")
    said = open(work / f"{app}.log", "w+")
    process = subprocess.Popen(["flatpak", "run", "--user", app], stdout=said, stderr=said, start_new_session=True)
    print("starts:", wait(60, lambda: windows()))
    wait(4)
    print("its toolkit:", toolkit(app), " its windows:", windows())
    run("grim", str(out / f"{mode}-{app}-0-start.png"))
    for what, keys in (("1-open", ("ctrl", "o")), ("2-save", ("ctrl", "s"))):
        if what == "2-save":
            click(262, 47) if app == "org.gnome.gedit" else press("ctrl", NEW[app])
            wait(2)
            words("some words")
            wait(1)
        before, place, lines = windows(), os.path.getsize(work / "bus"), os.path.getsize(work / f"{app}.log")
        titles = lambda: [one[:2] for one in windows()]
        how = "its button" if (app, what) in BUTTONS else "its keys"
        click(*BUTTONS[app, what]) if (app, what) in BUTTONS else press(*keys)
        wait(10)
        after = windows()
        run("grim", str(out / f"{mode}-{app}-{what}.png"))
        print(f"{what}, by {how}: windows before {before}\n        after {after}{'' if [one[:2] for one in after] != [one[:2] for one in before] else '   (NOTHING NEW)'}")
        for title, seen in heard_since(place).items():
            print(f"        {title}: {seen}")
        with open(work / f"{app}.log") as log:
            log.seek(lines)
            print("        its log meanwhile:", [line for line in log.read().splitlines() if line.strip() and "textinput" not in line][:12])
        if what == "2-save" and len(after) > len(before):
            # A dialog of the toolkit's own, inside the sandbox: the person saves in it.
            words("kept")
            press("Return")
            wait(4)
            run("grim", str(out / f"{mode}-{app}-3-saved.png"))
            print("        saved as \"kept\" in its own dialog; its windows then:", windows())
            find = lambda: sorted(str(path) for path in Path.home().rglob("kept*") if "/target/" not in str(path))
            print("        the person's home folder has:", find())
            instance = run("flatpak", "ps", "--columns=instance,application").splitlines()
            instance = next((line.split()[0] for line in instance if app in line), "")
            print("        inside the running app:", run("flatpak", "enter", instance, "sh", "-c", "find ~ -name 'kept*' -exec ls -l {} + ; mount | grep ' /home' | cut -c1-150").strip())
            subprocess.run(["flatpak", "kill", app], capture_output=True)
            wait(3)
            print("        after the app has ended, in the home folder:", find(), " and in a new start of the app:",
                  run("flatpak", "run", "--user", "--command=sh", app, "-c", "find ~ -name 'kept*' 2>/dev/null").strip() or "(nothing)")
        press("Escape")
        wait(1.5)
    print("its whole log:", Path(work / f"{app}.log").read_text()[:2500] or "(nothing)")
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    wait(10, lambda: not windows())
    process.kill()
NATIVE = """
import gi, sys
gi.require_version("Gtk", "3.0")
from gi.repository import GLib, Gtk
window = Gtk.Window(title="A GTK 3 app"); window.set_default_size(500, 300); window.show_all()
action = getattr(Gtk.FileChooserAction, sys.argv[1])
dialog = Gtk.FileChooserNative.new(sys.argv[1].title(), window, action, None, None)
dialog.connect("response", lambda _, answer: print("the app hears:", Gtk.ResponseType(answer).value_nick, dialog.get_filename(), flush=True))
GLib.timeout_add(1500, lambda: dialog.show() and False)
GLib.timeout_add(9000, Gtk.main_quit)
Gtk.main()
"""
for action in ("OPEN", "SAVE") if "org.gnome.gedit" in apps else ():
    print(f"\n---- {mode}, GTK 3's own way to ask (GtkFileChooserNative), in gedit's sandbox: {action}")
    place = os.path.getsize(work / "bus")
    process = subprocess.Popen(["flatpak", "run", "--user", "--command=python3", "org.gnome.gedit", "-c", NATIVE, action], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    wait(7)
    print("windows:", windows())
    run("grim", str(out / f"{mode}-gtk3-native-{action.lower()}.png"))
    wait(20, lambda: process.poll() is not None)
    print("it says:", process.communicate()[0].strip(), "\n       ", heard_since(place))
print("\nin Documents:", {path.name: path.read_text()[:60] for path in sorted(documents.iterdir())})
(documents / "Saved.txt").unlink(missing_ok=True)
monitor.kill()
vinput.kill()
os.killpg(sway.pid, signal.SIGKILL)
