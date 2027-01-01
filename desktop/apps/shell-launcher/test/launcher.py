#!/usr/bin/env python3
"""The launcher (T972; docs/proposals/launcher.md) in the desktop's one program, started by our
compositor from a piece file as `kit-react shell-piece` writes it. What the compositor does by itself
is its own check's (desktop/compositor/test/headless-check.py, `launcher`); here is the panel:

- it is ready with nobody asking, and off the screen, and made only once the compositor has the
  bar's first picture, as one thread draws both; at the key it is in the middle, whole in its
  first picture and with the material as it stays, and the letters typed right after are in its field;
- Escape takes the text, then the panel, and the window that had the keyboard has it again; the next
  opening starts afresh; nothing is drawn while it is away and nothing changes;
- a press with the pointer starts that app, of the results and of a second page, and the field keeps
  the letters typed after it; letters typed as the panel closes are gone at the next opening, and those
  typed right after an opening are all there;
- the arrows and Return start the app that was selected, also when one that was installed meanwhile
  comes before it, and the app gets a token that brings its window in front; an app installed or
  removed while the panel is away is right at the next opening;
- an app that is in the person's Flatpak folder alone, or in the system's, is listed and Return runs it;
- a name that does not fit one line has two, so that apps whose names begin alike are told apart (T2475);
- a sum typed shows its answer as it is typed; Return copies it, and the panel stays and says so for a
  moment; another app pastes it, and what an app's window copies with `native.copy` a third one pastes;
  an app that the text also finds stays first and selected (T143);
- an app that cannot start: the panel comes back to say so, once; if something was typed meanwhile it
  stays away, and says so at the next opening;
- at another scale, where the screen is lower than it, the panel is right in its first picture;
- with 60 apps, their icons are read before anyone looks: once each, the shown page's first, the others
  only while the panel is away; then nothing more runs. So the first picture of a letter's results has
  every icon, also of apps that no page has shown. A first letter and a Backspace then cost two frames on
  the screen: the field's and the list's (T1506). The base's picture helper cannot run in a container,
  so a program that takes 100 ms for a picture is in its place in the bundle (tests/bench/launcher_lab.py measures with the real one);
- a screen reader is told of the field as the panel opens, of each result that is selected, and of
  nothing in it once it is away (T2430); what is in the panel is showing while it is open alone, and it is
  told so once each time (T2524);
- a paste puts into the panel's field what an app copied, and what was copied in the field (T2429);
- with a launcher that throws each time (test/app/faults.tsx of ../desktop/apps/shell), the key has it tried
  again; the program is ended once for it, not again, and the menu bar stays.

The apps are desktop entries in a folder made for the run, read by the system helper (desktop/system), as
for the menu bar's check. The compositor's binary as for the painter's (painter.py); without one all of
it is UNJUDGED, except on arm64 in the workflow, where a missing one is a FAIL. The native module is one
built with the feature test-hooks, as the suite's is: another takes the machine's own apps for the
image's. Linux:

    python3 ../desktop/apps/shell-launcher/test/launcher.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import glob, json, os, re, shutil, signal, statistics, subprocess, sys, tempfile, time

# In the picture helper's place (os/docs/picture-helper.md, protocol 1): the file says of which color its
# picture is. Its first pixel is clear, so that it is not taken for a full square: it is cut to our tile. Each reading is noted: the file's name, the side, when it began and when it ended.
STAND_IN = """#!{python}
import json, os, sys, time
began = time.time()
icon = json.loads(os.pread(0, 4096, 0))
side = int(sys.argv[sys.argv.index("--fit") + 1].split("x")[0])
time.sleep(0.1)
head = {{"protocol": 1, "kind": "png", "original": {{"width": 128, "height": 128, "unit": "pixels"}}, "pages": 1, "page": 1, "width": side, "height": side, "color": "srgb"}}
sys.stdout.buffer.write(json.dumps(head, separators=(",", ":")).encode() + b"\\n" + bytes(4) + bytes([*icon["color"], 255]) * (side * side - 1))
sys.stdout.buffer.flush()
os.write(os.open({noted!r}, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600), (json.dumps([icon["name"], side, began, time.time()]) + "\\n").encode())
"""

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
SHELL = os.path.join(KIT, "..", "desktop", "apps", "shell")
for folder in (os.path.join(KIT, "tests", "lib"), os.path.join(KIT, "packages", "components", "test")):
    sys.path.insert(0, folder)
from atspi import Client  # noqa: E402
from kitapp import CLI, NODE, Inspect, InspectError, find  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from shell import window  # noqa: E402

BUNDLE = os.path.join(SHELL, "dist", "app.mjs")
FAULTS = os.path.join(SHELL, "test", "app", "dist", "faults.mjs")
HELPERS = [h for h in (os.environ.get("KIT_SYSTEM_HELPER"), os.path.join(KIT, "target", "addon", "kit-system"),
                       os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system")) if h]
HELPER = next((h for h in HELPERS if os.access(h, os.X_OK)), None)
SCREEN, PLATE = (1200, 800), (560, 488)
# The material's opaque form, in light.
OPAQUE = (0xE5, 0xE5, 0xE5)
# The side, in pixels, that the row of apps has its icons read ahead at (shell-switcher's useIconsAhead.ts).
ROW_SIDE = 96
LOGO, SPACE, ESC, ENTER, DOWN, BACKSPACE, PAGE_DOWN = 125, 57, 1, 28, 108, 14, 109
SHIFT, CTRL, TAB, RIGHT, A, C, V = 42, 29, 15, 106, 30, 46, 47
CODES = dict(zip("qwertyuiop", range(16, 26))) | dict(zip("asdfghjkl", range(30, 39))) | dict(zip("zxcvbnm", range(44, 51)))
# AT-SPI's state, by number.
SHOWING = 25
# The menu bar's black, between its mark and its middle.
BAR = (200, 14)


class Desktop:
    """Our compositor with the desktop's program as its one piece, and a folder of apps. `through`: a
    command that starts the program, given its words. `without`: keys of the piece's file to leave out.
    `made_in` is where its folder is made."""

    made_in = "/tmp"

    def __init__(self, bundle, env=None, renderer="pixman", prepare=lambda desktop: None, compositor_env=None, through=(), without=()):
        self.work = tempfile.mkdtemp(prefix="kit-launcher-", dir=self.made_in)
        self.at = lambda *p: os.path.join(self.work, *p)
        self.apps = self.at("data", "applications")
        os.makedirs(self.apps)
        # The person's installation where our sessions have it, and the one that stands for the system's.
        self.flatpaks = {"persons": self.at("home", "config", "flatpak"), "systems": self.at("flatpak")}
        for flatpak in self.flatpaks.values():
            os.makedirs(os.path.join(flatpak, "exports", "share", "applications"))
        # With no list of folders said, the machine's own apps are found too: removed here, by the person's folder.
        for folder in ("/usr/local/share/applications", "/usr/share/applications"):
            for file in glob.glob("**/*.desktop", root_dir=folder, recursive=True):
                with open(os.path.join(self.apps, file.replace("/", "-")), "w") as f:
                    f.write("[Desktop Entry]\nHidden=true\n")
        for id, name in (("org.example.Files", "Files"), ("org.example.Settings", "Settings"), ("org.example.TaskManager", "Task Manager")):
            self.install(id, name, image=True)
        prepare(self)
        os.mkdir(self.at("shell.d"), 0o700)
        written = subprocess.run([NODE, CLI, "shell-piece", "--name", "desktop", "--installed", "/usr/lib/desktop", "--order", "20", "--reserves"],
                                 cwd=SHELL, capture_output=True, text=True, check=True).stdout
        # The command is the checkout's, with what stands for the system's own places. What the session says is
        # said to the compositor, below, which hands on what it hands to every piece.
        given = {"KIT_INSPECT": self.at("inspect"), "KIT_ADDON": os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node"),
                 "KIT_SYSTEM_HELPER": HELPER or HELPERS[-1], "KIT_SYSTEM_IMAGE": self.at("image"),
                 "KIT_TEST_IMAGE_SHARE": self.at("image", "share"), "FLATPAK_SYSTEM_DIR": self.flatpaks["systems"], **(env or {})}
        command = " ".join(["/usr/bin/env", *(f"{k}={v}" for k, v in given.items()), *through, os.path.realpath(NODE), CLI, "start", "--app", SHELL, "--bundle", bundle])
        self.piece = [l for l in written.splitlines() if l and not l.startswith("#") and l.split(" = ")[0] not in without]
        with open(self.at("shell.d", "desktop.shell"), "w") as f:
            f.write("\n".join(f"command = {command}" if l.startswith("command") else l for l in self.piece) + "\n")
        self.log_path = self.at("compositor.log")
        self.log = open(self.log_path, "w")
        exports = [os.path.join(flatpak, "exports", "share") for flatpak in self.flatpaks.values()]
        env = dict(os.environ, XDG_RUNTIME_DIR=self.work, ROUGE_COMPOSITOR_TEST_INPUT="1", HOME=self.at("home"), XDG_DATA_HOME=self.at("data"),
                   FLATPAK_USER_DIR=self.flatpaks["persons"], XDG_DATA_DIRS=":".join([*exports, "/usr/local/share", "/usr/share"]))
        for name in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
            env.pop(name, None)
        env.update(compositor_env or {})
        self.p = subprocess.Popen([COMPOSITOR, "--headless", "--size", "%dx%d" % SCREEN, "--scale", "1", "--renderer", renderer, "--socket", "desktop",
                                   "--control", "--shell-folders", self.at("shell.d"), "--wallpaper", "none"], cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = self.at("desktop.control")
        self.app = Inspect(self.at("inspect"))
        self.ours = {"XDG_RUNTIME_DIR": self.work, "WAYLAND_DISPLAY": "desktop"}
        self.started = time.monotonic()
        if not wait_for(lambda: os.path.exists(self.ctl), 15):
            raise RuntimeError(f"no compositor: {self.text()[-1500:]}")

    def install(self, id, name, command="/bin/true", image=False, icon=None):
        """A desktop entry, put in place whole, as an installer does."""
        self.write(self.at("image", "share", "applications") if image else self.apps, id, name, command, icon)

    def write(self, folder, id, name, command, icon=None):
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, ".new"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName={name}\nExec={command}\n" + (f"Icon={icon}\n" if icon else ""))
        os.rename(os.path.join(folder, ".new"), os.path.join(folder, id + ".desktop"))

    def install_flatpak(self, whose, id, name, command):
        """An app in one Flatpak installation alone, as Flatpak puts it there: the entry is the app's, and
        the folder of exports has a link to it. Returns that link."""
        inside = os.path.join("app", id, "current", "active", "export", "share", "applications")
        self.write(os.path.join(self.flatpaks[whose], inside), id, name, command)
        link = os.path.join(self.flatpaks[whose], "exports", "share", "applications", f"{id}.desktop")
        os.symlink(os.path.join("..", "..", "..", inside, f"{id}.desktop"), link)
        return link

    def marks(self, id):
        """A command that writes the token it was given into a file, and that file."""
        script, told = self.at(f"{id}.sh"), self.at(f"{id}.told")
        with open(script, "w") as f:
            f.write(f'printf "token=%s\\n" "$XDG_ACTIVATION_TOKEN" >{told}.new; mv {told}.new {told}\n')
        return f"/bin/sh {script}", told

    def text(self):
        return open(self.log_path, errors="replace").read()

    def key(self, code, state=None):
        ask(self.ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

    def hold(self, held, code):
        self.key(held, "press")
        self.key(code)
        self.key(held, "release")

    def chord(self):
        self.key(LOGO, "press")
        self.key(SPACE)
        self.key(LOGO, "release")

    def to_what_waits(self):
        """Control-Command-N, the key that goes to a question or a notification that waits."""
        for code, state in ((29, "press"), (LOGO, "press"), (49, None), (LOGO, "release"), (29, "release")):
            self.key(code, state)

    def type(self, text):
        for letter in text:
            self.key(CODES[letter])

    def now(self):
        return ask(self.ctl, {"cmd": "launcher"})["launcher"]

    def is_ready(self):
        return wait_for(lambda: (lambda n: n["ready"] and not n["open"])(self.now()), 10, 0.02)

    def is_closed(self):
        return bool(wait_for(lambda: not self.now()["open"], 5, 0.02))

    def picture(self):
        return png_rows(ask(self.ctl, {"cmd": "picture"})["png"])

    def first_picture(self):
        """The key, and the first frame with the panel in it: its picture, and which of the panel's frames
        it is (1, unless this script was held up). A picture right after the key may be the frame before
        the panel, where one was under way as the key came (T2396)."""
        self.chord()
        answer = {}
        wait_for(lambda: answer.update(ask(self.ctl, {"cmd": "picture"})) or answer["launcher_frames"], 5, 0)
        return png_rows(answer["png"]), answer["launcher_frames"]

    def tree(self):
        try:
            return self.app.tree()
        except (InspectError, OSError, ValueError):
            return {}

    def node(self, id):
        return find(self.tree(), id)

    def field(self):
        node = self.node("launcher-field")
        return None if node is None else node.get("value", "")

    def listed(self):
        """The ids of the apps shown, in the grid or the list, and those that are selected."""
        out = []

        def walk(node):
            id = node.get("id") or ""
            if id.startswith("launcher-org."):
                out.append((id[len("launcher-"):], "selected" in (node.get("states") or [])))
            for child in node.get("children") or []:
                walk(child)
        walk(self.tree())
        return [id for id, _ in out], [id for id, is_selected in out if is_selected]

    def shows(self, ids, timeout=8):
        """Whether exactly these come to be shown."""
        return bool(wait_for(lambda: self.listed()[0] == ids, timeout, 0.05))

    def focused(self):
        return [w["id"] for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["focused"]]

    def pid(self):
        return next((int(l.split("(pid ")[1].split(")")[0]) for l in reversed(self.text().splitlines()) if "started (pid " in l), None)

    def stop(self, name):
        self.p.send_signal(signal.SIGTERM)
        try:
            self.p.wait(10)
        except subprocess.TimeoutExpired:
            self.p.kill()
        self.log.close()
        saved = os.path.join(KIT, "tests", "results", "launcher")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(self.log_path, os.path.join(saved, f"compositor-{name}.log"))
        shutil.rmtree(self.work, ignore_errors=True)


def ask_ok(ctl, request):
    answer = ask(ctl, request)
    assert answer["ok"], (request, answer)


def plate_edges(rows, scale=1.0):
    """The plate's middle color, and whether it reaches the plate's edges and no further (its corners
    and its hairline aside), in the middle of the screen at `scale`."""
    cx, cy = SCREEN[0] // 2, SCREEN[1] // 2
    w, h = PLATE[0] * scale / 2, PLATE[1] * scale / 2
    x, y = round(cx - w), round(cy + h) - round(20 * scale)
    color = pixel(rows, x + round(6 * scale), y)
    inside = near(color, pixel(rows, round(cx + w) - round(6 * scale), y))
    beyond = [near(color, pixel(rows, at, y)) for at in (x - round(4 * scale), round(cx + w) + round(4 * scale))]
    return color, inside and not any(beyond)


def blurred(d, on):
    """The compositor's blur on or off, once the panel is drawn for it. Whether it came to be, with the
    panel not opened for it."""
    ask(d.ctl, {"cmd": "set_material", "on": on})
    told = lambda: ((d.app.call("window").get("material") or {}).get("launcher") or {}).get("drawn")
    heard = bool(wait_for(lambda: told() is on, 10, 0.02))
    if not heard:
        print(f"MEASURE launcher: the panel was never told that the blur is {'on' if on else 'off'}", flush=True)
    d.is_ready()
    time.sleep(0.5)
    return heard


def blur_behind(d, surface, place, corner, y):
    """Whether what is behind the plate of the program's `surface` is blurred, with the test client's blocks
    of color (`02000000`) behind it. `place`: the plate in that surface, with its corners' radius; `corner`:
    where it begins on the screen; `y`: a row of it with nothing of its own in it, from its top. With the blur
    on, the compositor is told that place, paints the plate's background, and no step from block to block is
    seen along the row; with it off, all of the row is the opaque color; on again, as before."""
    told, seen = lambda: (d.app.call("window").get("material") or {}).get(surface) or {}, []
    for on in (True, False, True):
        ask(d.ctl, {"cmd": "set_material", "on": on})
        heard = bool(wait_for(lambda: told().get("drawn") is on, 5, 0.02))
        time.sleep(0.4)
        rows, now = d.picture(), told()
        row = [pixel(rows, round(corner[0]) + x, round(corner[1]) + y) for x in range(place[4], int(place[2]) - place[4])]
        step = max(abs(p - q) for a, b in zip(row, row[1:]) for p, q in zip(a, b))
        seen.append({"heard": heard, "rects": now.get("rects"), "fill": now.get("fill"), "step": step, "colors": sorted(set(row))[::max(1, len(set(row)) // 4)]})
    on, off, again = seen
    is_blurred = [s["heard"] and s["rects"] == [place] and bool(s["fill"]) and s["step"] <= 4 and OPAQUE not in s["colors"] for s in (on, again)]
    return all(is_blurred) and off["heard"] and off["colors"] == [OPAQUE], {"place": place, "corner": corner, "on": on, "off": off, "on again": again}


def first_pictures(d, scale=1.0):
    """The first picture after the key. With the blur off: whether the plate is whole, and its color. With
    it on: whether the plate has the material, so neither that color nor the desktop's, and how far that
    picture is, at the most, from the one a moment later, under the field, whose caret blinks."""
    blurred(d, False)
    picture, opaque_frame = d.first_picture()
    opaque, whole = plate_edges(picture, scale)
    d.chord()
    blurred(d, True)
    bare = plate_edges(d.picture(), scale)[0]
    first, frame = d.first_picture()
    time.sleep(0.4)
    later = d.picture()
    d.chord()
    d.is_ready()
    color = plate_edges(first, scale)[0]
    left, top = SCREEN[0] / 2 - PLATE[0] * scale / 2, SCREEN[1] / 2 - PLATE[1] * scale / 2
    points = [(round(left + x * scale), round(top + y * scale)) for x in range(8, PLATE[0] - 4, 16) for y in range(70, PLATE[1] - 4, 16)]
    off = max(abs(a - b) for p in points for a, b in zip(pixel(first, *p), pixel(later, *p)))
    return whole, not near(color, opaque) and not near(color, bare), {"opaque": opaque, "color": color, "desktop": bare, "from_the_later_one": off, "frames": [opaque_frame, frame]}


def as_it_ships():
    d = Desktop(BUNDLE, {"KIT_SHELL_TRACE": "1"})
    opened = []
    try:
        check("launcher.piece-file", "launcher = com.rougeos.Shell.launcher" in d.piece, {"piece": d.piece[1:]})
        # When the bar is on the screen, and when the panel could be shown: they share a thread that draws.
        since, end = {}, time.monotonic() + 40
        while len(since) < 2 and time.monotonic() < end:
            is_there = {"bar": any(s.get("label") == "menu-bar" and "shown" in (s.get("states") or []) for s in d.tree().get("children") or []), "panel": d.now()["ready"]}
            for what in is_there:
                if is_there[what]:
                    since.setdefault(what, round((time.monotonic() - d.started) * 1000))
            time.sleep(0.005)
        ready, ready_ms = "panel" in since, since.get("panel")
        image = ["org.example.Files", "org.example.Settings", "org.example.TaskManager"]
        listed = d.shows(image)
        opened.append(window(d.ours))
        mine = wait_for(d.focused, 10)
        blurred(d, False)
        rows = d.picture()
        blurred(d, True)
        check("launcher.ready-and-off-the-screen", ready and listed and not d.now()["open"] and not plate_edges(rows)[1],
              {"ms_after_the_compositor": since, "listed": d.listed()[0], "now": d.now()})
        # One thread draws both. (The program's own times, of its first lines on each.)
        at = {}
        for l in d.text().splitlines():
            if "kit: shell trace " in l:
                ms, what = l.split("kit: shell trace ", 1)[1].split(" ", 1)
                at.setdefault(what.split(": Presented")[0].strip(), int(ms))
        bar, panel = (next((at[w] for w in at if w.startswith(start)), None) for start in ("every surface has given its picture", "launcher: show requested"))
        check("launcher.made-after-the-bars-first-picture", bar is not None and panel is not None and bar <= panel, {"bar_ms": bar, "panel_ms": panel, "lines": sorted(at.items(), key=lambda i: i[1])[:12]})
        if not ready:
            print(d.text()[-3000:], flush=True)
            return

        # The key: the picture of the first frame, then letters at once.
        whole, has_material, seen = first_pictures(d)
        opaque = seen["opaque"]
        check("launcher.whole-in-its-first-picture", whole, seen)
        check("launcher.its-material-in-its-first-picture", has_material and seen["from_the_later_one"] <= 12, seen)
        d.chord()
        d.type("set")
        found = d.shows(["org.example.Settings"])
        check("launcher.letters-typed-at-once", found and d.field() == "set" and d.listed()[1] == ["org.example.Settings"],
              {"field": d.field(), "listed": d.listed()})
        d.key(ESC)
        cleared = wait_for(lambda: d.field() == "", 3, 0.02) and d.now()["open"]
        check("launcher.escape-takes-the-text-first", bool(cleared) and d.shows(image) and d.listed()[1] == [], {"field": d.field(), "listed": d.listed()})
        d.key(ESC)
        check("launcher.escape-then-closes", d.is_closed() and d.focused() == mine, {"now": d.now(), "focused": d.focused(), "was": mine})
        d.is_ready()
        d.chord()
        d.type("zz")
        nothing = wait_for(lambda: d.node("launcher-none"), 3, 0.02)
        d.chord()
        listed_afresh = d.is_closed() and d.is_ready() and d.shows(image)
        # The field may be a moment behind the list, which is fine; text that stays is not.
        first = d.field()
        emptied = wait_for(lambda: d.field() == "", 3, 0.02)
        check("launcher.starts-afresh", bool(nothing and listed_afresh and emptied),
              {"no_results": bool(nothing), "field_with_the_list": first, "field_stays": None if emptied else d.field(), "listed": d.listed()})

        # Away and at rest. The bar draws once as each minute begins, for its clock (minute.ts): then, and
        # only then, one frame of the program's and the screen's frame that shows it are allowed.
        time.sleep(1.5)
        frames = lambda: [ask(d.ctl, {"cmd": "frames"})["frames"]["drawn"], d.app.frames()]
        from_, before = time.time(), frames()
        time.sleep(2)
        after, until = frames(), time.time()
        # (A second either side: the tick comes a little after the minute, later on a busy machine.)
        ticks = int(until // 60) - int((from_ - 1) // 60)
        check("launcher.draws-nothing-at-rest", all(0 <= a - b <= ticks for a, b in zip(after, before)),
              {"screen_and_app_frames": [before, after], "minutes_begun": ticks})

        # An app installed while it is away, started with the arrows; another is installed meanwhile.
        command, told = d.marks("notes")
        d.install("org.example.Notes", "Notes", command)
        d.shows([*image, "org.example.Notes"])
        d.chord()
        for _ in range(4):
            d.key(106 if d.listed()[1] else DOWN)
            time.sleep(0.1)
        picked = d.listed()[1]
        d.install("org.example.Aaa", "Aaa")
        time.sleep(1.5)
        held = d.listed()
        d.key(ENTER)
        closed = d.is_closed()
        token = (wait_for(lambda: os.path.exists(told) and open(told).read(), 10) or "").strip()
        check("launcher.starts-what-is-selected", picked == ["org.example.Notes"] and held == ([*image, "org.example.Notes"], picked) and closed and len(token) > len("token="),
              {"picked": picked, "held": held, "closed": closed, "token_given": len(token) > len("token=")})
        opened.append(window({**d.ours, "XDG_ACTIVATION_TOKEN": token[len("token="):]}))
        front = wait_for(lambda: d.focused() and d.focused() != mine, 5)
        check("launcher.its-window-comes-in-front", bool(front), {"focused": d.focused(), "before": mine})
        check("launcher.a-later-app-is-listed", d.shows([*image, "org.example.Aaa", "org.example.Notes"]), {"listed": d.listed()[0]})
        os.remove(os.path.join(d.apps, "org.example.Aaa.desktop"))
        check("launcher.a-removed-app-goes", d.shows([*image, "org.example.Notes"]), {"listed": d.listed()[0]})

        # In one Flatpak folder alone, which the compositor names to no piece.
        for whose in d.flatpaks:
            id = f"org.example.{whose.title()}"
            command, told = d.marks(id)
            link = d.install_flatpak(whose, id, whose.title(), command)
            d.shows([*image, "org.example.Notes", id])
            d.is_ready()
            d.chord()
            d.type(whose)
            listed = d.shows([id])
            d.key(ENTER)
            ran = bool(wait_for(lambda: os.path.exists(told), 10))
            check(f"launcher.starts-an-app-in-the-{whose}-flatpak-folder", listed and ran and d.is_closed(),
                  {"listed": bool(listed), "ran": ran, "now": d.now(), "notice": (d.node("launcher-notice") or {}).get("label")})
            if d.now()["open"]:  # by a fault above: what follows has it away
                d.chord()
                d.is_closed()
            os.remove(link)
        d.shows([*image, "org.example.Notes"])

        # One that cannot start.
        d.install("org.example.Broken", "Broken", "/nonexistent/program")
        d.shows([*image, "org.example.Broken", "org.example.Notes"])
        d.is_ready()
        d.chord()
        d.type("broken")
        d.shows(["org.example.Broken"])
        d.key(ENTER)
        notice = lambda: (d.node("launcher-notice") or {}).get("label")
        said = wait_for(notice, 10)
        back = wait_for(lambda: d.now()["open"], 3, 0.01)
        d.chord()
        gone = d.is_closed() and wait_for(lambda: d.node("launcher-notice") is None, 3, 0.02)
        check("launcher.comes-back-for-an-app-that-does-not-open", "Broken" in str(said) and bool(back and gone), {"said": said, "back": bool(back), "gone": bool(gone)})
        d.is_ready()
        d.chord()
        d.type("broken")
        d.shows(["org.example.Broken"])
        d.key(ENTER)
        d.type("ls")
        said = wait_for(notice, 10)
        time.sleep(0.5)
        away = not d.now()["open"]
        d.is_ready()
        d.chord()
        still = notice()
        d.chord()
        d.is_closed()
        check("launcher.not-over-what-is-typed", "Broken" in str(said) and away and still == said, {"said": said, "away": away, "at_the_opening": still})
        if d.now()["open"]:  # by a fault above: what follows has it away
            d.chord()
            d.is_closed()

        # Another scale, whole in its first picture. The keyboard's marks are the bar's and the window's.
        ask(d.ctl, {"cmd": "set_scale", "scale": 1.25})
        time.sleep(1.5)
        # The screen is now lower than the panel: the size it asks for is answered, or it draws nothing
        # until it is opened (T1185). So it hears of the blur while it is away.
        heard = [blurred(d, False), blurred(d, True)]
        check("launcher.hears-the-blur-unopened-at-another-scale", all(heard), {"off_and_on": heard})
        whole, has_material, seen = first_pictures(d, 1.25)
        check("launcher.right-at-another-scale", whole and has_material and seen["from_the_later_one"] <= 12 and near(seen["opaque"], opaque, 2),
              {**seen, "opaque_at_scale_1": opaque})
        ask(d.ctl, {"cmd": "set_scale", "scale": 1})
        time.sleep(1)

        for i in range(20):
            d.is_ready()
            time.sleep(0.1 + 0.003 * (i % 5))  # the frame without it is over: a key in one waits for the next
            d.chord()
            time.sleep(0.15)
            d.chord()
        shown = sorted(ms / 1000 for ms in d.now()["shown_us"][-20:])
        median = statistics.median(shown) if shown else -1
        print(f"MEASURE launcher: from the key to the screen {median:.1f} ms at the median, {shown[-1] if shown else -1:.1f} at the most, of {len(shown)}; "
              f"after the compositor's start the bar is on the screen at {since.get('bar')} ms and the panel is ready at {ready_ms} ms", flush=True)
        # Wide, for a shared runner: a panel that is drawn at the key takes some 60 ms (T972's trial).
        check("launcher.one-refresh-from-the-key", len(shown) >= 20 and 0 < median < 34, {"median_ms": round(median, 1), "n": len(shown)})
    finally:
        for w in opened:
            w.stop()
        d.stop("ships")


def pointer_and_closing():
    """The pointer in the panel, and letters typed as it closes (T1504). Two pages of apps, the last two
    of which say that they were started."""
    told = {}

    def prepare(d):
        for i in range(20):
            d.install(f"org.example.App{i}", f"App {i:02}")
        for id, name in (("org.example.ZuluOne", "Zulu One"), ("org.example.ZuluTwo", "Zulu Two")):
            command, told[id] = d.marks(id)
            d.install(id, name, command)

    d = Desktop(BUNDLE, prepare=prepare)

    def point(x, y, *states):
        ask_ok(d.ctl, {"cmd": "test_motion", "x": x, "y": y})
        for state in states:
            ask_ok(d.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})
            time.sleep(0.2)  # held, so that what the press down does is done before the release

    def press_on(id):
        """A press in the middle of the node, which is asserted to lie in the panel."""
        # Bounds are of the surface, which is in the middle of the screen.
        node = wait_for(lambda: d.node(id), 3, 0.02)
        if not node:  # the check that follows says what did not come of it
            return
        surface, (x, y, w, h) = d.node("launcher")["bounds"], node["bounds"]
        px, py = (SCREEN[0] - surface[2]) / 2 + x + w / 2, (SCREEN[1] - surface[3]) / 2 + y + h / 2
        assert w > 0 and h > 0 and abs(px - SCREEN[0] / 2) < PLATE[0] / 2 and abs(py - SCREEN[1] / 2) < PLATE[1] / 2, (id, node["bounds"], surface, px, py)
        point(px, py, "press", "release")

    def started():
        wait_for(lambda: any(os.path.exists(f) for f in told.values()), 5, 0.02)
        time.sleep(0.3)
        ran = sorted(id for id, f in told.items() if os.path.exists(f))
        for id in ran:
            os.remove(told[id])
        return ran

    def opened():
        d.is_closed()
        d.is_ready()
        d.chord()

    def closed():
        if d.now()["open"]:
            d.chord()
        d.is_closed()
        d.is_ready()

    try:
        ready = wait_for(lambda: d.now()["ready"], 40, 0.01) and wait_for(lambda: len(d.listed()[0]) == 20, 8, 0.02)
        check("launcher.pointer.ready", bool(ready), {"listed": d.listed()[0]})
        if not ready:
            return

        # Closed as the letters are typed, by the key and by a press beside the panel in turn: nothing of
        # them at the next opening, and every letter typed right after it.
        stayed, lost = [], []
        for i in range(16):
            gap, word = 0.004 * (i // 2 % 6), "as" if i % 2 else "df"
            opened()
            d.type(word)
            time.sleep(gap)
            if i % 2:
                point(60, 400, "press", "release")
            else:
                d.chord()
            assert d.is_closed(), d.now()
            d.is_ready()
            if not wait_for(lambda: d.field() == "", 1.5, 0.02):
                stayed.append({"round": i, "field": d.field()})
            d.chord()
            d.type("gh")
            typed = wait_for(lambda: d.field() == "gh", 3, 0.02)
            time.sleep(0.3)  # what the panel's going had still to say has been heard
            if not typed or d.field() != "gh":
                lost.append({"round": i, "field": d.field()})
            d.key(ESC)
            wait_for(lambda: d.field() == "", 3, 0.02)
            closed()
        check("launcher.letters-as-it-closes-are-gone", not stayed, {"rounds": 16, "stayed": stayed})
        check("launcher.letters-after-an-opening-are-all-there", not lost, {"rounds": 16, "lost": lost})

        # By the keys to the second page, so that the field has not been pressed away from before the tile is (first,
        # while it still hears the key).
        opened()
        d.key(PAGE_DOWN)
        second = wait_for(lambda: "org.example.ZuluTwo" in d.listed()[0], 3, 0.02)
        if second:
            press_on("launcher-org.example.ZuluTwo")
        ran = started()
        check("launcher.pointer.a-tile-of-a-page-reached-by-key-starts", bool(second) and ran == ["org.example.ZuluTwo"] and d.is_closed(), {"second_page": bool(second), "started": ran, "open": d.now()["open"]})
        closed()

        opened()
        d.type("zu")
        found = d.shows(["org.example.ZuluOne", "org.example.ZuluTwo"])
        press_on("launcher-org.example.ZuluTwo")
        ran = started()
        check("launcher.pointer.a-result-starts", found and ran == ["org.example.ZuluTwo"] and d.is_closed(), {"found": found, "started": ran, "open": d.now()["open"]})
        closed()

        opened()
        press_on("launcher-page-2")
        second = wait_for(lambda: "org.example.ZuluOne" in d.listed()[0], 3, 0.02)
        if second:
            press_on("launcher-org.example.ZuluOne")
        ran = started()
        check("launcher.pointer.a-tile-of-the-second-page-starts", bool(second) and ran == ["org.example.ZuluOne"] and d.is_closed(), {"second_page": bool(second), "started": ran, "open": d.now()["open"]})
        closed()

        opened()
        press_on("launcher-page-2")
        d.type("z")
        typed = wait_for(lambda: d.field() == "z", 3, 0.02)
        check("launcher.pointer.letters-after-a-dot", bool(typed) and d.now()["open"], {"field": d.field(), "open": d.now()["open"]})
        closed()
    finally:
        d.stop("pointer")


def icons_are_there():
    """With every app's icon read while the panel is away: the launcher's own, and those of the row of apps
    (shell-switcher), which the same program reads ahead at another size, from the same store (T1641)."""
    work = tempfile.mkdtemp(prefix="kit-launcher-icons-", dir="/tmp")
    program, noted = os.path.join(work, "picture-helper"), os.path.join(work, "noted")
    with open(program, "w") as f:
        f.write(STAND_IN.format(python=sys.executable, noted=noted))
    os.chmod(program, 0o700)
    text, helper = open(BUNDLE).read(), "/usr/libexec/rouge/picture-helper"
    bundle = os.path.join(SHELL, "dist", "icons.mjs")
    with open(bundle, "w") as f:
        f.write(text.replace(helper, program))
    colors = {}

    def add(d, i):
        """An app, and the color of its icon: no two next to each other have the same."""
        word, kind = "Clock Code Color Disk Font Game Mail Map Music Paint Photo Sound Task Text Video Web".split()[i % 16], ("Editor", "Manager", "Player", "Tools")[i // 16]
        id = f"org.example.App{i}"
        colors[id] = [40 + 37 * i % 200, 40 + 91 * i % 200, 40 + 53 * i % 200]
        icon = d.at(f"{id}.png")
        with open(icon, "w") as f:
            json.dump({"name": id, "color": colors[id]}, f)
        d.install(id, f"{word} {kind}", icon=icon)

    def reads(side=48):
        """Those that ended at that side. A line that crosses a page of the file can be seen half written."""
        lines = open(noted).read().split("\n")[:-1] if os.path.exists(noted) else []
        return [n for n in map(json.loads, lines) if n[1] == side]

    d = Desktop(bundle, prepare=lambda d: [add(d, i) for i in range(60)])
    try:
        ready = wait_for(lambda: d.now()["ready"], 40, 0.01)
        ready_at = time.time()
        page = [id for id in d.listed()[0] if id in colors] if wait_for(lambda: len(d.listed()[0]) == 20, 8, 0.02) else []
        all_read = wait_for(lambda: len(reads()) >= 60, 30)
        row_read = wait_for(lambda: len(reads(ROW_SIDE)) >= 60, 10)
        time.sleep(1)
        done, row, from_ = reads(), reads(ROW_SIDE), time.time()
        frames = lambda: [ask(d.ctl, {"cmd": "frames"})["frames"]["drawn"], d.app.frames()]
        before = frames()
        time.sleep(2)
        after, ticks = frames(), int(time.time() // 60) - int((from_ - 1) // 60)
        ahead = [n for n in done if n[0] not in page]
        shown = [n for n in done if n[0] in page]
        at_once = max(sum(a[2] <= b[2] < a[3] for a in done) for b in done) if done else 0
        check("launcher.icons.read-ahead-once-each", bool(ready and all_read) and text.count(helper) == 1 and sorted(n[0] for n in done) == sorted(colors) and len(page) == 17
              and min(n[2] for n in ahead) >= max(ready_at, *(n[3] for n in shown)) - 0.05 and at_once <= 2,
              {"apps": len(colors), "read": len(done), "on_the_page": len(page), "at_once": at_once,
               "first_ahead_after_ready_ms": round((min((n[2] for n in ahead), default=0) - ready_at) * 1000), "last_shown_after_ready_ms": round((max((n[3] for n in shown), default=0) - ready_at) * 1000)})
        check("launcher.icons.the-row-of-apps-has-its-own-too", bool(row_read) and sorted(n[0] for n in row) == sorted(colors), {"apps": len(colors), "read": len(row), "the_launcher_s": len(done)})
        check("launcher.icons.then-nothing-runs", reads() == done and reads(ROW_SIDE) == row and all(0 <= a - b <= ticks for a, b in zip(after, before)),
              {"read_meanwhile": len(reads()) - len(done), "screen_and_app_frames": [before, after], "minutes_begun": ticks})

        # The first picture that has a letter's results. Under the field: a small part of the names, which is
        # quick to ask for again and again, then at once where the icons are.
        saw = {}
        for letter in "mwpv":
            d.is_ready()
            d.chord()
            time.sleep(0.3)
            part = lambda x, w: ask(d.ctl, {"cmd": "picture", "rect": [x, 246, w, 256]})["png"]
            empty = part(368, 60)
            d.key(CODES[letter])
            wait_for(lambda: part(368, 60) != empty, 3, 0.002)
            rows = png_rows(part(343, 8))
            time.sleep(0.2)
            ids = d.listed()[0]
            saw[letter] = {"found": len(ids), "never_shown_before": sum(id not in page for id in ids), "with_its_icon": sum(near(pixel(rows, 4, 16 + 32 * i), colors.get(id, [0, 0, 0]), 3) for i, id in enumerate(ids))}
            d.chord()
            d.is_closed()
        time.sleep(0.5)
        check("launcher.icons.in-the-first-picture-of-the-results", all(s["never_shown_before"] == s["found"] == s["with_its_icon"] > 2 for s in saw.values()) and reads() == done, {**saw, "read_meanwhile": len(reads()) - len(done)})

        # What a letter and Backspace cost, with rows that have icons: a frame for the field and one for the
        # list, or one for both. The bar's clock draws one of its own a little after each minute begins
        # (minute.ts: 50 ms and more), so nothing is counted around that. `at_ms`: each frame's time after
        # the count began, to tell whose a third one is.
        frame_log = lambda: ask(d.ctl, {"cmd": "frames"})

        def cost(code):
            before, into = frame_log(), time.time() % 60
            d.key(code)
            time.sleep(0.3)  # under the caret's next blink
            log = frame_log()["frames"]
            count = log["drawn"] - before["frames"]["drawn"]
            return {"frames": count, "at_ms": [round(at - before["uptime_ms"]) for at, _ in log["recent"][max(0, len(log["recent"]) - count):]],
                    "s_into_the_minute": round(into, 2), "rows": len(d.listed()[0])}

        costs = {}
        for first, second in ("mu", "ph", "cl"):
            d.is_ready()
            into = time.time() % 60
            if not 1 <= into <= 57:  # what follows takes 1.3 s
                time.sleep((61 - into) % 60)
            d.chord()
            time.sleep(0.3)  # the panel is there, and its caret first blinks after 0.65 s
            costs[first] = cost(CODES[first])
            d.key(CODES[second])
            time.sleep(0.3)
            fewer = len(d.listed()[0])
            costs[first + second + " back"] = {**cost(BACKSPACE), "rows_before": fewer}
            d.chord()
            d.is_closed()
        check("launcher.icons.two-frames-a-letter", all(1 <= c["frames"] <= 2 and c["rows"] > c.get("rows_before", 0) for c in costs.values()), costs)

        add(d, 60)
        one_more = wait_for(lambda: len(reads()) > 60 and len(reads(ROW_SIDE)) > 60, 10)
        time.sleep(1)
        news = [[n[0] for n in reads(side)[60:]] for side in (48, ROW_SIDE)]
        check("launcher.icons.only-the-new-app-s", bool(one_more) and news == [["org.example.App60"]] * 2, {"read": news})

        # Another scale, so all of them anew. Twice the panel is opened before they are: once the program is at
        # that scale and waits with those ahead, and once the first of these is read. Both times only what it
        # shows is read while it is open.
        others = lambda since=0: [n[0] for n in reads(60) if n[2] > since and n[0] not in page]
        ask(d.ctl, {"cmd": "set_scale", "scale": 1.25})
        saw = {}
        for when, seconds in (("before", 2), ("amid", 1)):
            d.is_ready()
            begun = wait_for(others if when == "amid" else lambda: reads(60), 5, 0.005)
            d.chord()
            opened = wait_for(lambda: d.now()["open"], 3, 0.005)
            # What had begun by then may end.
            since = time.time() + 0.15
            time.sleep(seconds)
            saw[when] = {"open": bool(opened and begun), "read_by_then": len(reads(60)), "begun_for_others": others(since)}
            d.chord()
        all_anew = wait_for(lambda: len(reads(60)) >= 61, 20)
        time.sleep(1)
        check("launcher.icons.none-ahead-while-it-is-open", bool(all_anew) and all(s["open"] and s["begun_for_others"] == [] for s in saw.values()) and saw["before"]["read_by_then"] == len(page) < saw["amid"]["read_by_then"] < 61
              and sorted(n[0] for n in reads(60)) == sorted(colors) and len(reads()) == 61, {**saw, "read_at_last": len(reads(60)), "at_the_scale_before": len(reads())})
    finally:
        d.stop("icons")
        shutil.rmtree(work, ignore_errors=True)


def long_names():
    """Apps whose names begin alike, in German (T2475). A name that does not fit one line has a second, so
    that they can be told apart, and a name that fits keeps one. Every cell has the same size."""
    offices = [f"LibreOffice {n}" for n in ("Base", "Calc", "Draw", "Impress", "Math", "Writer")]
    # The first line of the grid, then the apps of the image among the long ones.
    shorts = [f"App {n}" for n in "ABCDE"]

    def prepare(d):
        for i, name in enumerate(shorts + offices + ["Remote Desktop Connection Manager"]):
            d.install(f"org.example.N{i:02}", name)
        d.install("org.example.Said", "Text Editor\nName[de]=Editor")

    d = Desktop(BUNDLE, {"LC_ALL": "de_DE.UTF-8"}, prepare=prepare)
    try:
        ready = wait_for(lambda: d.now()["ready"], 40, 0.01) and wait_for(lambda: len(d.listed()[0]) == 16, 8, 0.02)
        check("launcher.names.ready", bool(ready), {"listed": d.listed()[0]})
        if not ready:
            return
        d.is_ready()
        blurred(d, False)
        # The pointer out of the panel: over a cell it would be taken for a name's ink.
        ask_ok(d.ctl, {"cmd": "test_motion", "x": 60, "y": 400})
        d.chord()
        time.sleep(0.6)
        rows, surface = d.picture(), d.node("launcher")["bounds"]
        tiles = {}
        for id in d.listed()[0]:
            node = d.node(f"launcher-{id}")
            x, y, w, h = node["bounds"]
            tiles[node["label"]] = (round((SCREEN[0] - surface[2]) / 2 + x), round((SCREEN[1] - surface[3]) / 2 + y), round(w), round(h))

        def line(name, n):
            """The pixels of a tile where its name's line `n` (0 or 1) stands, under the icon."""
            x, y, w, _ = tiles[name]
            return [pixel(rows, px, py) for py in range(y + 54 + 16 * n, y + 70 + 16 * n) for px in range(x + 2, x + w - 2)]

        def has_ink(name, n):
            x, y, _, _ = tiles[name]
            bare = pixel(rows, x + 1, y + 54 + 16 * n)
            return sum(not near(p, bare, 40) for p in line(name, n)) > 20

        check("launcher.names.said-in-german", "Editor" in tiles and "Text Editor" not in tiles, {"names": sorted(tiles)})
        check("launcher.names.cells-are-one-size", {t[2:] for t in tiles.values()} == {(96, 88)}, {"sizes": sorted({t[2:] for t in tiles.values()})})
        long = offices + ["Remote Desktop Connection Manager"]
        check("launcher.names.a-long-one-has-two-lines", all(has_ink(n, 0) and has_ink(n, 1) for n in long), {n: [has_ink(n, 0), has_ink(n, 1)] for n in long})
        short = shorts + ["Editor"]
        check("launcher.names.a-short-one-has-one", all(has_ink(n, 0) and not has_ink(n, 1) for n in short), {n: [has_ink(n, 0), has_ink(n, 1)] for n in short})
        alike = [(a, b) for i, a in enumerate(offices) for b in offices[i + 1:] if line(a, 0) + line(a, 1) == line(b, 0) + line(b, 1)]
        check("launcher.names.libreoffice-apps-are-told-apart", not alike, {"alike": alike})

        saved = os.environ.get("KIT_JOB_FILES")
        if saved:
            # With the selection on a name of two lines, the first of the third line.
            for _ in range(3):
                d.key(DOWN)
                time.sleep(0.1)
            for look in ("light", "dark"):
                d.app.call("appearance", dark=look == "dark")
                time.sleep(1.5)
                with open(os.path.join(saved, f"launcher-names-{look}.png"), "wb") as f:
                    f.write(ask(d.ctl, {"cmd": "picture"})["png"])
    finally:
        d.stop("names")


