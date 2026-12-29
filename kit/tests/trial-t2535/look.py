"""T2535, a trial that never lands: real apps under our compositor. Which frame Chrome and Chromium draw with what
set from outside, and pictures of apps that draw their own frame. One JSON line a thing seen."""
import json, os, socket, subprocess, sys, time, io, traceback
from pathlib import Path
from PIL import Image

HOME, RT, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t2535")
CONFIG = Path(os.environ["XDG_CONFIG_HOME"])
PORTALS = Path("/usr/share/xdg-desktop-portal")
seen = 0


def said(word, **what):
    global seen
    seen += 1
    print(word, json.dumps(what, ensure_ascii=False), flush=True)


def until(test, seconds, pause=0.2):
    end = time.monotonic() + seconds
    while not (value := test()) and time.monotonic() < end:
        time.sleep(pause)
    return value


for name in ("portals/rouge.portal", "rouge-portals.conf"):
    (PORTALS / name).write_text((Path("/src/desktop/portal/units") / Path(name).name).read_text())
(W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
(W / "backend").chmod(0o755)


class Compositor:
    def __init__(self, name, scheme):
        state = CONFIG / "desktop/appearance.json"
        state.parent.mkdir(parents=True, exist_ok=True)
        state.write_text(json.dumps({"colorScheme": scheme}))
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY")}
        self.name, self.path = name, str(RT / f"{name}.control")
        self.process = subprocess.Popen(["/src/desktop/compositor/target/checked/rouge-compositor", "--headless", "--size", "2560x1600", "--scale", "2", "--renderer", "gles",
                                         "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "gradient"], env=dict(env, ROUGE_COMPOSITOR_TEST_INPUT="1"),
                                        stdout=open(W / f"{name}.log", "w"), stderr=subprocess.STDOUT)
        if not until(lambda: os.path.exists(self.path), 20):
            raise RuntimeError("the compositor did not start: " + (W / f"{name}.log").read_text()[-1500:])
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

    def stop(self):
        self.process.terminate()
        self.process.wait()


def look(comp, name, **more):
    windows = comp.windows()
    if not windows:
        said("LOOK", name=name, window=None, **more)
        return
    w = max(windows, key=lambda w: w["width"] * w["height"])
    shot = Image.open(io.BytesIO(comp.ask({"cmd": "picture"})["png"])).convert("RGB")
    box = (w["x"] - 40, w["y"] - 60, w["x"] + w["width"] + 40, w["y"] + w["height"] + 60)
    shot.crop(tuple(max(0, min(int(2 * v), lim)) for v, lim in zip(box, (2560, 1600, 2560, 1600)))).save(OUT / f"{name}.png")
    # The top left corner, large: a double shadow or a light line shows there.
    corner = (w["x"] - 14, w["y"] - (44 if w.get("decorated") else 14), w["x"] + 46, w["y"] + 30)
    shot.crop(tuple(max(0, int(2 * v)) for v in corner)).resize((480, int(8 * (corner[3] - corner[1]))), Image.NEAREST).save(OUT / f"{name}-corner.png")
    said("LOOK", name=name, window=[w["x"], w["y"], w["width"], w["height"]], framed_by_us=w.get("decorated"), windows=len(windows), **more)


def start(comp, app, words):
    return subprocess.Popen(["flatpak", "run", "--user", app, *words], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL,
                            stdout=open(W / f"{app}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)


def end(comp, app):
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    until(lambda: not comp.windows(), 15)


def one(scheme, app, name, words=(), wait=12, **more):
    comp = Compositor(f"wayland-{name}", scheme)
    try:
        start(comp, app, words)
        if until(comp.windows, 60):
            time.sleep(wait)
        look(comp, name, **more)
        end(comp, app)
    finally:
        comp.stop()


BROWSERS = {"com.google.Chrome": "google-chrome", "org.chromium.Chromium": "chromium"}


def profile(app):
    return HOME / ".var/app" / app / "config" / BROWSERS[app]


def pref(app):
    try:
        return json.loads((profile(app) / "Default/Preferences").read_text()).get("browser", {}).get("custom_chrome_frame", "not written")
    except OSError:
        return "no file"


def fresh(app, way):
    subprocess.run(["rm", "-rf", str(HOME / ".var/app" / app)])
    if way == "seeded":
        (profile(app) / "Default").mkdir(parents=True)
        (profile(app) / "Default/Preferences").write_text('{"browser":{"custom_chrome_frame":false}}')


def browsers():
    for app in BROWSERS:
        kind = app.rsplit(".", 1)[1].lower()
        # What the program itself names, for a switch or a policy.
        found = subprocess.run(["flatpak", "run", "--user", "--command=sh", app, "-c",
                                "for f in /app/extra/chrome /app/chromium/chrome /app/chromium/chromium; do [ -f $f ] && grep -aoE '[A-Za-z_.-]*(custom[_-]?chrome[_-]?frame|system[_-]?title[_-]?bar|SystemTitleBar)[A-Za-z_.-]*' $f | sort -u | head -20; done; ls /app/extra /app/chromium 2>/dev/null | grep -i -E 'pref|master'"],
                               capture_output=True, text=True, timeout=200)
        said("NAMES", app=app, found=found.stdout.split(), errors=found.stderr[-200:])
        for way in ("default", "seeded"):
            for scheme in ("light", "dark"):
                fresh(app, way)
                # A new profile as a person gets it: no switch but the one against the first-run questions.
                one(scheme, app, f"{kind}-{way}-{scheme}", ("--no-first-run", "https://example.invalid/"), way=way)
                said("PREF", app=app, way=way, scheme=scheme, custom_chrome_frame=pref(app))
        # The person's own start, with the first run's questions, seeded.
        fresh(app, "seeded")
        one("light", app, f"{kind}-seeded-firstrun", (), way="seeded, first run")
        said("PREF", app=app, way="first run", custom_chrome_frame=pref(app))


def others():
    for app, name in (("org.mozilla.firefox", "firefox"), ("org.gnome.Calculator", "gtk4"), ("org.gnome.gedit", "gtk3"), ("md.obsidian.Obsidian", "electron")):
        for scheme in ("light", "dark"):
            try:
                one(scheme, app, f"{name}-{scheme}")
            except Exception:
                traceback.print_exc()


def x11():
    for scheme in ("light",):
        comp = Compositor(f"wayland-x11", scheme)
        env = {**os.environ, "WAYLAND_DISPLAY": comp.name}
        bridge = subprocess.Popen([str(W / "bridge"), ":7"], env={**env, "WAYLAND_DEBUG": "1"}, stdout=open(W / "bridge.log", "w"), stderr=subprocess.STDOUT)
        bridge.debug = True
        if not until(lambda: os.path.exists("/tmp/.X11-unix/X7"), 30):
            said("X11", bridge=(W / "bridge.log").read_text()[-600:])
        time.sleep(3)
        client = subprocess.Popen([sys.executable, "/src/kit/tests/trial-t2535/x11.py"], env={**env, "DISPLAY": ":7"}, stdout=open(W / "x11.log", "w"), stderr=subprocess.STDOUT)
        until(comp.windows, 30)
        time.sleep(3)
        look(comp, "x11-no-frame", log=(W / "x11.log").read_text()[-300:])
        said("X11", said_of_decoration=[l[-120:] for l in (W / "bridge.log").read_text(errors="replace").splitlines() if "decoration" in l.lower()][:12])
        client.kill()
        bridge.kill()
        comp.stop()


def electron():
    subprocess.run(["flatpak", "override", "--user", "--env=OBSIDIAN_USE_WAYLAND=1", "--socket=wayland", "md.obsidian.Obsidian"])
    for scheme in ("light", "dark"):
        one(scheme, "md.obsidian.Obsidian", f"electron-{scheme}", ("--ozone-platform=wayland",), wait=15)
    said("ELECTRON", log=(W / "md.obsidian.Obsidian.log").read_text(errors="replace")[-700:])


for part in (electron, x11):
    try:
        part()
    except Exception:
        traceback.print_exc()
        said("BROKEN", part=part.__name__)
print(f"WHOLE: {seen}", flush=True)
