"""T2534, a trial that never lands: KDE's apps from Flathub in their sandboxes under our compositor, with the real
rouge-portal and the real writer, started by the shipped .path and .service units in the job user's service manager.

    survey.py clean | never | old | marker
"""
import collections, io, json, os, signal, socket, subprocess, sys, time, traceback
from pathlib import Path

from gi.repository import Gio, GLib
from PIL import Image

MODE = sys.argv[1]
HOME, RT, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t2534")
CONFIG, DATA = Path(os.environ["XDG_CONFIG_HOME"]), Path(os.environ["XDG_DATA_HOME"])
PORTALS, STATE = Path("/usr/share/xdg-desktop-portal"), HOME / "config/desktop/appearance.json"
LOOK = DATA / "icons/rouge-look/kdeglobals"
UNITS = Path("/src/desktop/portal/units")
MANAGER = {**os.environ, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RT}/bus"}
APPS = {"org.kde.kcalc": "qt-widgets", "org.qbittorrent.qBittorrent": "qt-widgets", "org.kde.kclock": "qt-kde", "org.kde.dolphin": "qt-widgets"}
LIGHT, DARK, GREEN = {"colorScheme": "light"}, {"colorScheme": "dark", "accentColor": "#9141ac"}, {"colorScheme": "dark", "accentColor": "#2ec27e"}
reds, seen = [], 0


def check(what, ok, found=""):
    global seen
    seen += 1
    print(f"CHECK {'OK ' if ok else 'RED'} {what}  [{found}]", flush=True)
    if not ok:
        reds.append(what)


def until(test, seconds, pause=0.1):
    end = time.monotonic() + seconds
    while not (value := test()) and time.monotonic() < end:
        time.sleep(pause)
    return value


def systemctl(*words):
    return subprocess.run(["systemctl", "--user", *words], env=MANAGER, capture_output=True, text=True)


def units():
    """The shipped units, with this build's program and the session's two folders."""
    there = RT / "systemd/user"
    there.mkdir(parents=True, exist_ok=True)
    service = (UNITS / "rouge-portal-gtk-style.service").read_text()
    shipped = "ExecStart=/usr/libexec/rouge-portal/rouge-gtk-style on\n"
    assert service.count(shipped) == 1
    put = f"Environment=XDG_CONFIG_HOME={CONFIG} XDG_DATA_HOME={DATA} XDG_RUNTIME_DIR={RT}\nExecStart=/src/desktop/portal/target/checked/rouge-gtk-style on\n"
    (there / "rouge-portal-gtk-style.service").write_text(service.replace(shipped, put))
    (there / "rouge-portal-gtk-style.path").write_text((UNITS / "rouge-portal-gtk-style.path").read_text())
    systemctl("daemon-reload")


def scheme(state):
    return f"ColorScheme=Rouge{'Dark' if state['colorScheme'] == 'dark' else 'Light'}-{state.get('accentColor', '#f0b100')[1:]}"


def in_file():
    groups, group = {}, None
    for line in (LOOK.read_text() if LOOK.is_file() else "").splitlines():
        if line.startswith("["):
            group = "org.kde.kdeglobals." + line[1:-1]
        elif line:
            key, value = line.split("=", 1)
            groups.setdefault(group, {})[key] = value
    return groups


def told():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    answer = bus.call_sync("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings", "ReadAll",
                           GLib.Variant("(as)", (["org.kde.kdeglobals.*"],)), None, 0, 20000, None)
    return answer.unpack()[0]


def choose(state):
    """What Settings does: a new file renamed over the old one. The units and the portal both see it, as in the image."""
    new = STATE.with_suffix(".new")
    new.write_text(json.dumps(state))
    new.rename(STATE)
    follows = until(lambda: scheme(state) in (LOOK.read_text() if LOOK.is_file() else "").splitlines(), 5)
    check("the file follows", follows, scheme(state))
    time.sleep(0.5)
    a, b = in_file(), told()
    check("the file and the portal say the same", a == b and len(a) == 10, f"{sum(map(len, a.values()))} and {sum(map(len, b.values()))} values; portal says {b.get('org.kde.kdeglobals.General', {}).get('ColorScheme')}")