def sums():
    """A sum typed in the panel (T143), its answer pasted in a window, and `native.copy` from a window
    pasted in a second one."""
    told = []

    def prepare(d):
        command, file = d.marks("orange")
        d.install("org.example.Orange", "100% Orange Juice", command)
        told.append(file)

    d = Desktop(BUNDLE, prepare=prepare)
    other, third = None, None
    digits = dict(zip("123456789", range(2, 11))) | {"0": 11}
    # On the compositor's keys: "*" and "%" are Shift with 8 and 5.
    shifted = {"*": 9, "%": 6}

    def enter_text(text):
        for c in text:
            if c in shifted:
                d.key(SHIFT, "press")
                d.key(shifted[c])
                d.key(SHIFT, "release")
            else:
                d.key(digits[c])

    def paste():
        d.key(CTRL, "press")
        d.key(V)
        d.key(CTRL, "release")

    def states(id):
        return (d.node(id) or {}).get("states") or []

    def label(id):
        return (d.node(id) or {}).get("label")

    def its(node):
        return None if other is None else (find(other.tree(), node) or {})

    try:
        d.is_ready()
        d.chord()
        enter_text("12*7")
        shown = wait_for(lambda: label("launcher-answer") == "12*7 equals 84", 5, 0.02)
        check("launcher.sum.shown-while-typing", bool(shown) and "selected" in states("launcher-answer") and label("launcher-none") is None,
              {"field": d.field(), "row": d.node("launcher-answer")})
        d.key(ENTER)
        said = wait_for(lambda: label("launcher-copied"), 3, 0.02)
        check("launcher.sum.return-copies-and-the-panel-stays", said == "Copied" and d.now()["open"] and d.field() == "12*7",
              {"said": said, "open": d.now()["open"], "field": d.field()})
        check("launcher.sum.copied-is-said-for-a-moment", bool(said) and bool(wait_for(lambda: label("launcher-copied") is None, 4, 0.05)) and d.now()["open"],
              {"still": label("launcher-copied"), "open": d.now()["open"]})
        d.key(ESC)
        d.key(ESC)
        d.is_closed()

        other = window(d.ours)
        wait_for(d.focused, 10)
        d.key(TAB)
        time.sleep(0.3)
        paste()
        got = wait_for(lambda: its("sh-field").get("value") == "84", 5, 0.05)
        check("launcher.sum.another-app-pastes-it", bool(got), {"its_field": its("sh-field").get("value"), "focused": d.focused()})
        d.key(ENTER)
        taken = wait_for(lambda: its("sh-copied").get("label") == "true", 5, 0.05)
        # A second instance, in front and with the keyboard, as one the person opens.
        before = d.focused()
        token = ask(d.ctl, {"cmd": "test_token"})["token"]
        third = window({**d.ours, "KIT_NEW_INSTANCE": "1", "XDG_ACTIVATION_TOKEN": token}, n=1)
        wait_for(lambda: d.focused() and d.focused() != before, 10)
        d.key(TAB)
        time.sleep(0.3)
        paste()
        of_third = lambda: (find(third.tree(), "sh-field") or {}).get("value")
        pasted = wait_for(lambda: of_third() == "from a window", 5, 0.05)
        check("launcher.copy.from-an-apps-window", bool(taken and pasted), {"its_answer": its("sh-copied").get("label"), "pasted": of_third()})

        d.is_ready()
        d.chord()
        wait_for(lambda: d.now()["open"], 5, 0.02)
        enter_text("100%")
        wait_for(lambda: d.node("launcher-answer"), 5, 0.02)
        order = []

        def walk(node):
            if node.get("id") in ("launcher-org.example.Orange", "launcher-answer"):
                order.append(node["id"])
            for child in node.get("children") or []:
                walk(child)
        walk(d.tree())
        is_first = order == ["launcher-org.example.Orange", "launcher-answer"] and "selected" in states(order[0]) and "selected" not in states("launcher-answer")
        seen = {"order": order, "answer": d.node("launcher-answer")}
        # What Return does, not only what is drawn selected: it starts the app.
        d.key(ENTER)
        ran = bool(wait_for(lambda: os.path.exists(told[0]), 10))
        check("launcher.sum.an-app-the-text-finds-stays-first", is_first and ran and d.is_closed(), {**seen, "started": ran})

        if d.now()["open"]:  # by a fault above: what follows has it away
            d.chord()
            d.is_closed()
        d.is_ready()
        d.chord()
        wait_for(lambda: d.field() == "", 3, 0.02)
        enter_text("100%")
        wait_for(lambda: d.node("launcher-answer"), 5, 0.02)
        d.key(DOWN)
        chosen = wait_for(lambda: "selected" in states("launcher-answer"), 3, 0.02)
        d.key(ENTER)
        said = wait_for(lambda: label("launcher-copied"), 3, 0.02)
        check("launcher.sum.the-arrows-reach-it", bool(chosen) and said == "Copied" and d.now()["open"], {"chosen": bool(chosen), "said": said})
    finally:
        for app in (third, other):
            if app is not None:
                app.stop()
        d.stop("sums")


