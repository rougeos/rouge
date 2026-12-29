"""T2534, a trial that never lands: a fallback kdeglobals of the image's behind the person's, so that a missing one
harms nothing. KCalc and KClock with their words' contrast measured; a Qt 5 app of KDE's and two Electron apps."""
import collections, io, json, os, shutil, signal, subprocess, sys, time, traceback
from pathlib import Path

from PIL import Image, ImageDraw

import compat
from compat import DATA, HOME, LOOK, OUT, PORTALS, STATE, UNITS, W, Compositor, until

SYSTEM = Path("/usr/share/icons/rouge-look/kdeglobals")
USER_DIR, HOST_DIR = "/run/host/user-share/icons/rouge-look", "/run/host/share/icons/rouge-look"
THEME = "--env=QT_QPA_PLATFORMTHEME=kde"
THREE = [THEME, "--env=PLASMA_INTEGRATION_USE_PORTAL=1", f"--env=XDG_CONFIG_DIRS={USER_DIR}:{HOST_DIR}:/app/etc/xdg:/etc/xdg"]
ELECTRON = ["--ozone-platform=wayland", "--disable-gpu"]
files, seen = {}, 0


def writers(scheme, **more):
    """The file our writer makes for this look, made by the writer itself in an account of its own."""
    home = W / "writer" / (scheme + "".join(more))
    shutil.rmtree(home, ignore_errors=True)
    for name in ("config/desktop", "run", "data"):
        (home / name).mkdir(parents=True)
    (home / "config/desktop/appearance.json").write_text(json.dumps({"colorScheme": scheme, **more}))
    env = {**os.environ, "HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"), "XDG_RUNTIME_DIR": str(home / "run"), "XDG_DATA_HOME": str(home / "data")}
    subprocess.run(["/src/desktop/portal/target/checked/rouge-gtk-style", "on"], env=env, check=True)
    return (home / "data/icons/rouge-look/kdeglobals").read_text()


def without_colors(text):
    kept, is_color = [], False
    for line in text.splitlines():
        is_color = line.startswith("[Colors:") if line.startswith("[") else is_color
        if not is_color and not line.startswith("ColorScheme="):
            kept.append(line)
    return "\n".join(kept) + "\n"


def lum(color):
    def part(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = color
    return 0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b)


def reads(shot, window, rect):
    """The most contrast anything in this rectangle of the window (in points) has against its ground."""
    x, y, w, h = rect
    box = tuple(int(v * 2) for v in (window["x"] + x, window["y"] + y, window["x"] + x + w, window["y"] + y + h))
    crop = shot.crop(box)
    counts = collections.Counter(crop.getdata())
    ground = lum(counts.most_common(1)[0][0])
    return round(max((max(lum(c), ground) + 0.05) / (min(lum(c), ground) + 0.05) for c, n in counts.items() if n >= 3), 1)


def picture(comp):
    return Image.open(io.BytesIO(comp.ask({"cmd": "picture"})["png"])).convert("RGB")


# Where the words are, in points from the window's corner.
WORDS = {"org.kde.kcalc": {"display": (320, 30, 312, 100), "button": (44, 288, 24, 22), "menu": (98, 3, 44, 20)},
         "org.kde.kclock": {"header": (122, 12, 40, 22), "sidebar": (26, 142, 48, 20), "city": (340, 153, 180, 20), "hour": (425, 108, 90, 34)}}


