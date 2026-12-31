"""The film of the way back (T107; a film branch only, never landed). The desk: our compositor at
1440 x 900 points, scale 2, the desktop's program with the menu bar and the dock, the painter, a
wallpaper, four of our apps with sample data. The movements' clock is stepped, a sixtieth of a
second a picture, so the timing in the film is the real one on any runner. Frames go to
$KIT_JOB_FILES as JPEG, with what the compositor said of each in film.json.

    python3 film/film.py [--only take1,...]     # from the root of the checkout, in the job"""
import json, os, shutil, sqlite3, subprocess, sys, tempfile, time, traceback, io

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
KIT = os.path.join(ROOT, "kit")
for folder in ("kit/tests/lib", "kit/packages/components/test", "desktop/apps/shell-launcher/test"):
    sys.path.insert(0, os.path.join(ROOT, folder))
from PIL import Image  # noqa: E402
from kitapp import CLI, NODE, Inspect, find  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

OUT = os.environ.get("KIT_JOB_FILES", os.path.join(ROOT, "build", "film-out"))
W, H, SCALE = 1440, 900, 2
DT = 16667
ESC, META, LEFT_BUTTON = 1, 125, 0x110
WORK = tempfile.mkdtemp(prefix="film-", dir="/tmp")
at = lambda *p: os.path.join(WORK, *p)
procs = []

APPS = {  # id: (name, folder, icon)
    "com.rougeos.Files": ("Files", "apps/files", "files"),
    "com.rougeos.Notes": ("Notes", "apps/notes", "notes"),
    "com.rougeos.Terminal": ("Terminal", "apps/terminal", "terminal"),
    "com.rougeos.Settings": ("Settings", "apps/settings", "settings"),
    "com.rougeos.Store": ("Software", "apps/app-store", "app-store"),
}
# Opened from the lowest up: (app, x, y, width, height).
DESK = [
    ("com.rougeos.Files", 56, 62, 780, 470),
    ("com.rougeos.Notes", 120, 300, 700, 480),
    ("com.rougeos.Settings", 640, 76, 720, 480),
    ("com.rougeos.Store", 650, 290, 740, 490),
]

PICTURE_HELPER = """#!PYTHON -I
# In the image's picture helper's place (os/docs/picture-helper.md, protocol 1).
import json, os, sys
from PIL import Image
import io
data = b""
while True:
    part = os.read(0, 1 << 20)
    if not part:
        break
    data += part
picture = Image.open(io.BytesIO(data)).convert("RGBA")
def size(flag):
    return [int(v) for v in sys.argv[sys.argv.index(flag) + 1].split("x")]
if "--fill" in sys.argv:
    w, h = size("--fill")
    by = max(w / picture.width, h / picture.height)
    picture = picture.resize((max(w, round(picture.width * by)), max(h, round(picture.height * by))), Image.LANCZOS)
    left, top = (picture.width - w) // 2, (picture.height - h) // 2
    picture = picture.crop((left, top, left + w, top + h))
    original = [w, h]
else:
    bw, bh = size("--fit")
    original = [picture.width, picture.height]
    by = min(1, bw / picture.width, bh / picture.height)
    picture = picture.resize((max(1, round(picture.width * by)), max(1, round(picture.height * by))), Image.LANCZOS)
head = {"protocol": 1, "kind": "png", "original": {"width": original[0], "height": original[1], "unit": "pixels"}, "pages": 1, "page": 1, "width": picture.width, "height": picture.height, "color": "srgb"}
sys.stdout.buffer.write(json.dumps(head, separators=(",", ":")).encode() + b"\\n" + picture.tobytes())
"""

FOLDERS = ["Desktop", "Documents/Garden", "Documents/Receipts", "Downloads", "Music", "Pictures", "Projects/Atlas", "Projects/Sketches"]
FILES = ["Book list.txt", "Garden plan.pdf", "Weekend notes.md", "Lake at dusk.jpg", "Recordings.zip",
         "Documents/Reading list.txt", "Documents/Trip itinerary.pdf", "Downloads/Coast map.pdf", "Downloads/Ferry times.pdf"]