def pasting():
    """A paste into the panel's field (T2429): what an app copied, and what was copied in the field
    itself; with Control, and with the logo key on our desktop. The app beside it pastes as before."""
    for desktop, held, name in (("GNOME", CTRL, "control"), ("Rouge", LOGO, "command")):
        d = Desktop(BUNDLE, compositor_env={"XDG_CURRENT_DESKTOP": desktop})
        other = None
        try:
            d.is_ready()
            other = window({**d.ours, "XDG_CURRENT_DESKTOP": desktop})
            its = lambda: (find(other.tree(), "sh-field") or {}).get("value") or ""
            wait_for(d.focused, 10)
            d.key(TAB)
            time.sleep(0.3)
            d.type("from")
            typed = wait_for(lambda: its() == "from", 5, 0.05)
            d.hold(held, A)
            d.hold(held, C)
            # The app pastes it itself: it has copied, which it must before the keyboard leaves it.
            d.key(RIGHT)
            d.hold(held, V)
            typed = typed and wait_for(lambda: its() == "fromfrom", 5, 0.05)
            d.chord()
            opened = wait_for(lambda: d.now()["open"] and d.field() == "", 5, 0.05)
            d.hold(held, V)
            got = wait_for(lambda: d.field() == "from", 5, 0.05)
            check(f"launcher.paste.{name}.what-an-app-copied", bool(typed and opened and got), {"typed": its(), "field": d.field()})
            d.type("x")
            d.hold(held, A)
            d.hold(held, C)
            d.key(BACKSPACE)
            emptied = wait_for(lambda: d.field() == "", 3, 0.05)
            d.hold(held, V)
            got = wait_for(lambda: d.field() == "fromx", 5, 0.05)
            check(f"launcher.paste.{name}.what-was-copied-in-the-field", bool(emptied and got), {"emptied": bool(emptied), "field": d.field()})
            d.chord()
            d.is_closed()
            d.key(RIGHT)
            d.hold(held, V)
            got = wait_for(lambda: its() == "fromfromfromx", 5, 0.05)
            check(f"launcher.paste.{name}.an-apps-window-pastes-it", bool(got), {"its_field": its()})
        finally:
            if other is not None:
                other.stop()
            d.stop(f"pasting-{name}")