def serve():
    for name in ("portals/rouge.portal", "rouge-portals.conf"):
        (PORTALS / name).write_text((UNITS / Path(name).name).read_text())
    (W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
    (W / "backend").chmod(0o755)
    for name in ("rouge-portal", "xdg-desktop-por"):
        subprocess.run(["pkill", "-x", name])
    time.sleep(1)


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
                if not answer.get("ok"):
                    raise RuntimeError(f"{request}: {answer}")
                if "bytes" in answer:
                    answer["png"] = f.read(answer["bytes"])
        return answer

    def windows(self):
        return [w for w in self.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def stop(self):
        self.process.terminate()
        self.process.wait()


def mapped():
    names = set()
    for p in Path("/proc").glob("[0-9]*"):
        try:
            if (p / "root/.flatpak-info").exists():
                names |= {line.split(None, 5)[5].strip().rsplit("/", 1)[-1] for line in (p / "maps").read_text().splitlines() if "/" in line}
        except (OSError, IndexError):
            pass
    return sorted(n for n in names if any(word in n for word in ("Qt6Widgets", "Qt6Quick", "qqc2", "quickcontrols", "PlatformTheme", "Kirigami.so")))


def look(comp, app, tag, state, judged=True):
    """A picture of the app's window, and how much of it is light, dark and the accent."""
    windows = comp.windows()
    shot = Image.open(io.BytesIO(comp.ask({"cmd": "picture"})["png"])).convert("RGB")
    shot.save(OUT / f"{app}-{tag}.png")
    if not windows:
        return check(f"{app} {tag}: a window", False)
    w = windows[0]
    crop = shot.crop(tuple(int(v * 2) for v in (w["x"], w["y"], w["x"] + w["width"], w["y"] + w["height"])))
    counts = collections.Counter(crop.getdata())
    total = sum(counts.values())
    light = sum(n for c, n in counts.items() if min(c) >= 215) / total
    dark = sum(n for c, n in counts.items() if max(c) <= 90) / total
    accent = tuple(int(state.get("accentColor", "#f0b100")[i:i + 2], 16) for i in (1, 3, 5))
    accented = sum(n for c, n in counts.items() if max(abs(a - b) for a, b in zip(c, accent)) <= 3)
    found = f"light {light:.2f}, dark {dark:.2f}, accent pixels {accented}, window {w['width']}x{w['height']}, toolkit {w.get('toolkit')}"
    is_dark = state["colorScheme"] == "dark"
    ok = (dark > 0.6 and light < 0.3) if is_dark else (light > 0.6 and dark < 0.3)
    if judged:
        check(f"{app} {tag}: {'dark' if is_dark else 'light'}", ok, found)
    else:
        print(f"NOTE {app} {tag}: {'as wanted' if ok else 'not whole'}  [{found}]", flush=True)


def start(comp, app):
    words = [str(HOME / "user")] if app == "org.kde.dolphin" else []
    with open(W / f"{app}.log", "w") as out:
        p = subprocess.Popen(["flatpak", "run", "--user", app, *words], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
    check(f"{app}: a window comes", until(comp.windows, 60, 0.05), (W / f"{app}.log").read_text(errors="replace")[-300:] if not comp.windows() else "")
    time.sleep(6)
    return p


def close(comp, app, p):
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    try:
        p.wait(10)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
    until(lambda: not comp.windows(), 10)


def inside(app):
    """What a program in the app's sandbox is told and can read."""
    script = ('echo "DIRS=$XDG_CONFIG_DIRS THEME=$QT_QPA_PLATFORMTHEME PORTAL=$PLASMA_INTEGRATION_USE_PORTAL"; '
              'echo "PERSONS=$(cat "$XDG_CONFIG_HOME/kdeglobals" "$1/kdeglobals" "$HOME/.config/kdeglobals" 2>/dev/null | grep -c person-only-marker)"; '
              'echo "OURS=$(grep -c . /run/host/user-share/icons/rouge-look/kdeglobals 2>/dev/null)"; '
              'echo "WRITE=$(touch /run/host/user-share/icons/rouge-look/x 2>/dev/null && echo yes || echo no)"')
    r = subprocess.run(["flatpak", "run", "--user", "--command=sh", app, "-c", script, "sh", str(CONFIG)], capture_output=True, text=True, timeout=60)
    return dict(line.split("=", 1) for line in r.stdout.splitlines() if "=" in line) or {"broken": r.stderr[-300:]}


def override(*words):
    subprocess.run(["flatpak", "--user", "override", *words], check=True)


def main():
    apps = list(APPS) if MODE == "clean" else ["org.kde.kclock" if MODE == "stale" else "org.kde.kcalc"]
    for own in (CONFIG / "kdeglobals", HOME / ".config/kdeglobals"):
        own.parent.mkdir(parents=True, exist_ok=True)
        own.write_text("[Private]\nsecret=person-only-marker\n")
    (HOME / "user/Documents").mkdir(parents=True, exist_ok=True)
    for name in ("Holiday plans.txt", "Budget.ods", "Photo of the garden.jpg"):
        (HOME / "user" / name).write_text("x")
    conf = HOME / ".var/app/org.qbittorrent.qBittorrent/config/qBittorrent/qBittorrent.conf"
    conf.parent.mkdir(parents=True, exist_ok=True)
    conf.write_text("[LegalNotice]\nAccepted=true\n")
    for app in apps:
        (HOME / ".var/app" / app / "config").mkdir(parents=True, exist_ok=True)
    # As the image's global override has it (os/elements/rouge/flatpak-config.bst), with the three lines asked for.
    override("--reset")
    override("--nofilesystem=host", "--nofilesystem=home", "--nofilesystem=xdg-config/kdeglobals", "--filesystem=~/user",
             "--filesystem=xdg-config/gtk-4.0/gtk.css:ro", "--filesystem=xdg-config/gtk-3.0/gtk.css:ro",
             "--env=QT_QPA_PLATFORMTHEME=kde", "--env=PLASMA_INTEGRATION_USE_PORTAL=1", "--env=XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg")
    if MODE == "marker":
        override("--filesystem=xdg-config/kdeglobals:ro")
    # A new account: no icons folder.
    systemctl("stop", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")
    subprocess.run(["rm", "-rf", str(DATA / "icons")], check=True)
    STATE.write_text(json.dumps(LIGHT))
    if MODE == "clean":
        check("control: with no icons folder a sandbox has no such folder", inside("org.kde.kcalc").get("OURS") in ("", "0"), inside("org.kde.kcalc"))
    # The base system's lines, as the document gives them, by the person's own systemd-tmpfiles.
    lines = (UNITS.parent / "docs/gtk-style.md").read_text().split("`systemd-tmpfiles`:")[1].split("```")[1].strip()
    (W / "lines.conf").write_text(lines + "\n")
    made = subprocess.run(["systemd-tmpfiles", "--user", "--create", str(W / "lines.conf")], env=MANAGER, capture_output=True, text=True)
    check("the lines for the base system make the folders", made.returncode == 0 and (DATA / "icons/rouge-look").is_dir() and (CONFIG / "gtk-4.0").is_dir(), made.stderr[-300:])
    units()
    started = systemctl("start", "rouge-portal-gtk-style.service", "rouge-portal-gtk-style.path")
    check("the unit starts", started.returncode == 0, started.stderr + systemctl("status", "rouge-portal-gtk-style.service").stdout[-600:])
    check("on a new account the writer wrote its file there", LOOK.is_file(), str(LOOK))
    for app in apps:
        got = inside(app)
        check(f"{app}: the sandbox reads our file, cannot write it", got.get("OURS", "0") not in ("", "0") and got.get("WRITE") == "no", got)
        check(f"{app}: none of the person's own kdeglobals", got.get("PERSONS") == "0", got)
    serve()
    comp = Compositor(f"wl-{MODE}")
    try:
        for app in apps:
            part = app != "org.kde.dolphin"
            choose(LIGHT)
            p = start(comp, app)
            print("MAPS", app, mapped(), flush=True)
            toolkit = comp.windows()[0].get("toolkit")
            check(f"{app}: the compositor knows its toolkit", toolkit == APPS[app], toolkit)
            look(comp, app, "1-light", LIGHT)
            choose(DARK)
            time.sleep(4)
            look(comp, app, "2-turned-dark", DARK, part)
            choose(GREEN)
            time.sleep(4)
            look(comp, app, "3-accent-alone", GREEN, part)
            choose(LIGHT)
            time.sleep(4)
            look(comp, app, "4-turned-light", LIGHT, part)
            close(comp, app, p)
            choose(DARK)
            p = start(comp, app)
            look(comp, app, "5-dark-start", DARK)
            close(comp, app, p)
    finally:
        comp.stop()
        systemctl("stop", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")
    for own in (CONFIG / "kdeglobals", HOME / ".config/kdeglobals"):
        check("the person's file is as it was", own.read_text() == "[Private]\nsecret=person-only-marker\n", own)


try:
    main()
except Exception:
    traceback.print_exc()
    sys.exit(2)
print(f"{seen} checks, {len(reds)} red: {reds[:12]}")
if MODE != "clean" and reds:
    print("RED-SEEN", MODE)
print(f"WHOLE {MODE}")
sys.exit(1 if MODE == "clean" and reds else 0)