def one(app, tag, variables, person, system, scheme, more_args=()):
    """`variables`: the overrides. `person` and `system`: whether each of the two files is there."""
    global seen
    subprocess.run(["flatpak", "--user", "override", "--reset"], check=True)
    if variables:
        subprocess.run(["flatpak", "--user", "override", *variables], check=True)
    shutil.rmtree(DATA / "icons", ignore_errors=True)
    LOOK.mkdir(parents=True)
    if person:
        (LOOK / "kdeglobals").write_text(files[scheme])
    SYSTEM.unlink(missing_ok=True)
    if system:
        SYSTEM.write_text(files[system])
    shutil.rmtree(HOME / ".var/app" / app, ignore_errors=True)
    STATE.write_text(json.dumps({"colorScheme": scheme}))
    time.sleep(0.7)
    comp = Compositor(f"wl-{seen}")
    seen += 1
    log, p = W / f"{app}-{tag}-{scheme}.log", None
    try:
        with open(log, "w") as out:
            p = subprocess.Popen(["flatpak", "run", "--user", app, *more_args], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        until(lambda: comp.windows() or p.poll() is not None, 90 if app == "org.kde.krita" else 45, 0.1)
        time.sleep(25 if app == "org.kde.krita" else 8)
        windows = comp.windows()
        found = dict(app=app, tag=tag, scheme=scheme, open=bool(windows))
        if windows:
            window = max(windows, key=lambda w: w["width"] * w["height"])
            if app == "org.kde.kcalc":
                for x in (56, 160, 264):
                    comp.ask({"cmd": "test_click", "x": window["x"] + x, "y": window["y"] + 236})
                    time.sleep(0.3)
                time.sleep(1)
            shot = picture(comp)
            found["contrast"] = {name: reads(shot, window, rect) for name, rect in WORDS.get(app, {}).items()}
            found["size"] = f"{window['width']}x{window['height']}"
            shot.resize((640, 400)).save(W / f"{app}-{tag}-{scheme}.png")
        else:
            (W / f"{app}-{tag}-{scheme}.png").unlink(missing_ok=True)
            found["said"] = [line[:160] for line in log.read_text(errors="replace").splitlines() if line.strip()][-3:]
        print("START", json.dumps(found), flush=True)
    except Exception:
        print("BROKEN", app, tag, scheme, traceback.format_exc()[-600:], flush=True)
    finally:
        subprocess.run(["flatpak", "kill", app], capture_output=True)
        if p:
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        comp.stop()


def sheet(app, tags):
    compat.sheet(app, tags)


def precedence():
    """Every key of the person's file, asked inside the sandbox with a fallback that differs in all of them."""
    groups, group = [], None
    for line in files["dark"].splitlines():
        if line.startswith("["):
            group = line[1:-1]
        elif "=" in line:
            groups.append((group, line.split("=", 1)[0]))
    LOOK.mkdir(parents=True, exist_ok=True)
    (LOOK / "kdeglobals").write_text("".join(f"[{g}]\n{k}=person-{i}\n" for i, (g, k) in enumerate(groups)))
    SYSTEM.write_text("".join(f"[{g}]\n{k}=image-{i}\n" for i, (g, k) in enumerate(groups)) + "[General]\nOnlyInImage=seen\n")
    subprocess.run(["flatpak", "--user", "override", "--reset"], check=True)
    subprocess.run(["flatpak", "--user", "override", *THREE], check=True)
    script = "".join(f"kreadconfig6 --file kdeglobals --group '{g}' --key '{k}';" for g, k in groups) + "kreadconfig6 --file kdeglobals --group General --key OnlyInImage; test -r " + f"{HOST_DIR}/kdeglobals && echo SEEN"
    said = subprocess.run(["flatpak", "run", "--user", "--command=sh", "org.kde.kcalc", "-c", script], capture_output=True, text=True, timeout=120).stdout.split("\n")
    wins = sum(said[i] == f"person-{i}" for i in range(len(groups)))
    print(f"PRECEDENCE keys {len(groups)} person-wins {wins} image-only-key {said[len(groups)]!r} sandbox-reads-image-file {'SEEN' in said}", flush=True)


def main():
    for name in ("portals/rouge.portal", "rouge-portals.conf"):
        (PORTALS / name).write_text((UNITS / Path(name).name).read_text())
    (W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
    (W / "backend").chmod(0o755)
    files.update(light=writers("light"), dark=writers("dark"))
    files["a"], files["b"] = files["light"], without_colors(files["light"])
    for name in ("a", "b"):
        (OUT / f"fallback-{name}").write_text(files[name])
    apps = (W / "apps").read_text().split()
    if "org.kde.kcalc" in apps:
        precedence()
    #         tag          variables  person  system
    cases = [("without", None, False, None), ("a-missing", THREE, False, "a"), ("b-missing", THREE, False, "b"), ("theme-only", [THEME], False, None), ("a-person", THREE, True, "a"), ("without-person", None, True, None)]
    for app in apps:
        if app.startswith("org.kde.k") and app != "org.kde.krita":
            for tag, variables, person, system in cases:
                for scheme in ("light", "dark"):
                    one(app, tag, variables, person, system, scheme)
            sheet(app, [c[0] for c in cases])
        else:
            args = ELECTRON if app in ("md.obsidian.Obsidian", "im.riot.Riot") else []
            chosen = [("without", None, False, None), ("a-person", THREE, True, "a"), ("a-missing", THREE, False, "a")]
            for tag, variables, person, system in chosen:
                for scheme in ("light", "dark"):
                    one(app, tag, variables, person, system, scheme, args)
            sheet(app, [c[0] for c in chosen])
    print(f"WHOLE fallback: {seen} starts", flush=True)


if __name__ == "__main__":
    main()
