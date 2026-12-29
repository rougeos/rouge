"""T482, a trial that never lands: what real apps of other toolkits, Flatpaks from Flathub, take of our settings under
our compositor. One JSON line for each thing seen; the pictures go to the job's files.

    survey.py names | today | start | qt"""
import collections, functools, io, json, os, re, signal, socket, subprocess, sys, time, traceback
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
APPS = [("org.gnome.Calculator", "libadwaita"), ("org.gnome.TextEditor", "libadwaita"), ("org.pulseaudio.pavucontrol", "GTK 4"), ("com.transmissionbt.Transmission", "GTK"),
        ("org.gnome.gedit", "GTK 3"), ("org.tenacityaudio.Tenacity", "GTK 3, wxWidgets"), ("org.kde.kcalc", "Qt 6, KDE"), ("org.qbittorrent.qBittorrent", "Qt 6"),
        ("org.kde.dolphin", "Qt 6, KDE"), ("org.kde.kclock", "Qt Quick, KDE")]
if sys.argv[1] == "names":
    print(*(app for app, _ in APPS))
    sys.exit()
HOME, RT, CONFIG, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["XDG_CONFIG_HOME"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t482")
PORTALS, STATE = Path("/usr/share/xdg-desktop-portal"), CONFIG / "desktop/appearance.json"
LIGHT, DARK = {"colorScheme": "light"}, {"colorScheme": "dark", "accentColor": "#9141ac"}
seen = 0


def said(word, /, **what):
    global seen
    seen += 1
    print(word, json.dumps(what, ensure_ascii=False), flush=True)


broken = []
# How KDE's file is written from now on: None, "in place" (the same file) or "renamed" (a new one over it).
kde_file = None
# Our own file, in a folder that every sandbox already sees (read only, at /run/host/user-share/icons).
LOOK = Path.home() / ".local/share/icons/rouge-look"
ARGS = {}


def goes_on(step):
    """A step that breaks says so and lets the next ones run; the part is broken all the same."""
    @functools.wraps(step)
    def run_it(*arguments, **named):
        try:
            step(*arguments, **named)
        except Exception:
            broken.append(step.__name__)
            traceback.print_exc()
    return run_it


def choose(state):
    """What the person's file says from now on: a new file, renamed over the old one."""
    STATE.parent.mkdir(parents=True, exist_ok=True)
    new = STATE.with_suffix(".new")
    new.write_text(json.dumps(state))
    if kde_file == "ours":
        LOOK.mkdir(parents=True, exist_ok=True)
        text = subprocess.run([sys.executable, "-B", str(HERE / "standin.py"), "file"], env={**os.environ, "STANDIN_STATE": str(new)}, capture_output=True, text=True, check=True).stdout
        (LOOK / ".new").write_text(text)
        (LOOK / ".new").rename(LOOK / "kdeglobals")
    elif kde_file:
        # The file first, as the portal's word makes a running app read it again. It is made from the new state.
        text = subprocess.run([sys.executable, "-B", str(HERE / "standin.py"), "file"], env={**os.environ, "STANDIN_STATE": str(new)}, capture_output=True, text=True, check=True).stdout
        put = CONFIG / ("kdeglobals" if kde_file == "in place" else ".kdeglobals.new")
        put.write_text(text)
        put.rename(CONFIG / "kdeglobals")
    new.rename(STATE)


def serve(backend):
    """Which program answers the settings portal from now on: ours, the stand-in, or none (as before T341)."""
    for name in ("portals/rouge.portal", "rouge-portals.conf"):
        (PORTALS / name).unlink(missing_ok=True)
        if backend != "none":
            (PORTALS / name).write_text((Path("/src/desktop/portal/units") / Path(name).name).read_text())
    program = "/src/desktop/portal/target/checked/rouge-portal" if backend == "ours" else f"/usr/bin/python3 -B {HERE}/standin.py"
    (W / "backend").write_text(f"#!/bin/sh\nexec {program} 2>>{W}/backend.log\n")
    (W / "backend").chmod(0o755)
    for name in ("rouge-portal", "xdg-desktop-por"):
        subprocess.run(["pkill", "-x", name])
    subprocess.run(["pkill", "-f", "standin.py"])
    time.sleep(1)
    said("PORTAL", backend=backend, **{key: ask_portal(*key.split(" ")) for key in ("org.gnome.desktop.interface font-name", "org.freedesktop.appearance color-scheme", "org.kde.kdeglobals.General font")})


def ask_portal(namespace, key):
    r = subprocess.run(["gdbus", "call", "--session", "--timeout", "30", "--dest", "org.freedesktop.portal.Desktop", "--object-path", "/org/freedesktop/portal/desktop",
                        "--method", "org.freedesktop.portal.Settings.ReadOne", namespace, key], capture_output=True, text=True)
    return (r.stdout or r.stderr).strip()[:120]


class Compositor:
    def __init__(self, name):
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY")}
        self.name, self.path = name, str(RT / f"{name}.control")
        self.log = open(W / f"{name}.log", "w")
        self.process = subprocess.Popen(["/src/desktop/compositor/target/checked/rouge-compositor", "--headless", "--size", "2560x1600", "--scale", "2", "--renderer", "pixman",
                                         "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none"], env=dict(env, ROUGE_COMPOSITOR_TEST_INPUT="1"), stdout=self.log, stderr=subprocess.STDOUT)
        if not until(lambda: os.path.exists(self.path), 20):
            raise RuntimeError("the compositor did not start: " + Path(self.log.name).read_text()[-1500:])
        subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"], check=True)

    def ask(self, request):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(20)
            s.connect(self.path)
            s.sendall((json.dumps(request) + "\n").encode())
            with s.makefile("rb") as f:
                answer = json.loads(f.readline())
                if answer.get("ok") and "bytes" in answer:
                    answer["png"] = f.read(answer["bytes"])
        return answer

    def windows(self):
        return [w for w in self.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def picture(self):
        return Image.open(io.BytesIO(self.ask({"cmd": "picture"})["png"])).convert("RGB")

    def stop(self):
        self.process.terminate()
        self.process.wait()


def until(test, seconds, pause=0.1):
    end = time.monotonic() + seconds
    while not (value := test()) and time.monotonic() < end:
        time.sleep(pause)
    return value


def run(comp, app, *words, options=(), env=None, wait=None, log=None):
    """`wait`: until it ends, and what it wrote."""
    # Flatpak without our patch 0008 leaves a file's mount out when its folder is not there yet.
    for version in ("gtk-3.0", "gtk-4.0"):
        (HOME / ".var/app" / app / "config" / version).mkdir(parents=True, exist_ok=True)
    argv = ["flatpak", "run", "--user", *options, app, *(words or ([] if options else ARGS.get(app, [])))]
    with open(W / (log or f"{app}.log"), "w") as out:
        p = subprocess.Popen(argv, env={**os.environ, "WAYLAND_DISPLAY": comp.name, **(env or {})}, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
    if wait is None:
        return p
    try:
        p.wait(wait)
    except subprocess.TimeoutExpired:
        subprocess.run(["flatpak", "kill", app], capture_output=True)
    return Path(out.name).read_text(errors="replace")


def close(comp, app):
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    until(lambda: not comp.windows(), 10, 0.2)


def files_open():
    """The files that sandboxed programs have mapped."""
    names = set()
    for p in Path("/proc").glob("[0-9]*"):
        try:
            if (p / "root/.flatpak-info").exists():
                names |= {line.split(None, 5)[5].strip() for line in (p / "maps").read_text().splitlines() if "/" in line}
        except (OSError, IndexError):
            pass
    return names


def look(comp, name):
    """A picture of the windows, and what can be read from it."""
    windows, shot = comp.windows(), comp.picture()
    if not windows:
        return {"window": None}
    w = max(windows, key=lambda w: w["width"] * w["height"])
    box = [round(2 * v) for v in (w["x"], w["y"], w["x"] + w["width"], w["y"] + w["height"])]
    whole = [round(2 * v) for v in (min(w["x"] for w in windows) - 20, min(w["y"] for w in windows) - 50, max(w["x"] + w["width"] for w in windows) + 20, max(w["y"] + w["height"] for w in windows) + 20)]
    shot.crop((max(whole[0], 0), max(whole[1], 0), min(whole[2], shot.width), min(whole[3], shot.height))).save(OUT / f"{name}.png")
    inside = shot.crop((max(box[0], 0), max(box[1], 0), min(box[2], shot.width), min(box[3], shot.height)))
    counts = collections.Counter(inside.getdata())
    strong = [(n, "#%02x%02x%02x" % c) for c, n in counts.most_common(4000) if max(c) - min(c) > 60][:4]
    return {"window": [w["width"], w["height"]], "windows": len(windows), "framed by us": w.get("decorated"), "toolkit": w.get("toolkit"), "most": ["#%02x%02x%02x" % c for c, _ in counts.most_common(3)],
            "strong colors": [f"{c} {n}" for n, c in strong]}


def libraries(names):
    found = {Path(n).name for n in names}
    has = lambda start: any(n.startswith(start) for n in found)
    return {"toolkits": [label for label, start in (("GTK 4", "libgtk-4"), ("libadwaita", "libadwaita-1"), ("GTK 3", "libgtk-3"), ("Qt 6", "libQt6Gui"), ("Qt 5", "libQt5Gui")) if has(start)],
            "Qt's theme and style": sorted(Path(n).name for n in names if "/platformthemes/" in n or "/styles/" in n),
            "fonts": sorted(Path(n).name for n in names if n.lower().endswith((".ttf", ".otf", ".ttc", ".pfb", ".t1")))}


@goes_on
def one(comp, app, tag, env=None, turns=True):
    """An app started in light, turned to dark while it runs, and started again in dark."""
    choose(LIGHT)
    time.sleep(0.5)
    start = time.monotonic()
    run(comp, app, env=env)
    if not until(comp.windows, 60, 0.05):
        said("APP", app=app, tag=tag, result="no window", last=(W / f"{app}.log").read_text(errors="replace")[-500:])
        close(comp, app)
        return
    took = round(time.monotonic() - start, 1)
    time.sleep(6)
    said("APP", app=app, tag=tag, state="light", **look(comp, f"{app}-{tag}-1light"), first_window_s=took, **libraries(files_open()))
    if turns:
        choose(DARK)
        time.sleep(4)
        said("APP", app=app, tag=tag, state="turned dark, purple, while it runs", **look(comp, f"{app}-{tag}-2turned"))
    close(comp, app)
    choose(DARK)
    time.sleep(0.5)
    run(comp, app, env=env)
    until(comp.windows, 60, 0.05)
    time.sleep(6)
    said("APP", app=app, tag=tag, state="dark, purple", **look(comp, f"{app}-{tag}-3dark"), fonts=libraries(files_open())["fonts"])
    close(comp, app)


@goes_on
def probe(comp, kind, tag, env=None):
    """What a toolkit itself says it was told, in a sandbox."""
    base = Path(W / "pyqt").read_text().strip()
    app, script = (base.split("/")[1], "probe_qt.py") if kind == "qt" else ("org.gnome.gedit", "probe_gtk.py")
    for state, name in ((LIGHT, "light"), (DARK, "dark, purple")):
        choose(state)
        time.sleep(0.5)
        got = run(comp, app, str(HERE / script), *([] if kind == "qt" else [kind]), options=["--command=python3", f"--filesystem={HERE}:ro", "--socket=wayland"], env=env, wait=60, log="probe.log")
        told = re.findall(r"^TOLD (.*)", got, re.M)
        said("PROBE", kind=kind, tag=tag, state=name, **(json.loads(told[-1]) if told else {"broken": got[-700:]}))


def today():
    """Everything as on the image: our portal, the raised text of GTK's apps, no variable for any toolkit."""
    serve("ours")
    subprocess.run(["/src/desktop/portal/target/checked/rouge-gtk-style", "on"], check=True)
    said("STYLE", switch=(RT / "rouge-gtk-style").read_text().split(), gtk3=(CONFIG / "gtk-3.0/gtk.css").read_text(), gtk4=(CONFIG / "gtk-4.0/gtk.css").read_text())
    comp = Compositor("wl-today")
    try:
        for kind in ("4.0", "3.0", "adw", "qt"):
            probe(comp, kind, "today")
        for app, _ in APPS:
            one(comp, app, "today")
    finally:
        comp.stop()


def start():
    """How long a GTK app takes to its first window: with nobody behind the settings portal, and with ours."""
    for backend in ("ours", "none", "ours", "none"):
        serve(backend)
        comp = Compositor(f"wl-start-{seen}")
        try:
            for app in ("org.gnome.Calculator", "org.gnome.gedit"):
                took = []
                for _ in range(3):
                    began = time.monotonic()
                    run(comp, app)
                    took.append(round(time.monotonic() - began, 2) if until(comp.windows, 60, 0.02) else None)
                    close(comp, app)
                said("START", backend=backend, app=app, seconds=took)
        finally:
            comp.stop()


KDE = {"QT_QPA_PLATFORMTHEME": "kde", "PLASMA_INTEGRATION_USE_PORTAL": "1"}


def qt():
    """Qt's font and colors with no file: two variables, and KDE's names answered by the portal. Each alone too."""
    watch = subprocess.Popen(["dbus-monitor", "--session", "type='method_call',interface='org.freedesktop.portal.Settings'", "type='method_call',interface='org.freedesktop.portal.FileChooser'"],
                             stdout=open(W / "monitor.log", "w"), stderr=subprocess.STDOUT)
    try:
        for tag, backend, env in (("variables", "ours", KDE), ("names", "standin", None), ("both", "standin", KDE), ("both, dialogs its own", "standin", {"QT_QPA_PLATFORMTHEME": "kde"})):
            serve(backend)
            comp = Compositor(f"wl-qt-{seen}")
            try:
                before = (W / "monitor.log").stat().st_size
                probe(comp, "qt", tag, env)
                asked = (W / "monitor.log").read_bytes()[before:].decode(errors="replace")
                said("ASKED", tag=tag, names=sorted(set(re.findall(r'string "(org\.kde[^"]*)"', asked))), file_dialogs=len(re.findall(r"member=(?:OpenFile|SaveFile)\b", asked)))
                if tag in ("variables", "both"):
                    for app in ("org.kde.kcalc", "org.qbittorrent.qBittorrent", "org.kde.dolphin", "org.kde.kclock"):
                        one(comp, app, tag, env)
                elif tag == "names":
                    one(comp, "org.kde.kcalc", tag, env)
            finally:
                comp.stop()
    finally:
        watch.terminate()


COLORED = {"isColoringOtherApps": True}


def colors():
    """Our colors in libadwaita's apps: asked for or not, light and dark, high contrast, an app that forces dark or has
    an accent of its own, an app on an older GNOME, and the other GTK apps, which should change in nothing."""
    serve("ours")
    style = lambda: subprocess.run(["/src/desktop/portal/target/checked/rouge-gtk-style", "on"], check=True)
    comp = Compositor("wl-colors")
    small = lambda kind: run(comp, "org.gnome.gedit", str(HERE / "probe_adw.py"), kind, options=["--command=python3", f"--filesystem={HERE}:ro", "--socket=wayland"], log="probe.log")

    def shot(name, state, turn=None):
        if not until(comp.windows, 60, 0.05):
            said("COLORS", what=name, result="no window", last=(W / "probe.log").read_text(errors="replace")[-600:])
            return
        time.sleep(5)
        said("COLORS", what=name, state=state, **look(comp, name))
        for again, then in turn or ():
            choose(then)
            time.sleep(3)
            said("COLORS", what=f"{name}-{again}", state=then, **look(comp, f"{name}-{again}"))

    try:
        for ours in ({}, COLORED):
            word = "ours" if ours else "theirs"
            light, dark = {"colorScheme": "light", **ours}, {"colorScheme": "dark", **ours}
            choose(light)
            style()
            for kind in ("plain", "dark", "own"):
                choose(light)
                small(kind)
                shot(f"small-{kind}-{word}-light", light, [("turned", dark), ("contrast", {"contrast": "high", **dark}), ("back", light)] if kind == "plain" else None)
                close(comp, "org.gnome.gedit")
            apps = ["org.gnome.Calculator", "org.gnome.TextEditor", "org.pulseaudio.pavucontrol", "org.gnome.gedit", (W / "old").read_text().strip()]
            for app in apps:
                choose(light)
                run(comp, app)
                shot(f"{app}-{word}-light", light, [("turned", dark)])
                if ours and app == apps[-1]:
                    said("OLD", app=app, runtime=subprocess.run(["flatpak", "--user", "info", "-r", app], capture_output=True, text=True).stdout.strip(), says=(W / f"{app}.log").read_text(errors="replace")[-800:])
                close(comp, app)
    finally:
        comp.stop()


def accent():
    """Our colors with an accent of the person's own: from the app's start, and chosen while it runs."""
    serve("ours")
    style = lambda: subprocess.run(["/src/desktop/portal/target/checked/rouge-gtk-style", "on"], check=True)
    comp = Compositor("wl-accent")
    blue = {"accentColor": "#2b7fff", **COLORED}
    try:
        for word, first, then in (("blue", {"colorScheme": "light", **blue}, {"colorScheme": "dark", **blue}), ("yellow", {"colorScheme": "light", **COLORED}, {"colorScheme": "light", **blue})):
            choose(first)
            style()
            run(comp, "org.gnome.gedit", str(HERE / "probe_adw.py"), "plain", options=["--command=python3", f"--filesystem={HERE}:ro", "--socket=wayland"], log="probe.log")
            if not until(comp.windows, 60, 0.05):
                said("ACCENT", what=word, result="no window", last=(W / "probe.log").read_text(errors="replace")[-600:])
                continue
            time.sleep(5)
            said("ACCENT", what=word, state=first, **look(comp, f"accent-{word}"))
            choose(then)
            style()
            time.sleep(3)
            said("ACCENT", what=f"{word}-then", state=then, **look(comp, f"accent-{word}-then"))
            close(comp, "org.gnome.gedit")
    finally:
        comp.stop()


def qtfile():
    """KDE's own file, which a sandbox reads only when it is let: beside the portal's names, alone, and written in two
    ways. And with none of it: our font as what the sandbox's font settings call sans-serif."""
    global kde_file
    apps = ("org.kde.kcalc", "org.qbittorrent.qBittorrent", "org.kde.dolphin", "org.kde.kclock")
    for app in apps:
        said("ASKS", app=app, permissions=[l for l in subprocess.run(["flatpak", "--user", "info", "--show-permissions", app], capture_output=True, text=True).stdout.splitlines() if l.startswith(("filesystems", "[Env", "QT", "PLASMA", "KDE"))])

    def each(tag, backend, env, names):
        serve(backend)
        comp = Compositor(f"wl-file-{seen}")
        try:
            if env:
                probe(comp, "qt", tag, env)
            for app in names:
                one(comp, app, tag, env)
        finally:
            comp.stop()

    alias = "".join(f"<alias binding='same'><family>{generic}</family><prefer><family>{ours}</family></prefer></alias>" for generic, ours in (("sans-serif", "Inter Variable"), ("Sans Serif", "Inter Variable"), ("monospace", "Fira Code")))
    for app in apps:
        conf = HOME / ".var/app" / app / "config/fontconfig/fonts.conf"
        conf.parent.mkdir(parents=True, exist_ok=True)
        conf.write_text(f"<?xml version='1.0'?><!DOCTYPE fontconfig SYSTEM 'urn:fontconfig:fonts.dtd'><fontconfig>{alias}</fontconfig>")
    each("alias", "ours", None, apps)
    for app in apps:
        (HOME / ".var/app" / app / "config/fontconfig/fonts.conf").unlink()
    subprocess.run(["flatpak", "--user", "override", "--filesystem=xdg-config/kdeglobals:ro"], check=True)
    kde_file = "in place"
    each("file, all", "standin", KDE, apps)
    each("file alone", "ours", None, apps)
    kde_file = "renamed"
    each("file, renamed", "standin", KDE, ("org.kde.dolphin",))


def inside(app, what):
    """What a program in the app's sandbox is told and can read."""
    script = ('echo "DIRS=$XDG_CONFIG_DIRS THEME=$QT_QPA_PLATFORMTHEME PORTAL=$PLASMA_INTEGRATION_USE_PORTAL"; '
              'echo "PERSONS=$(cat "$XDG_CONFIG_HOME/kdeglobals" "$1/kdeglobals" 2>/dev/null | grep -c person-only-marker)"; '
              'echo "OURS=$(grep -c . /run/host/user-share/icons/rouge-look/kdeglobals 2>/dev/null)"; '
              'echo "WRITE=$(touch /run/host/user-share/icons/rouge-look/x 2>/dev/null && echo yes || echo no)"; '
              'ls /etc/xdg/kdeglobals /app/etc/xdg/kdeglobals 2>/dev/null')
    r = subprocess.run(["flatpak", "run", "--user", "--command=sh", app, "-c", script, "sh", str(CONFIG)], capture_output=True, text=True, timeout=60)
    said("INSIDE", app=app, what=what, told=(r.stdout or r.stderr[-400:]).split("\n"))


def override(*words):
    subprocess.run(["flatpak", "--user", "override", *words], check=True)


def ours():
    """A file of ours, with only our font and colors, where KDE's library looks after the app's own folder. The person's
    file holds a line of their own, and no app may read it."""
    global kde_file
    apps = ("org.kde.kcalc", "org.qbittorrent.qBittorrent", "org.kde.dolphin", "org.kde.kclock")
    (CONFIG / "kdeglobals").parent.mkdir(parents=True, exist_ok=True)
    (CONFIG / "kdeglobals").write_text("[Private]\nsecret=person-only-marker\n")
    (HOME / "user/Documents").mkdir(parents=True, exist_ok=True)
    for name in ("Holiday plans.txt", "Budget.ods", "Photo of the garden.jpg"):
        (HOME / "user" / name).write_text("x")
    ARGS["org.kde.dolphin"] = [str(HOME / "user")]
    conf = HOME / ".var/app/org.qbittorrent.qBittorrent/config/qBittorrent/qBittorrent.conf"
    conf.parent.mkdir(parents=True, exist_ok=True)
    conf.write_text("[LegalNotice]\nAccepted=true\n")
    kde_file = "ours"
    choose(LIGHT)
    # The control of the reading: as the apps ask in their manifests, they do read the person's file.
    for app in apps:
        inside(app, "as the app asks")
    dirs = "XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg"
    # As the image's ceiling and global override would have it.
    override("--nofilesystem=host", "--nofilesystem=home", "--nofilesystem=xdg-config/kdeglobals", "--filesystem=~/user",
             "--env=QT_QPA_PLATFORMTHEME=kde", "--env=PLASMA_INTEGRATION_USE_PORTAL=1", "--env=" + dirs)
    for app in apps:
        inside(app, "our way")

    def each(tag, backend, names, asks=False):
        serve(backend)
        comp = Compositor(f"wl-ours-{seen}")
        try:
            if asks:
                probe(comp, "qt", tag)
            for app in names:
                one(comp, app, tag)
        finally:
            comp.stop()

    each("names", "standin", apps, asks=True)
    each("nonames", "ours", apps)
    override("--env=XDG_CONFIG_DIRS=/app/etc/xdg:/etc/xdg")
    each("control", "standin", ("org.kde.kcalc",))


part = {"ours": ours, "qtfile": qtfile, "today": today, "start": start, "qt": qt, "colors": colors, "accent": accent}[sys.argv[1]]
try:
    part()
except Exception:
    traceback.print_exc()
    sys.exit(1)
finally:
    print("the backend's log:", (W / "backend.log").read_text(errors="replace")[-1500:] if (W / "backend.log").exists() else "none", flush=True)
if broken:
    sys.exit(f"BROKEN in {sys.argv[1]}: {broken}")
print(f"WHOLE {sys.argv[1]}: {seen}", flush=True)