NOTES = [
    ("book", "Reading list\nFind a guide to the night sky and a history of local trails."),
    ("kitchen", "Lemon dressing\nOne lemon, olive oil, a spoonful of mustard.\nShake in a jar and add salt to taste."),
    ("window", "Window garden\nPlant basil and chives in the blue pots.\nLeave enough room for the mint."),
    ("roll", "Film to develop\nTwo rolls from the winter walk and one from the market."),
    ("workshop", "Repair caf\u00e9\nSunday at the community hall\n\nBring the small toolbox and the blue tin of spare buttons."),
    ("train", "Saturday by the sea\nTake the early train to the coast.\n\nWalk from the station to the lighthouse before lunch. At low tide, follow the beach back to the pier.\n\nBring\n- [x] A tide chart\n- [ ] Two sandwiches\n- [ ] A sketchbook and pencil\n\nLast train home at 18:40."),
]


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def notes_library(path):
    """As apps/notes/src/library.ts prepares it, with the canvas's sample notes."""
    with sqlite3.connect(path) as db:
        db.executescript("""
          CREATE TABLE libraries (library_id INTEGER PRIMARY KEY, adapter TEXT NOT NULL) STRICT;
          INSERT INTO libraries VALUES (1, 'local');
          CREATE TABLE notes (id INTEGER PRIMARY KEY, library_id INTEGER NOT NULL REFERENCES libraries, note_id TEXT NOT NULL,
            document TEXT NOT NULL, revision INTEGER NOT NULL DEFAULT 0, UNIQUE(library_id, note_id)) STRICT;
          CREATE INDEX notes_by_library ON notes(library_id, id DESC);
          CREATE TABLE selections (library_id INTEGER PRIMARY KEY, note_id TEXT NOT NULL,
            FOREIGN KEY(library_id, note_id) REFERENCES notes(library_id, note_id)) STRICT;
          PRAGMA application_id = 0x4e4f5445; PRAGMA user_version = 3;""")
        db.executemany("INSERT INTO notes (library_id, note_id, document) VALUES (1, ?, ?)", NOTES)
        db.execute("INSERT INTO selections VALUES (1, 'train')")


