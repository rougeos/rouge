"""The desktop as a check has it: our compositor, headless, with the desktop's one program as its one
piece and a folder of apps made for the run (`Desktop`), the keys, what several checks ask of it, and
a window of the compositor's test client (`Window`). The compositor's binary as compositor.py says."""
import glob, os, shutil, signal, subprocess, tempfile, time

from compositor import COMPOSITOR, ask, wait_for
from kitapp import CLI, NODE, Inspect, InspectError, find
from pixels import pixel, png_rows

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
SHELL = os.path.join(KIT, "..", "desktop", "apps", "shell")
BUNDLE = os.path.join(SHELL, "dist", "app.mjs")
FAULTS = os.path.join(SHELL, "test", "app", "dist", "faults.mjs")
HELPERS = [h for h in (os.environ.get("KIT_SYSTEM_HELPER"), os.path.join(KIT, "target", "addon", "kit-system"),
                       os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system")) if h]
HELPER = next((h for h in HELPERS if os.access(h, os.X_OK)), None)
SCREEN, PLATE = (1200, 800), (560, 488)
# The material's opaque form, in light.
OPAQUE = (0xE5, 0xE5, 0xE5)
LOGO, SPACE, ESC, ENTER, DOWN, BACKSPACE, PAGE_DOWN = 125, 57, 1, 28, 108, 14, 109
SHIFT, CTRL, TAB, RIGHT, A, C, V = 42, 29, 15, 106, 30, 46, 47
CODES = dict(zip("qwertyuiop", range(16, 26))) | dict(zip("asdfghjkl", range(30, 39))) | dict(zip("zxcvbnm", range(44, 51)))
# AT-SPI's state, by number.
SHOWING = 25
# The menu bar's black, between its mark and its middle.
BAR = (200, 14)
PROBE = os.path.join(os.path.dirname(COMPOSITOR), "probe-client")
if not os.path.exists(PROBE):
    PROBE = os.path.join(os.path.dirname(COMPOSITOR), "examples", "probe-client")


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


def assistive(is_on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


class Window:
    """The compositor's test client with one window of the app `name`."""

    def __init__(self, desktop, name, size=(300, 200), color="3355aa"):
        self.p = subprocess.Popen([PROBE], env=dict(os.environ, **desktop.ours, PROBE_CONTROL=desktop.ctl),
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.say(f"toplevel {size[0]} {size[1]} {color} app={name}")

    def say(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        return self.p.stdout.readline().strip()

    def close(self):
        self.p.kill()
        self.p.wait()
