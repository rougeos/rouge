"""T2534, a trial that never lands: KCalc and KClock from Flathub with the three variables, the real portal and the
real writer by its shipped units, and the lowest contrast of words in every state of our file.

    names.py clean | always      (always: a portal that answers KDE's names whatever the file holds)
"""
import collections, json, os, signal, subprocess, sys, time, traceback
from pathlib import Path

from gi.repository import Gio, GLib

import compat, fb
from compat import DATA, HOME, OUT, PORTALS, STATE, UNITS, W, Compositor, until

MODE = sys.argv[1]
RT, CONFIG = Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["XDG_CONFIG_HOME"])
LOOK = DATA / "icons/rouge-look/kdeglobals"
MANAGER = {**os.environ, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RT}/bus"}
seen, starts = 0, 0


def systemctl(*words):
    return subprocess.run(["systemctl", "--user", *words], env=MANAGER, capture_output=True, text=True)


def units():
    there = RT / "systemd/user"
    there.mkdir(parents=True, exist_ok=True)
    service = (UNITS / "rouge-portal-gtk-style.service").read_text()
    shipped = "ExecStart=/usr/libexec/rouge-portal/rouge-gtk-style on\n"
    assert service.count(shipped) == 1
    put = f"Environment=XDG_CONFIG_HOME={CONFIG} XDG_DATA_HOME={DATA} XDG_RUNTIME_DIR={RT}\nExecStart=/src/desktop/portal/target/checked/rouge-gtk-style on\n"
    (there / "rouge-portal-gtk-style.service").write_text(service.replace(shipped, put))
    (there / "rouge-portal-gtk-style.path").write_text((UNITS / "rouge-portal-gtk-style.path").read_text())
    systemctl("daemon-reload")


def holds(scheme):
    return LOOK.is_file() and f"ColorScheme=Rouge{scheme.title()}-f0b100" in LOOK.read_text().splitlines()