class Desk:
    def __init__(self):
        home = at("home")
        user = os.path.join(home, "user")
        for folder in FOLDERS:
            os.makedirs(os.path.join(user, folder))
        for name in FILES:
            write(os.path.join(user, name), "sample\n" * (len(name) * 40))
        write(os.path.join(home, "config", "user-dirs.dirs"), 'XDG_DOWNLOAD_DIR="$HOME/user/Downloads"\n')
        os.makedirs(os.path.join(home, "config", "desktop", "wallpapers"))
        shutil.copy(os.path.join(ROOT, "apps/onboarding/wallpapers/Sunset.webp"), os.path.join(home, "config", "desktop", "wallpapers", "5eed5eed5eed5eed"))
        write(os.path.join(home, "config", "desktop", "wallpaper.json"), '{"picture":"5eed5eed5eed5eed"}')
        helper = at("picture-helper")
        write(helper, PICTURE_HELPER.replace("PYTHON", os.path.realpath(sys.executable)))
        os.chmod(helper, 0o700)

        # The apps as the image has them: entries, each with its icon. The machine's own are hidden.
        image = at("image", "share", "applications")
        os.makedirs(image)
        os.makedirs(at("data", "applications"))
        for folder in ("/usr/local/share/applications", "/usr/share/applications"):
            for name in os.listdir(folder) if os.path.isdir(folder) else []:
                if name.endswith(".desktop"):
                    write(at("data", "applications", name), "[Desktop Entry]\nHidden=true\n")
        os.makedirs(at("icons"))
        for id, (name, _, icon) in APPS.items():
            shutil.copy(os.path.join(ROOT, "film", "icons", icon + ".png"), at("icons", icon + ".png"))
            write(os.path.join(image, id + ".desktop"), f"[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\nIcon={at('icons', icon + '.png')}\n")

        # The desktop's program, its picture helper the stand-in.
        shell = os.path.join(ROOT, "desktop", "apps", "shell")
        bundle = os.path.join(shell, "dist", "app.mjs")
        text = open(bundle).read()
        assert "/usr/libexec/rouge/picture-helper" in text
        film_bundle = os.path.join(shell, "dist", "film.mjs")
        write(film_bundle, text.replace("/usr/libexec/rouge/picture-helper", helper))

        addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
        system = os.path.join(KIT, "target", "addon", "kit-system")
        assert os.access(system, os.X_OK), system
        os.mkdir(at("shell.d"), 0o700)
        written = subprocess.run([NODE, CLI, "shell-piece", "--name", "desktop", "--installed", "/usr/lib/desktop", "--order", "20", "--reserves"],
                                 cwd=shell, capture_output=True, text=True, check=True).stdout
        given = {"KIT_INSPECT": at("inspect"), "KIT_ADDON": addon, "KIT_SYSTEM_HELPER": system, "KIT_SYSTEM_IMAGE": at("image"),
                 "KIT_TEST_IMAGE_SHARE": at("image", "share"), "FLATPAK_SYSTEM_DIR": at("flatpak"), "XDG_CONFIG_HOME": os.path.join(home, "config")}
        command = " ".join(["/usr/bin/env", *(f"{k}={v}" for k, v in given.items()), os.path.realpath(NODE), CLI, "start", "--app", shell, "--bundle", film_bundle])
        piece = [l for l in written.splitlines() if l and not l.startswith("#")]
        write(at("shell.d", "desktop.shell"), "\n".join(f"command = {command}" if l.startswith("command") else l for l in piece) + "\n")

        painter = os.path.join(ROOT, "desktop", "apps", "shell-painter")
        self.base = dict(os.environ, XDG_RUNTIME_DIR=WORK, HOME=home, XDG_CONFIG_HOME=os.path.join(home, "config"),
                         XDG_DATA_DIRS="/usr/local/share:/usr/share", KIT_ADDON=addon, KIT_SYSTEM_HELPER=system, DO_NOT_TRACK="1", TZ="UTC", LANG="en_US.UTF-8")
        self.base.pop("WAYLAND_DISPLAY", None)
        self.base.pop("NOTIFY_SOCKET", None)
        env = dict(self.base, ROUGE_COMPOSITOR_TEST_INPUT="1", XDG_DATA_HOME=at("data"), FLATPAK_USER_DIR=os.path.join(home, "config", "flatpak"),
                   ROUGE_COMPOSITOR_TEST_PICTURE_HELPER=helper)
        self.log_path = os.path.join(OUT, "compositor.log")
        self.comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{W * SCALE}x{H * SCALE}", "--scale", str(SCALE), "--renderer", "gles",
                                      "--socket", "desktop", "--control", "--shell-folders", at("shell.d"),
                                      "--shell", f"{NODE} {CLI} start --app {painter} --bundle {os.path.join(painter, 'dist', 'app.mjs')}"],
                                     cwd=KIT, env=env, stdout=open(self.log_path, "w"), stderr=subprocess.STDOUT)
        procs.append(self.comp)
        self.ctl = at("desktop.control")
        self.shell = Inspect(at("inspect"))
        assert wait_for(lambda: os.path.exists(self.ctl), 30), self.text()

    def text(self):
        return open(self.log_path, errors="replace").read()[-3000:]

    def ask(self, cmd, **words):
        r = ask(self.ctl, {"cmd": cmd, **words})
        assert r.get("ok"), (cmd, words, r)
        return r

    def windows(self):
        return self.ask("windows")["windows"]

    def window(self, id):
        return next((w for w in self.windows() if w["app_id"] == id and w.get("mapped")), None)

    def open(self, id, x, y, width, height):
        name, folder, _ = APPS[id]
        folder = os.path.join(ROOT, folder)
        own = at("apps", id)
        for part in ("data", "cache"):
            os.makedirs(os.path.join(own, id, part), mode=0o700, exist_ok=True)
        if name == "Notes":
            notes_library(os.path.join(own, id, "data", "notes.sqlite"))
        self.ask("test_units", entries=at("image", "share", "applications"),
                 group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{id}@1.service")
        token = self.ask("test_token")["token"]
        env = dict(self.base, WAYLAND_DISPLAY="desktop", XDG_ACTIVATION_TOKEN=token, KIT_APP_ID=id, RUNE_CPU_FIRST="only",
                   XDG_DATA_HOME=os.path.join(own, id, "data"), XDG_CACHE_HOME=os.path.join(own, id, "cache"))
        bundle = os.path.join(folder, "dist", "film.mjs" if name == "Software" else "app.mjs")
        log = open(os.path.join(OUT, f"app-{name}.log"), "w")
        p = subprocess.Popen([NODE, CLI, "start", "--app", folder, "--bundle", bundle, "--size", f"{width}x{height}"],
                             cwd=folder, env=env, stdout=log, stderr=subprocess.STDOUT)
        procs.append(p)
        w = wait_for(lambda: self.window(id), 60)
        assert w, (name, open(log.name).read()[-3000:], self.text())
        time.sleep(3)
        self.place(id, x, y)

    def place(self, id, x, y):
        w = self.window(id)
        self.ask("test_focus", id=w["id"])
        grab = {"x": w["x"] + 120, "y": w["y"] + 14}
        self.ask("test_take_out", on=True)
        self.ask("test_button", state="press", **grab)
        self.ask("test_motion", x=x + 120, y=y + 14)
        self.ask("test_button", state="release", x=x + 120, y=y + 14)
        self.ask("test_take_out", on=False)
        time.sleep(0.5)

    def click_title(self, id):
        w = self.window(id)
        self.ask("test_focus", id=w["id"])
        self.ask("test_click", x=w["x"] + w["width"] * 0.6, y=w["y"] + 14)
        time.sleep(0.5)

    def pointer_away(self):
        self.ask("test_motion", x=W - 1, y=H - 1)

    def key(self, code, state=None):
        self.ask("test_key", code=code, **({"state": state} if state else {}))

    def way_back_key(self):
        self.key(META, "press")
        self.key(ESC)
        self.key(META, "release")

    def report(self):
        return self.ask("way_back")["way_back"]

    def settled(self, shown):
        assert wait_for(lambda: (lambda r: r["shown"] == shown and not r["sliding"])(self.report()), 20), self.report()
        time.sleep(1.5)

    def dock_place(self, id):
        node = wait_for(lambda: find(self.shell.tree(), f"dock-{id}"), 10)
        assert node, "no dock item"
        x, y, w, h = node["bounds"]
        ux, uy, uw, uh = self.ask("scale")["outputs"][0]["usable"]
        surface = H - (uy + uh) + 35
        return x + w / 2, H - surface + y + (h - 8 if h > w else h) / 2


class Take:
    """The pictures of one take, a sixtieth of a second each."""

    def __init__(self, desk, name):
        self.d, self.name, self.said, self.last = desk, name, [], None
        self.folder = os.path.join(OUT, name)
        os.makedirs(self.folder)
        self.start = time.clock_gettime_ns(time.CLOCK_MONOTONIC) // 1000
        self.n = 0

    def frame(self, event=None, after=None, what=None):
        d = self.d
        d.ask("film_clock", us=self.start + self.n * DT)
        before = d.ask("frames")["frames"]["drawn"]
        if event:
            event()
        if after:
            assert wait_for(after, 10, 0.005), (self.name, self.n, "what the event does did not come", d.report())
        d.ask("film_clock", us=self.start + self.n * DT)
        wait_for(lambda: (lambda f: f["frames"]["drawn"] > before and not f["due"])(d.ask("frames")), 0.6, 0.004)
        report = d.report()
        if report["sliding"]:
            wait_for(lambda: d.ask("frames")["frames"]["drawn"] > before + 1, 1.0, 0.004)
        png = d.ask("picture")["png"]
        path = os.path.join(self.folder, f"{self.n:04d}.jpg")
        if png == self.last:
            os.link(os.path.join(self.folder, f"{self.n - 1:04d}.jpg"), path)
        else:
            Image.open(io.BytesIO(png)).convert("RGB").save(path, quality=92, subsampling=0)
            self.last = png
        self.said.append({"frame": self.n, "at": report["at"], "shown": report["shown"], "sliding": report["sliding"], "slid": report["slid"],
                          **({"event": what} if what else {})})
        self.n += 1

    def rest(self, seconds):
        for _ in range(round(seconds * 60)):
            self.frame()

    def until_still(self, limit=3.0):
        for _ in range(round(limit * 60)):
            self.frame()
            if not self.said[-1]["sliding"]:
                return
        raise AssertionError((self.name, "it never rests", self.said[-1]))

    def press(self, what="Command-Escape"):
        self.frame(event=self.d.way_back_key, what=what)

    def done(self):
        self.d.ask("film_clock", us=0)
        with open(os.path.join(self.folder, "film.json"), "w") as f:
            json.dump(self.said, f)
        print(self.name, self.n, "frames", flush=True)


def swipe(t, millimeters, frames):
    """Three fingers up, evenly, a change a picture, then let go."""
    d = t.d
    now = lambda: t.start + t.n * DT
    t.frame(event=lambda: d.ask("test_swipe", phase="begin", fingers=3, time_us=now()), what="three fingers down")
    for i in range(frames):
        # Eased, so that the fingers slow before they lift.
        part = lambda k: (lambda u: u * u * (3 - 2 * u))(k / frames)
        dy = -millimeters * (part(i + 1) - part(i))
        t.frame(event=lambda dy=dy: d.ask("test_swipe", phase="change", dx=0.0, dy=dy, time_us=now()))
    t.frame(event=lambda: d.ask("test_swipe", phase="end", cancelled=False, time_us=now()), what=f"let go after {millimeters} mm")


def home(d):
    """Back to the desk as it was, not filmed."""
    if d.report()["shown"]:
        d.way_back_key()
    d.settled(False)


def take1(d):
    t = Take(d, "take1")
    t.rest(0.5)
    t.press()
    t.until_still()
    t.rest(1.0)
    t.press()
    t.until_still()
    t.rest(0.5)
    t.done()


def take2(d):
    # A press in its content, clear of every control: a window a press has moved is refused full screen until then.
    w = d.window("com.rougeos.Store")
    d.ask("test_click", x=w["x"] + 8, y=w["y"] + 260)
    time.sleep(1)
    d.ask("film_full", id=w["id"])
    assert wait_for(lambda: d.window("com.rougeos.Store")["width"] == W, 10), d.windows()
    d.pointer_away()
    time.sleep(3)
    t = Take(d, "take2")
    t.rest(0.5)
    t.press()
    t.until_still()
    t.rest(1.0)
    t.press()
    t.until_still()
    t.rest(0.5)
    t.done()


def take3(d):
    t = Take(d, "take3")
    t.rest(0.5)
    t.press()
    for _ in range(8):
        t.frame()
    t.press("Command-Escape, 150 ms after the first")
    t.until_still()
    t.rest(0.5)
    t.done()


def take4a(d):
    t = Take(d, "take4a")
    t.rest(0.5)
    swipe(t, 42.0, 60)
    t.until_still()
    t.rest(0.7)
    t.done()


def take4b(d):
    t = Take(d, "take4b")
    t.rest(0.5)
    swipe(t, 22.0, 45)
    t.until_still()
    t.rest(0.7)
    t.done()


def take5(d):
    d.way_back_key()
    d.settled(True)
    x, y = d.dock_place("com.rougeos.Notes")
    d.ask("test_motion", x=x, y=y)
    time.sleep(1.5)
    t = Take(d, "take5")
    t.rest(0.7)

    def press():
        for state in ("press", "release"):
            d.ask("test_button", x=x, y=y, state=state)
    t.frame(event=press, after=lambda: not d.report()["shown"], what="a press on Notes in the dock")
    t.until_still()
    t.rest(0.8)
    t.done()


def take6(d):
    d.ask("film_reduced", on=True)
    t = Take(d, "take6")
    t.rest(0.5)
    t.press()
    t.until_still()
    t.rest(1.0)
    t.press()
    t.until_still()
    t.rest(0.5)
    t.done()
    d.ask("film_reduced", on=False)


def main():
    os.makedirs(OUT, exist_ok=True)
    only = sys.argv[sys.argv.index("--only") + 1].split(",") if "--only" in sys.argv else None
    d = Desk()
    try:
        assert wait_for(lambda: "switched to set" in open(d.log_path).read(), 60), "no painter: " + d.text()
        assert wait_for(lambda: find(d.shell.tree(), "dock") is not None and d.ask("scale")["outputs"][0]["usable"][3] < H - 60, 90, 0.2), d.text()
        for window in DESK:
            d.open(*window)
            if window[0] == "com.rougeos.Settings":
                # Settings opens on Battery, which this runner cannot read: General.
                w = d.window(window[0])
                d.ask("test_click", x=w["x"] + 67, y=w["y"] + 96)
                time.sleep(1.5)
        d.pointer_away()
        time.sleep(4)
        Image.open(io.BytesIO(d.ask("picture")["png"])).convert("RGB").save(os.path.join(OUT, "desk.jpg"), quality=92)
        print("desk", json.dumps([(w["app_id"], w["x"], w["y"], w["width"], w["height"]) for w in d.windows()]), flush=True)
        for take in (take1, take2, take3, take4a, take4b, take5, take6):
            if only and take.__name__ not in only:
                continue
            try:
                d.pointer_away()
                time.sleep(1)
                take(d)
                if take is take2:
                    # A fresh desk: Software back in its window.
                    home(d)
                    d.ask("test_take_out", on=True)
                    for state in ("press", "release"):
                        d.ask("test_button", state=state, x=700, y=300)
                    d.ask("test_take_out", on=False)
                    time.sleep(1.5)
                    d.place("com.rougeos.Store", *DESK[3][1:3])
                    d.click_title("com.rougeos.Store")
                    d.pointer_away()
                    time.sleep(2)
                    Image.open(io.BytesIO(d.ask("picture")["png"])).convert("RGB").save(os.path.join(OUT, "desk-after-full.jpg"), quality=92)
                elif take.__name__ == "take5":
                    d.pointer_away()
                home(d)
                d.pointer_away()
                time.sleep(1)
            except Exception:
                traceback.print_exc()
                d.ask("film_clock", us=0)
                Image.open(io.BytesIO(d.ask("picture")["png"])).convert("RGB").save(os.path.join(OUT, f"{take.__name__}-failed.jpg"))
    finally:
        for p in reversed(procs):
            p.terminate()
        for p in procs:
            try:
                p.wait(10)
            except subprocess.TimeoutExpired:
                p.kill()


main()