def broken_for_good():
    state = os.path.join(tempfile.mkdtemp(prefix="kit-launcher-state-", dir="/tmp"), "state.json")
    with open(state, "w") as f:
        f.write('{"launcher": true}')
    d = Desktop(FAULTS, {"FAULTS_STATE": state})
    failed = lambda: d.text().count('"event":"part-failed","part":"launcher"')
    is_bar_drawn = lambda: near(pixel(d.picture(), *BAR), (0, 0, 0), 8)
    ended = lambda: d.text().count("has no panel")
    still = lambda: d.text().count("still has no panel")
    try:
        bar = wait_for(is_bar_drawn, 40)
        out = wait_for(lambda: failed() >= 5, 20)
        first = d.pid()
        check("launcher.broken.left-out-and-the-bar-stays", bool(bar and out) and is_bar_drawn() and not d.now()["surface"], {"failures": failed(), "now": d.now()})
        d.chord()
        again = wait_for(lambda: failed() >= 6, 1.5, 0.02)
        check("launcher.broken.the-key-has-it-tried-again", bool(again) and d.pid() == first, {"failures": failed()})
        gone = wait_for(lambda: d.pid() != first, 6, 0.02)
        back = wait_for(is_bar_drawn, 15)
        second = d.pid()
        check("launcher.broken.the-program-is-ended-once", bool(gone and back) and ended() - still() == 1, {"pids": [first, second], "lines": [ended() - still(), still()]})
        for _ in range(2):
            wait_for(lambda: failed() >= 11, 20)
            d.chord()
            time.sleep(2.6)
        check("launcher.broken.and-not-again", d.pid() == second and ended() - still() == 1 and still() == 2 and is_bar_drawn(), {"pid": [second, d.pid()], "lines": [ended() - still(), still()]})
        with open(state + ".new", "w") as f:
            f.write("{}")
        os.rename(state + ".new", state)
        time.sleep(0.3)
        d.chord()
        shown = wait_for(lambda: d.now()["open"], 5, 0.02)
        check("launcher.broken.repaired-it-opens-at-the-key", bool(shown) and d.pid() == second, {"now": d.now()})
    finally:
        d.stop("broken")
        shutil.rmtree(os.path.dirname(state), ignore_errors=True)