def choose(scheme, writer):
    """What Settings does: a new file renamed over the old one. With `writer`, its units run and write ours."""
    if writer:
        started = systemctl("start", "rouge-portal-gtk-style.path")
        assert started.returncode == 0, started.stderr
    else:
        systemctl("stop", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")
    new = STATE.with_suffix(".new")
    new.write_text(json.dumps({"colorScheme": scheme}))
    new.rename(STATE)
    if writer:
        systemctl("reset-failed", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")
        systemctl("start", "rouge-portal-gtk-style.service")
        assert until(lambda: holds(scheme), 10), f"the writer did not write {scheme}"
    time.sleep(4)


def delete():
    systemctl("stop", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")
    LOOK.unlink(missing_ok=True)
    time.sleep(4)


def known():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    answer = bus.call_sync("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings", "ReadAll",
                           GLib.Variant("(as)", (["org.kde.kdeglobals.*"],)), None, 0, 20000, None)
    return sum(map(len, answer.unpack()[0].values()))


def measure(comp, app, case, step):
    global seen
    windows = comp.windows()
    if not windows:
        print(f"BROKEN {app} {case} {step}: no window", flush=True)
        return
    window = max(windows, key=lambda w: w["width"] * w["height"])
    shot = fb.picture(comp)
    contrast, grounds = {}, {}
    for name, rect in fb.WORDS[app].items():
        contrast[name] = fb.reads(shot, window, rect)
        x, y, w, h = rect
        crop = shot.crop(tuple(int(v * 2) for v in (window["x"] + x, window["y"] + y, window["x"] + x + w, window["y"] + y + h)))
        grounds[name] = "dark" if fb.lum(collections.Counter(crop.getdata()).most_common(1)[0][0]) < 0.18 else "light"
    state = json.loads(STATE.read_text())["colorScheme"]
    file = "none" if not LOOK.is_file() else next((s for s in ("light", "dark") if holds(s)), "other")
    seen += 1
    print("M", json.dumps(dict(mode=MODE, app=app, case=case, step=step, look=state, file=file, names=known(), contrast=contrast, ground=grounds)), flush=True)
    shot.resize((640, 400)).save(W / f"{app}-{case}-{step}.png")


def start(app, keep=False):
    global starts
    if not keep:
        subprocess.run(["rm", "-rf", str(HOME / ".var/app" / app)], check=True)
    comp = Compositor(f"wl-{MODE}-{starts}")
    starts += 1
    with open(W / f"{app}.log", "w") as out:
        p = subprocess.Popen(["flatpak", "run", "--user", app], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
    until(lambda: comp.windows() or p.poll() is not None, 60, 0.1)
    time.sleep(8)
    windows = comp.windows()
    if windows and app == "org.kde.kcalc":
        window = max(windows, key=lambda w: w["width"] * w["height"])
        for x in (56, 160, 264):
            comp.ask({"cmd": "test_click", "x": window["x"] + x, "y": window["y"] + 236})
            time.sleep(0.3)
        time.sleep(1)
    return comp, p


def close(app, started):
    comp, p = started
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    try:
        p.wait(10)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
    comp.stop()


def other(scheme):
    return "light" if scheme == "dark" else "dark"


def app_cases(app):
    # Started with the file there, and missing (its folder there).
    for scheme in ("light", "dark"):
        for present in (True, False):
            choose(scheme, present)
            if not present:
                delete()
            case = f"{scheme}-{'file' if present else 'nofile'}"
            running = start(app)
            measure(running[0], app, case, "1-start")
            close(app, running)
    if MODE != "clean":
        return
    for first in ("light", "dark"):
        # The look switched while it runs, and back.
        choose(first, True)
        running = start(app)
        case = f"switch-from-{first}"
        measure(running[0], app, case, "1-start")
        choose(other(first), True)
        measure(running[0], app, case, "2-switched")
        choose(first, True)
        measure(running[0], app, case, "3-back")
        # The writer held back: the look changes and our file still holds the old one.
        choose(other(first), False)
        measure(running[0], app, case, "4-switched-file-old")
        choose(other(first), True)
        measure(running[0], app, case, "5-file-written")
        close(app, running)
        # The file deleted while it runs, then the look switched with no file, then written.
        choose(first, True)
        running = start(app)
        case = f"delete-from-{first}"
        measure(running[0], app, case, "1-start")
        delete()
        measure(running[0], app, case, "2-deleted")
        choose(other(first), False)
        measure(running[0], app, case, "3-switched-without-file")
        choose(other(first), True)
        measure(running[0], app, case, "4-written")
        # Deleted, and the app started again with what it kept.
        delete()
        close(app, running)
        running = start(app, keep=True)
        measure(running[0], app, case, "5-deleted-started-again")
        close(app, running)
        choose(first, False)
        running = start(app, keep=True)
        measure(running[0], app, case, "6-started-again-other-look")
        close(app, running)


def main():
    for name in ("portals/rouge.portal", "rouge-portals.conf"):
        (PORTALS / name).write_text((UNITS / name.split("/")[-1]).read_text())
    (W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
    (W / "backend").chmod(0o755)
    subprocess.run(["flatpak", "--user", "override", "--reset"], check=True)
    subprocess.run(["flatpak", "--user", "override", *compat.THREE], check=True)
    for folder in ("icons/rouge-look",):
        (DATA / folder).mkdir(parents=True, exist_ok=True)
    for name in ("gtk-3.0", "gtk-4.0"):
        (CONFIG / name).mkdir(parents=True, exist_ok=True)
    STATE.write_text(json.dumps({"colorScheme": "light"}))
    units()
    apps = (W / "apps").read_text().split() if MODE == "clean" else ["org.kde.kcalc"]
    for app in apps:
        app_cases(app)
        # One sheet for each app, to see that the places measured hold the words.
        shots = sorted(W.glob(f"{app}-*.png"))
        page = fb.Image.new("RGB", (640 * 4, 420 * ((len(shots) + 3) // 4)), "white")
        draw = fb.ImageDraw.Draw(page)
        for n, path in enumerate(shots):
            page.paste(fb.Image.open(path), (640 * (n % 4), 420 * (n // 4) + 20))
            draw.text((640 * (n % 4) + 8, 420 * (n // 4) + 4), path.stem, fill="black")
        page.save(OUT / f"{MODE}-{app}.png")
        for path in shots:
            path.unlink()
    systemctl("stop", "rouge-portal-gtk-style.path", "rouge-portal-gtk-style.service")


try:
    main()
except Exception:
    traceback.print_exc()
    sys.exit(2)
print(f"WHOLE {MODE}: {starts} starts, {seen} measured", flush=True)
