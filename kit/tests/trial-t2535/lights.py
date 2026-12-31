"""T2535, a trial that never lands: our three lights inside Firefox's, Chrome's and Chromium's own tab row."""
import io, json, os, shutil, socket, subprocess, time, traceback
from pathlib import Path
from PIL import Image, ImageChops

HOME, RT, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t2535")
CONFIG, ARCH = Path(os.environ["XDG_CONFIG_HOME"]), os.uname().machine
PORTALS = Path("/usr/share/xdg-desktop-portal")
FF, CHROME, CHROMIUM = "org.mozilla.firefox", "com.google.Chrome", "org.chromium.Chromium"
URL = "data:text/html,<title>Page</title><body style='background:%23369;color:white;font:20px sans-serif'>The page"
POPUP = "data:text/html,<title>Opener</title><body style='height:90vh' onclick=\"window.open('about:blank','p','popup,width=520,height=360')\">Press here"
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
    def __init__(self, name, scheme, lights=""):
        state = CONFIG / "desktop/appearance.json"
        state.parent.mkdir(parents=True, exist_ok=True)
        state.write_text(json.dumps({"colorScheme": scheme}))
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY")}
        self.name, self.path = name, str(RT / f"{name}.control")
        self.process = subprocess.Popen(["/src/desktop/compositor/target/checked/rouge-compositor", "--headless", "--size", "2560x1600", "--scale", "2", "--renderer", "gles",
                                         "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "gradient", "--shell", str(W / "painter")],
                                        env=dict(env, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_TRIAL_LIGHTS=lights),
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

    def windows(self, all_=False):
        return [w for w in self.ask({"cmd": "windows"})["windows"] if w["mapped"] or all_]

    def main(self):
        return max(self.windows(), key=lambda w: w["width"] * w["height"])

    def shot(self):
        return Image.open(io.BytesIO(self.ask({"cmd": "picture"})["png"])).convert("RGB")

    def move(self, x, y):
        self.ask({"cmd": "test_motion", "x": x, "y": y})

    def click(self, x, y):
        self.move(x, y)
        time.sleep(0.2)
        for state in ("press", "release"):
            said("INPUT", answer=self.ask({"cmd": "test_button", "x": x, "y": y, "state": state}).get("error", "ok"))
            time.sleep(0.15)

    def stop(self):
        self.process.terminate()
        self.process.wait()


def crop(shot, x0, y0, x1, y1):
    return shot.crop((max(0, int(2 * x0)), max(0, int(2 * y0)), min(2560, int(2 * x1)), min(1600, int(2 * y1))))


def picture(comp, name, w=None):
    """The window (scale 2) and its top left corner, four times as large."""
    w = w or comp.main()
    shot = comp.shot()
    crop(shot, w["x"] - 24, w["y"] - 44, w["x"] + w["width"] + 24, w["y"] + w["height"] + 30).save(OUT / f"{name}.png")
    c = crop(shot, w["x"] - 8, w["y"] - (40 if w.get("decorated") else 8), w["x"] + 250, w["y"] + 48)
    c.resize((c.width * 2, c.height * 2), Image.LANCZOS).save(OUT / f"{name}-corner.png")
    return shot


def tell(comp, name):
    said("WINDOWS", scene=name, windows=[{k: w.get(k) for k in ("app_id", "title", "x", "y", "width", "height", "decorated", "mode", "fullscreen", "maximized", "focused") if k in w} for w in comp.windows()])


# --- What is seeded, never in a person's profile but a new one ---

USER_CHROME = """/* Rouge: Firefox's own window buttons keep their room and are not seen; the desktop draws its own there. */
.titlebar-button { visibility: hidden !important; }
"""
EXT = HOME / f".local/share/flatpak/extension/{FF}.systemconfig/{ARCH}/stable"
FFROOT = HOME / ".var/app" / FF / ".mozilla/firefox"


def firefox_setup(hide, popups=False, server=False):
    shutil.rmtree(HOME / ".var/app" / FF, ignore_errors=True)
    shutil.rmtree(EXT, ignore_errors=True)
    (EXT / "defaults/pref").mkdir(parents=True)
    prefs = ['pref("browser.aboutwelcome.enabled", false);', 'pref("browser.startup.homepage_override.mstone", "ignore");', 'pref("datareporting.policy.dataSubmissionEnabled", false);',
             'pref("termsofuse.bypassNotification", true);', 'pref("browser.preonboarding.enabled", false);', 'pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);']
    if server:
        prefs.append('pref("browser.tabs.inTitlebar", 0);')
    (EXT / "defaults/pref/rouge.js").write_text("\n".join(prefs) + "\n")
    # A new account's profile, as the image would seed it.
    (FFROOT / "rouge.default/chrome").mkdir(parents=True)
    (FFROOT / "profiles.ini").write_text("[General]\nStartWithLastProfile=1\nVersion=2\n\n[Profile0]\nName=default\nIsRelative=1\nPath=rouge.default\nDefault=1\n\n[InstallCF146F38BCAB2D21]\nDefault=rouge.default\nLocked=1\n")
    (FFROOT / "installs.ini").write_text("[CF146F38BCAB2D21]\nDefault=rouge.default\nLocked=1\n")
    if hide:
        (FFROOT / "rouge.default/chrome/userChrome.css").write_text(USER_CHROME)


def profiles():
    found = [str(p.relative_to(HOME / ".var/app" / FF)) for p in (HOME / ".var/app" / FF).glob("**/prefs.js")]
    ini = FFROOT / "profiles.ini"
    said("PROFILES", used=found, ini=ini.read_text().split() if ini.exists() else None)


GTK_CSS = """/* Rouge trial: the browser's own window buttons keep their room and are not seen. */
windowcontrols button, windowcontrols button:hover, windowcontrols button:active, windowcontrols button:backdrop, windowcontrols button image,
button.titlebutton, button.titlebutton:hover, button.titlebutton:active, button.titlebutton:backdrop, button.titlebutton image {
  opacity: 0; color: transparent; background: none; background-color: transparent; background-image: none;
  border-color: transparent; box-shadow: none; text-shadow: none; -gtk-icon-shadow: none; outline-color: transparent;
}
"""


def chrome_dir(app):
    return HOME / ".var/app" / app / "config" / ("google-chrome" if app == CHROME else "chromium")


def chrome_setup(app, gtk, hide):
    shutil.rmtree(HOME / ".var/app" / app, ignore_errors=True)
    prefs = {"browser": {"custom_chrome_frame": True}}
    if gtk:
        prefs["extensions"] = {"theme": {"system_theme": 1}}
    (chrome_dir(app) / "Default").mkdir(parents=True)
    (chrome_dir(app) / "Default/Preferences").write_text(json.dumps(prefs))
    if hide:
        for v in ("gtk-3.0", "gtk-4.0"):
            d = HOME / ".var/app" / app / "config" / v
            d.mkdir(parents=True, exist_ok=True)
            (d / "gtk.css").write_text(GTK_CSS)


def start(comp, app, words):
    return subprocess.Popen(["flatpak", "run", "--user", app, *words], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL,
                            stdout=open(W / f"{app}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)


def end(comp, app):
    if app == FF:
        profiles()
    subprocess.run(["flatpak", "kill", app], capture_output=True)
    until(lambda: not comp.windows(), 15)
    time.sleep(1)


class Scene:
    def __init__(self, app, name, scheme="light", words=(), lights="", wait=10, url=URL):
        self.app, self.name = app, name
        self.comp = Compositor(f"wayland-{name}", scheme, lights)
        time.sleep(3)  # the painter
        base = () if app == FF else ("--no-first-run", "--no-default-browser-check", "--password-store=basic")
        start(self.comp, app, [*base, *words, *([url] if url else [])])
        if not until(self.comp.windows, 60):
            raise RuntimeError(f"{name}: no window: " + (W / f"{app}.log").read_text(errors="replace")[-900:])
        time.sleep(wait)

    def __enter__(self):
        return self.comp

    def __exit__(self, *_):
        end(self.comp, self.app)
        self.comp.stop()


def theirs(shown, hidden, w):
    """Their three buttons, from what differs between the two pictures at the top left (points)."""
    box = (w["x"], w["y"], w["x"] + 180, w["y"] + 56)
    d = ImageChops.difference(crop(shown, *box), crop(hidden, *box)).convert("L").point(lambda v: 255 if v > 12 else 0)
    cols = [x for x in range(d.width) if d.crop((x, 0, x + 1, d.height)).getbbox()]
    groups = []
    for x in cols:
        if groups and x - groups[-1][1] <= 5:
            groups[-1][1] = x
        else:
            groups.append([x, x])
    found = []
    for a, b in groups:
        bb = d.crop((a, 0, b + 1, d.height)).getbbox()
        found.append([a / 2, bb[1] / 2, (b + 1) / 2, bb[3] / 2])
    return found


def lights_for(app_id, found, patch_from=None, w=None):
    """Our three at our own step, the first as far from the start as from the top, on their row's middle."""
    cy = round((found[0][1] + found[0][3]) / 2) if found else 20
    at = max(cy - 6, 8)
    entry = f"{app_id}:{at},{at},20"
    if patch_from is not None:
        x0, y0 = int(min(f[0] for f in found)) - 3, int(min(f[1] for f in found)) - 3
        x1, y1 = int(max(f[2] for f in found)) + 4, int(max(f[3] for f in found)) + 4
        rgb = patch_from.getpixel((int(2 * (w["x"] + x1 + 1)), int(2 * (w["y"] + (y0 + y1) / 2))))
        entry += f",{x0},{y0},{x1 - x0},{y1 - y0},%02x%02x%02x" % rgb
    return entry


def presses(app, key, words, lights, at):
    """Hover, maximize, restore, minimize, close: each by a press on our light."""
    with Scene(app, f"{key}-press", words=words, lights=lights) as c:
        w = c.main()
        point = lambda w, i: (w["x"] + at + 6 + 20 * i, w["y"] + at + 6)
        c.move(*point(w, 0))
        time.sleep(1)
        picture(c, f"{key}-ours-hover")
        c.click(*point(w, 2))
        time.sleep(3)
        tell(c, f"{key} after maximize")
        picture(c, f"{key}-ours-maximized")
        m = c.main()
        c.click(*point(m, 2))
        time.sleep(3)
        said("PRESS", key=key, maximize=[m["width"], m["height"]], restored=[c.main()["width"], c.main()["height"]], before=[w["width"], w["height"]])
        c.click(*point(c.main(), 1))
        time.sleep(3)
        said("PRESS", key=key, after_minimize=len(c.windows()), all=len(c.windows(True)))
    with Scene(app, f"{key}-close", words=words, lights=lights) as c:
        c.click(*point_of(c.main(), at, 0))
        said("PRESS", key=key, closed=bool(until(lambda: not c.windows(), 8)))


def point_of(w, at, i):
    return w["x"] + at + 6 + 20 * i, w["y"] + at + 6


def one_browser(app, key, app_id):
    ff = app == FF
    setup = (lambda hide, **k: firefox_setup(hide, **k)) if ff else (lambda hide, **k: chrome_setup(app, True, hide))
    if not ff:  # As it starts out: which theme, which buttons.
        chrome_setup(app, False, True)
        with Scene(app, f"{key}-defaulttheme-css") as c:
            tell(c, f"{key} default theme")
            picture(c, f"{key}-defaulttheme-css")
    found = None
    for scheme in ("light", "dark"):
        shots = {}
        for hide in (False, True):
            setup(hide)
            with Scene(app, f"{key}-{'hidden' if hide else 'theirs'}-{scheme}", scheme) as c:
                tell(c, f"{key} {scheme} hide={hide}")
                w = c.main()
                shots[hide] = picture(c, f"{key}-{'hidden' if hide else 'theirs'}-{scheme}")
        seenb = theirs(shots[False], shots[True], w)
        said("THEIRS", key=key, scheme=scheme, buttons=seenb)
        if len(seenb) == 3:
            found = seenb
        app_id = w.get("app_id") or app_id
        lights = lights_for(app_id, seenb)
        at = int(lights.split(":")[1].split(",")[0])
        setup(True)
        with Scene(app, f"{key}-ours-{scheme}", scheme, lights=lights) as c:
            picture(c, f"{key}-ours-{scheme}")
            start(c, app, ["--new-window", URL])  # the first goes inactive
            time.sleep(6)
            behind = max(c.windows(), key=lambda w: w["width"] * w["height"] if not w.get("focused") else 0)
            tell(c, f"{key} two windows {scheme}")
            picture(c, f"{key}-ours-two-{scheme}", behind)
        # Way 2: their buttons left as they are, a patch in the color beside them, ours on it.
        if len(seenb) == 3:
            setup(False)
            patched = lights_for(app_id, seenb, shots[True], w)
            said("PATCH", key=key, scheme=scheme, entry=patched)
            with Scene(app, f"{key}-patch-{scheme}", scheme, lights=patched) as c:
                picture(c, f"{key}-patch-{scheme}")
    said("LIGHTS", key=key, entry=lights, app_id=app_id)
    setup(True)
    presses(app, key, (), lights, at)
    private = ("-private-window",) if ff else ("--incognito",)
    others = [("private", private, URL), ("kiosk", ("-kiosk",) if ff else ("--kiosk",), URL), ("fullscreen", () if ff else ("--start-fullscreen",), URL),
              ("popup", (), POPUP)]
    for name, words, url in others:
        try:
            setup(True)
            with Scene(app, f"{key}-{name}", words=words, lights=lights, url=url) as c:
                if ff and name == "fullscreen":
                    for state in ("press", "release"):
                        said("KEY", answer=c.ask({"cmd": "test_key", "code": 87, "state": state}).get("error", "ok"))
                    time.sleep(3)
                if name == "popup":
                    m = c.main()
                    c.click(m["x"] + m["width"] / 2, m["y"] + m["height"] / 2)
                    time.sleep(6)
                tell(c, f"{key} {name}")
                w = min(c.windows(), key=lambda w: w["width"] * w["height"])
                picture(c, f"{key}-{name}", w)
                shot = c.shot()
                shot.save(OUT / f"{key}-{name}-screen.png")
        except Exception:
            traceback.print_exc()
    return found


def own_frame():
    """A window of our own, for comparison: Firefox asked to take our title bar."""
    for scheme in ("light", "dark"):
        firefox_setup(False, server=True)
        with Scene(FF, f"our-frame-{scheme}", scheme) as c:
            tell(c, "our frame")
            picture(c, f"our-frame-{scheme}")


def strings_of():
    r = subprocess.run(["flatpak", "run", "--user", "--command=sh", FF, "-c",
                        "strings /app/lib/firefox/libxul.so | grep -E '/app/etc|etc/firefox|general\\.config\\.|^autoconfig' | sort -u | head -30; ls -laR /app/etc/firefox"],
                       capture_output=True, text=True, timeout=200)
    said("XUL", found=r.stdout.split("\n"), errors=r.stderr[-300:])


def theme():
    """A theme with a picture, where the patch has to fail to show (Chromium takes one from a folder)."""
    d = HOME / ".var/app" / CHROMIUM / "data/stripes"
    chrome_setup(CHROMIUM, False, False)
    d.mkdir(parents=True)
    img = Image.new("RGB", (400, 120))
    img.putdata([(200, 80, 60) if ((x + y) // 14) % 2 else (240, 180, 60) for y in range(120) for x in range(400)])
    img.save(d / "frame.png")
    (d / "manifest.json").write_text(json.dumps({"manifest_version": 3, "name": "Stripes", "version": "1", "theme": {"images": {"theme_frame": "frame.png"}}}))
    with Scene(CHROMIUM, "chromium-theme", words=(f"--load-extension={d}",)) as c:
        picture(c, "chromium-theme-theirs")
        w = c.main()
        shot = c.shot()
    patch = lights_for(w.get("app_id"), [[9, 9, 33, 33], [44, 9, 68, 33], [79, 9, 103, 33]], shot, w)
    with Scene(CHROMIUM, "chromium-theme-patch", words=(f"--load-extension={d}",), lights=patch) as c:
        picture(c, "chromium-theme-patch")


def chrome_more():
    """Chrome's popup, and which of the two style sheets does it."""
    app, lights = CHROME, "google-chrome:14,14,20"
    for scheme in ("light", "dark"):
        chrome_setup(app, True, True)
        with Scene(app, f"chrome-ours-{scheme}", scheme, lights=lights) as c:
            picture(c, f"chrome-ours-{scheme}")
            start(c, app, ["--new-window", URL])
            time.sleep(6)
            tell(c, "chrome two")
            picture(c, f"chrome-ours-two-{scheme}", max(c.windows(), key=lambda w: not w.get("focused")))
            c.shot().save(OUT / f"chrome-ours-two-{scheme}-screen.png")
    for keep in ("gtk-3.0", "gtk-4.0"):
        chrome_setup(app, True, True)
        shutil.rmtree(HOME / ".var/app" / app / "config" / ("gtk-4.0" if keep == "gtk-3.0" else "gtk-3.0"))
        with Scene(app, f"chrome-only-{keep}") as c:
            picture(c, f"chrome-only-{keep}")
    chrome_setup(app, True, True)
    with Scene(app, "chrome-popup", lights=lights, url=POPUP) as c:
        m = c.main()
        c.click(m["x"] + m["width"] / 2, m["y"] + m["height"] / 2)
        time.sleep(6)
        tell(c, "chrome popup")
        c.shot().save(OUT / "chrome-popup-screen.png")


parts = [lambda: one_browser(FF, "firefox", FF), own_frame]
for part in parts:
    try:
        part()
    except Exception:
        traceback.print_exc()
        said("BROKEN", part=seen)
    for log in W.glob("wayland-*.log"):
        log.unlink()
print(f"WHOLE: {seen}", flush=True)