def assistive(is_on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def heard():
    """What an assistive client is told has the focus: as the panel opens, as another result is selected, and once it is away."""
    assistive(True)
    names = {"org.example.Files": "Files", "org.example.Settings": "Settings", "org.example.Songs": "Songs", "org.example.TaskManager": "Task Manager"}
    d = Desktop(BUNDLE, prepare=lambda desktop: desktop.install("org.example.Songs", "Songs"))
    try:
        ready = bool(wait_for(lambda: d.now()["ready"], 40, 0.05)) and bool(wait_for(lambda: sorted(d.listed()[0]) == sorted(names), 8, 0.05))
        client = Client(d.pid())

        # (All of the program's surfaces have one name there, so the panel is the one that its field is in.)
        surface = lambda: next((n["path"].rsplit("/", 1)[0] for n in client.walk() if n["name"] and n["name"] == field()), None)
        showing = lambda: [n["path"] for n in client.walk() if n["path"].rsplit("/", 1)[0] == panel and SHOWING in n["states"]]

        def told(does, awaited):
            """The names of what the client was told has the focus since `does`, once `awaited()` is the last of them."""
            now = lambda: [client.node(l.split(":")[0].strip())["name"] for l in e.lines if "StateChanged ('focused', 1" in l]
            with client.events() as e:
                does()
                wait_for(lambda: now()[-1:] == [awaited()], 5)
            return now(), awaited()

        field = lambda: (d.node("launcher-field") or {}).get("label")
        chosen = lambda: next((names[id] for id in d.listed()[1]), None)
        panel = surface()
        made = showing()
        opens, its = told(d.chord, field)
        check("launcher.heard.the-field-as-it-opens", ready and its and opens[-1:] == [its], {"ready": ready, "told": opens, "field": its})
        first, one = told(lambda: d.type("s"), chosen)
        then, other = told(lambda: (d.key(DOWN), wait_for(lambda: chosen() != one, 5)), chosen)
        check("launcher.heard.each-result-selected", one and other and one != other and first[-1:] == [one] and then == [other],
              {"typed": first, "selected": one, "down": then, "selected_then": other})
        d.key(ESC)
        d.key(ESC)
        closed = d.is_closed()
        focused = lambda: [n["name"] for n in client.walk() if 12 in n["states"]]
        silent = bool(wait_for(lambda: not focused(), 5))
        check("launcher.heard.nothing-once-it-is-away", ready and closed and silent, {"closed": closed, "focused": focused()})
        with client.events() as e:
            d.chord()
            seen = wait_for(showing, 5) or []
            d.key(ESC)
            went = d.is_closed() and bool(wait_for(lambda: not showing(), 5))
        turns = {path: [int(m[1]) for l in e.lines if l.startswith(path + ":") and (m := re.search(r"StateChanged \('showing', (\d)", l))] for path in seen}
        check("launcher.heard.showing-while-it-is-open-alone", bool(panel) and made == [] and len(seen) > len(names) and went and all(t == [1, 0] for t in turns.values()),
              {"before_its_first_opening": len(made), "open": len(seen), "none_after": went, "told": sorted(map(str, turns.values()))[:3]})

        def rows(node):
            yield node
            for child in node.get("children") or []:
                yield from rows(child)

        # The list of shortcuts, at Command-?: what is told of a key is the name the desktop calls it by.
        d.chord()
        wait_for(showing, 5)
        for code, state in ((125, "press"), (42, "press"), (53, "press"), (53, "release"), (42, "release"), (125, "release")):
            d.key(code, state)
        keys_told = lambda: [n.get("description") for n in rows(d.tree()) if str(n.get("id")).startswith("shortcuts-command-") and n.get("label") == "Launcher"]
        wait_for(keys_told, 5)
        told_of = keys_told()
        check("launcher.heard.the-key-is-command", told_of == ["Command+Space"], {"told": told_of})
        d.key(ESC)
        d.key(ESC)
    except (LookupError, RuntimeError) as e:
        check("launcher.heard.run", False, {"error": str(e)})
    finally:
        d.stop("heard")
        assistive(False)


def main():
    for bundle in (BUNDLE, FAULTS):
        if not os.path.exists(bundle):
            check("launcher.app", False, f"no bundle at {os.path.relpath(bundle, KIT)} (behaviour.sh builds it)")
            return len(failures)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("launcher.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED launcher: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return len(failures)
    if HELPER is None:
        check("launcher.system-helper", False, "no system helper, so there are no apps to list: none at " + ", ".join(HELPERS))
        return len(failures)
    as_it_ships()
    pointer_and_closing()
    icons_are_there()
    long_names()
    sums()
    heard()
    pasting()
    broken_for_good()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
