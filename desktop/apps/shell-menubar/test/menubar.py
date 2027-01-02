"""The menu bar (T430), started as it ships, in the desktop's one program (../desktop/apps/shell, T809) and from
its declaration, under the headless session's compositor (sway), with an ordinary window beside it (the shell part's test
window, test/app/shell.tsx in the components' tests):

- it is shown along the top of the display, as wide as the display and 28 high, drawn black,
  with the system menu's mark at its start (read from the display's pixels: the one check that
  the bar is drawn at all), and the mark is labelled "System menu"; its surface is 126 high, for
  what grows out of the bar's middle (T555);
- it reserves the bar's height only: a tiled window starts 28 below the display's top;
- only the bar takes the pointer: a press on the window's button, under the surface's clear part
  below the bar, reaches the window (T555);
- Caps Lock, from the feed: the first state is where the bar starts, and shows nothing; a change
  grows the overlay's pill under the bar's middle, drawn black within 6 s and saying "Caps Lock
  on", then "Caps Lock off" in place; it goes 2 s after the last change, and the window shows there
  again (T555). On time, black within 1.5 s, is its own line, KNOWN on an empty shader cache
  until T577 lands;
- the volume (T555, step 2), with the sound helper (desktop/system) over its stand-in sound server
  (desktop/system/tests/standin, following every write): the first volume read shows nothing; the
  volume keys on the feed step it by a sixteenth and the pill says the value read back ("Volume,
  94%"), up at full writes nothing and keeps the pill; mute says "Volume, muted", and down while
  muted unmutes; a held key (a press and its repeats) ends at its last step, the pill never going
  back on its way, with every write quick and with writes slower than the repeat (steps waiting
  behind a write replaced by the last), and the pill goes after 1.5 s; a change of the volume or
  the mute that no key made shows nothing (T3149); with no sound service a key shows nothing and writes nothing, and the service's return
  shows nothing;
- the brightness keys (T1262), over a stand-in of the power service (com.rougeos.Power) that keeps
  every call: each of the four keys asks for one step of a sixteenth, and the pill says the level
  answered ("Brightness, 66%", "Keyboard light, 56%"), one the bar could not work out included, and
  at the end of the range too; a held key has one call under way at a time, the steps meanwhile added
  into the next, and ends at the level of the last answer; with no service, a refusal or a keyboard
  light the computer does not have, nothing shows and the next key asks again, one line in the log
  for all; a volume key and then a brightness key make one pill; a level changed at the service by no
  key shows nothing, and the bar never follows the service;
- while the compositor asks for the levels, which it does behind the lock, each thing that the pill shows
  after a volume or brightness key is said to it too, and with that over nothing is (T2219);
- it never takes the keyboard: with the window's field focused, keys typed go to the field, and
  still do after a press on the bar;
- the focused app's name follows the compositor's feed (a socket pair handed as the compositor
  hands it, ROUGE_SHELL_FEED): "Tasks" for our app's id, "org.example.Other" for an id nothing
  installed names, shown as itself, and no name with no focus. The names are read by the system
  helper from a folder that stands for the image (KIT_SYSTEM_IMAGE), holding the declaration of
  every app the image ships, as it is here, and one desktop entry of another app; an entry added
  while a window of its app has the focus changes the id into the name (T613);
- the system menu (T2200): it holds Sleep, and Lock Screen once the feed says the screen can be
  locked, and a press on that row orders it;
- the sign of game mode (T1961), from the same feed: none before a game has had the mode; its menu has the
  game by its name, checked; a press on that says so of the app, and nothing changes before the feed
  says it; turned off, the sign stays with the check gone, until the game has quit;
- the desktops (T629), from the same feed: no dot while there is one, a dot for each of several with
  the one shown marked, and a press on a dot asks the compositor for it by its number;
- the clock follows the session's zone (TZ): the clock of a bar in a zone 5:30 east of UTC and
  of a bar in UTC, read in the same minute, say that minute in each zone, in the bar's words
  ("Thu Jan 15  4:40 PM");
- the clock is right at once when the computer woke (T1866), which the check plays with a clock of the
  bar's own that it sets on (test/app/clockSetOn.cjs) and the feed's count of wakes: the first count
  is no wake; at the next one the bar says the new minute, and the minute after it comes at its start
  and not when the timer of before the sleep ends; of two wakes within a second the last one's minute is
  shown; and a wake in the minute that is shown draws nothing;
- as the minute turns, from 4:09 to 4:12 PM, neither the clock nor any item before it moves (T2505), and
  the times that the clock's room is taken from are told to nobody: one time is heard, the one it is;
- the battery is the power service's (T2223), a stand-in (desktop/system's fake-power) on a system bus
  of its own: it reads "Battery 57%", and a press opens its menu with the charge, the power source and
  the time, which follow the service while it is open: on battery, charging, full, and with no
  estimate, where no time is said; "Battery Settings…" is there only once Settings is installed, and
  starts it; the item goes with the service and comes back with it; there is none where the service
  says the computer has no battery, nor where there is no service;
- what is lit of a pressed item leaves bar between it and its neighbors, and over and under (T2745);
- every item takes a press on the top row and the lowest one, with no point between two of a row (T2768);
- the system menu and the clock take a press as far as the screen's left and right edges, corner pixels
  included, with the pointer pushed into the corner, at scales 1, 1.75 and 2; with another screen on
  either side, its columns next to the bar's screen open nothing (T2768);
- the desktops' dots fade as they come and go (T2756), read and pictured with the motions' clock slowed;
- the sign that the microphone is in use (T110), over a stand-in of the permissions service
  (com.rougeos.Permissions, method Uses): none while nothing records, one that waits or was refused
  and another device's use drawing none; orange and first of the status while a program records, with
  the dot's surface and one line said aloud; its menu names each, an app by its name and another by
  what it calls itself, and a press on an app's row activates it; a service that stops answering
  leaves the sign as it was, then makes it gray, saying that it cannot tell; with no service there
  is none;
- started with no display at all, it exits 69, which the compositor reads as "do not start me
  again", and says why on one line and nothing else, five times of five (the image's Node test
  reads the same, os/files/test-node; T810).

The words are read from the inspect interface's tree, which holds a shell surface's content
(docs/backend.md, "The inspect interface").

The program's bundle is ../desktop/apps/shell/dist/app.mjs, the system helper the build job's (beside the
native module) or desktop/system's release build (`cargo build --release` there), and MENUBAR_BUNDLE (a build of it with
another keyboard mode, to show that the keyboard's check fails when it should). Linux, in the
headless session:

    python3 ../desktop/apps/shell-menubar/test/menubar.py     # after building the bar and test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, errno, fcntl, json, math, os, re, select, shutil, socket, subprocess, sys, tempfile, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
from kitapp import CLI, NODE, App, InspectError, centre, find, ids, pointer, results_folder  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import typed  # noqa: E402
from sway import colour_at, log_tail, near_on_screen as near, output_size, pixels, shown_surface, sway, window, window_y_once_moved  # noqa: E402
from upower import FAKE_POWER, UPower  # noqa: E402
from uses import FakeUses  # noqa: E402

PROGRAM = os.path.join(KIT, "..", "desktop", "apps", "shell")
# The apps the image ships with a window (os/elements/apps/files.bst, os/elements/kit/play.bst),
# by their folder. The bar shows each by the name its declaration gives (T613).
REPO = os.path.dirname(KIT)
SHIPPED = [
    os.path.join(REPO, "apps", "files"),
    os.path.join(KIT, "..", "tools", "tasks"),
    os.path.join(KIT, "apps", "demo"),
    os.path.join(KIT, "apps", "prototypes", "messages"),
]
BUNDLE = os.environ.get("MENUBAR_BUNDLE") or os.path.join(PROGRAM, "dist", "app.mjs")
HEIGHT = 28
# The surface: the bar and, under it, the room for what grows out of its middle (src/overlay.ts).
SURFACE = HEIGHT + 8 + 90
# The overlay's pill at rest: 8 under the bar, 232 by 44, centred.
PILL_Y, PILL_W, PILL_H = HEIGHT + 8, 232, 44
ZONE, ZONE_OFFSET = "Asia/Kolkata", 330  # minutes east of UTC, with no summer time

# The clock's words, as src/clock.tsx writes them in English.
WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]

# The mark's place: after the band's 8 pt, the mark's box (8, 16, 8).
MARK_END = 40

# The sound helper and its stand-in tools (pw-dump, wpctl), over a state folder made for the run.
# The helper is KIT_SYSTEM_HELPER, the one the build job put beside the native module, or a
# checkout's own build, the first that is there (the part's build makes the last where cargo is).
SYSTEM = os.path.join(KIT, "..", "desktop", "system")
HELPERS = [h for h in (os.environ.get("KIT_SYSTEM_HELPER"), os.path.join(KIT, "target", "addon", "kit-system"),
                       os.path.join(SYSTEM, "target", "release", "kit-system")) if h]
HELPER = next((h for h in HELPERS if os.access(h, os.X_OK)), None)
STANDIN = os.path.join(SYSTEM, "tests", "standin")
sys.path.insert(0, STANDIN)
from curve import figure  # noqa: E402  (what a position is to the stand-in tool)
CLOCK_SET_ON = os.path.join(HERE, "app", "clockSetOn.cjs")


def ink(x0, x1, y=0):
    """The columns from x0 to x1 (excluded) of the bar whose top is at `y` that hold a light pixel
    (the bar's ink, on its black)."""
    w, h, px = pixels((x0, y, x1 - x0, HEIGHT))
    cols = []
    for x in range(w):
        if any(sum(px[(r * w + x) * 3:(r * w + x) * 3 + 3]) > 3 * 96 for r in range(2, h - 2)):
            cols.append(x0 + x)
    return cols


def span(cols):
    return 0 if not cols else cols[-1] - cols[0] + 1


def image_folder(root):
    """A folder laid out as the image's /usr, as far as an app's name goes: the shipped apps'
    declarations and an entry of another app."""
    for i, folder in enumerate(SHIPPED):
        os.makedirs(os.path.join(root, "lib", "rouge", "apps", str(i)))
        shutil.copy(os.path.join(folder, "package.json"), os.path.join(root, "lib", "rouge", "apps", str(i)))
    entry(root, "org.example.Editor", "Editor")
    return root


def entry(root, app_id, name, more=""):
    """Installs a desktop entry in `root`, as an installer does: written beside, then put in place."""
    folder = os.path.join(root, "share", "applications")
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, ".new"), "w") as f:
        f.write(f"[Desktop Entry]\nType=Application\nName={name}\n{more}")
    os.rename(os.path.join(folder, ".new"), os.path.join(folder, app_id + ".desktop"))


def settings_env(image):
    """For an app that may ask for a page of Settings: where Settings is looked for when it is asked,
    its unit too, and no check of which process holds its name (all for the test build of the module)."""
    return {"KIT_TEST_IMAGE_SHARE": os.path.join(image, "share"), "KIT_TEST_IMAGE_UNITS": os.path.join(image, "units"),
            "KIT_TEST_OWNER_UNCHECKED": "1"}


@contextlib.contextmanager
def settings_stand_in(image):
    """Settings, installed in `image` now: a stand-in holds its name on the bus and answers, as a Settings
    that is running does. Gives the links that it was asked to open so far."""
    calls = os.path.join(image, "settings-calls")
    with open(calls, "w") as heard:
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Application'"], stdout=heard)
    standin = subprocess.Popen(["dbus-test-tool", "echo", "--session", "--name=com.rougeos.Settings"])
    try:  # either of the two left running would hold the whole run open
        os.makedirs(os.path.join(image, "units"), exist_ok=True)
        open(os.path.join(image, "units", "app-com.rougeos.Settings.service"), "w").close()
        entry(image, "com.rougeos.Settings", "Settings", "Exec=true\nDBusActivatable=true\nMimeType=x-scheme-handler/rouge-settings;\n")
        yield lambda: re.findall(r'string "(rouge-settings:[^"]*)"', open(calls).read())
    finally:
        for process in (monitor, standin):
            process.kill()
            process.wait()


def start_bar(feed, zone, n, system_bus, sound, image, home=None, more={}):
    """The program from its own folder, in `zone`, with the system bus at `system_bus` (None: none, so
    that no service of the machine's is heard), its sound from the
    stand-in server whose state is `sound` and the apps' names from `image`, handed `feed` (one end
    of a socket pair, or None) inheritable, as the compositor hands it. A second program beside the
    first needs a `home` of its own: the desktop's database is one program's alone, and another one
    stands still for five seconds at its start, waiting for it. `more`: variables of its own."""
    env = {"TZ": zone, "KIT_SYSTEM_HELPER": HELPER or HELPERS[-1], "KIT_SYSTEM_TOOLS": STANDIN, "FAKE_SOUND": sound,
           "KIT_SYSTEM_IMAGE": image, "FLATPAK_SYSTEM_DIR": os.path.join(image, "flatpak"),
           "DBUS_SYSTEM_BUS_ADDRESS": system_bus or "unix:path=/nonexistent",
           **settings_env(image), **more}
    if home is not None:
        env["HOME"] = home
    if feed is not None:
        fcntl.fcntl(feed, fcntl.F_SETFD, 0)
        env["ROUGE_SHELL_FEED"] = str(feed)
    return App(bundle=BUNDLE, painter="shipped", n=n, cwd=PROGRAM, pass_fds=(feed,) if feed is not None else (), env=env)


def send(ours, *messages):
    ours.sendall("".join(json.dumps(m) + "\n" for m in messages).encode())


def sound_state():
    """A state folder for the stand-in sound server, following every write."""
    state = tempfile.mkdtemp(prefix="menubar-sound-")
    os.mkfifo(os.path.join(state, "control"))
    open(os.path.join(state, "follow"), "w").close()
    return state


def sound_control(state, line, timeout=5):
    """Has the stand-in server write `line` (a recorded change, or `volume V`, `mute 0|1`: as
    another app would set it), and waits until it has. False if no server read it."""
    done = os.path.join(state, "done")
    count = lambda: open(done).read().count("\n") if os.path.exists(done) else 0
    before, end = count(), time.time() + timeout
    while True:
        try:
            fd = os.open(os.path.join(state, "control"), os.O_WRONLY | os.O_NONBLOCK)
            break
        except OSError as e:
            if e.errno != errno.ENXIO or time.time() > end:
                return False
            time.sleep(0.05)
    with os.fdopen(fd, "w") as f:
        f.write(line + "\n")
    while time.time() < end:
        if count() > before:
            return True
        time.sleep(0.02)
    return False


def writes(state):
    """The stand-in tool's calls so far (`set-volume 29 0.938`)."""
    path = os.path.join(state, "wpctl.log")
    return open(path).read().splitlines() if os.path.exists(path) else []


class FakePower:
    """The power service (com.rougeos.Power) as far as the bar asks it, on the session's own socket for
    it: two lights, `level` and `there` (whether the computer has it), answered as the service does (a
    light that is not there answers 0; the display stays at 5% or above). `answer`, `refusal` and
    `delay` change the next answers. `calls` holds each call, `most_open` how many were under way at
    once, and `followers` how many follow its state."""

    def __init__(self):
        self.path = os.path.join(os.environ["XDG_RUNTIME_DIR"], "rouge-power", "power")
        self.level = {"display": 6000, "keyboard": 5000}
        self.there = {"display": True, "keyboard": True}
        self.answer = self.refusal = None
        self.delay = 0
        self.calls, self.open, self.most_open, self.followers = [], 0, 0, []
        self.lock = threading.Lock()
        self.server = None
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        if os.path.exists(self.path):
            raise RuntimeError("a power service's socket is there already, and is not this test's: " + self.path)

    def start(self):
        self.server = socket.socket(socket.AF_UNIX)
        self.server.bind(self.path)
        self.server.listen()
        threading.Thread(target=self.accept, args=(self.server,), daemon=True).start()

    def stop(self):
        if self.server is not None:
            self.server.shutdown(socket.SHUT_RDWR)
            self.server.close()
            self.server = None
            os.remove(self.path)

    def accept(self, server):
        while True:
            try:
                connection, _ = server.accept()
            except OSError:
                return
            threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def state(self):
        return {name: {"available": self.there[name], "effective_bps": self.level[name] if self.there[name] else 0}
                for name in self.level}

    def set(self, light, level):
        """A change no key made: told to whoever follows."""
        self.level[light] = level
        for follower in self.followers:
            follower.sendall(json.dumps({"parameters": self.state(), "continues": True}).encode() + b"\0")

    def serve(self, connection):
        text = b""
        while not text.endswith(b"\0"):
            got = connection.recv(4096)
            if not got:
                return
            text += got
        call = json.loads(text[:-1])
        method, asked = call["method"].rsplit(".", 1)[1], call.get("parameters", {})
        with self.lock:
            self.calls.append((method, asked))
        reply = lambda message: connection.sendall(json.dumps(message).encode() + b"\0")
        if method == "Subscribe":
            self.followers.append(connection)
            reply({"parameters": self.state(), "continues": True})
            return
        if method == "GetState":
            reply({"parameters": self.state()})
        else:
            with self.lock:
                self.open += 1
                self.most_open = max(self.most_open, self.open)
            time.sleep(self.delay)
            target = asked["target"]
            if self.there[target] and not self.refusal:
                floor = 500 if target == "display" else 0
                # SetBrightness names the level, StepBrightness how far from the one there is.
                level = asked["level_bps"] if "level_bps" in asked else self.level[target] + asked["delta_bps"]
                self.level[target] = max(floor, min(10000, level))
            answer = self.state()[target]["effective_bps"] if self.answer is None else self.answer
            with self.lock:
                self.open -= 1
            reply({"error": "com.rougeos.Power." + self.refusal, "parameters": {}} if self.refusal
                  else {"parameters": {"effective_bps": answer}})
        connection.close()


def plain(text):
    """Without the marks that keep a name's direction apart from the words around it."""
    return None if text is None else text.replace("\u2068", "").replace("\u2069", "")


def recording_checks(bar, uses, image):
    """The sign that the microphone is in use (T110)."""
    item, app_id = "menu-bar-recording", "org.example.Recorder"
    use = lambda word="microphone", state="open", app=app_id, name="": {
        "word": word, "state": state, "name": name, "since": 5, **({} if app is None else {"app": app})}
    entry(image, app_id, "Recorder", "Exec=true\nDBusActivatable=true\n")
    os.makedirs(os.path.join(image, "units"), exist_ok=True)
    open(os.path.join(image, "units", f"app-{app_id}.service"), "w").close()

    def said():
        found = []

        def walk(node):
            if node.get("role") == "status" and "microphone" in (node.get("label") or ""):
                found.append(plain(node["label"]))
            for child in node.get("children", []):
                walk(child)

        walk(bar.tree())
        return found

    def rows():
        """Each row of the menu as its words and its node, one for one: a row twice is to be seen twice."""
        menu, found = find(bar.tree(), "menu-bar-recording-menu"), []

        def walk(node):
            if node.get("role") == "menuitem":
                found.append((plain(node.get("label")), node))
            for child in node.get("children", []):
                walk(child)

        if menu is not None:
            walk(menu)
        return found

    def buttons():
        """Where each item of the status starts."""
        found = []

        def walk(node, within):
            within = within or (node.get("role") == "group" and node.get("label") == "Status")
            if within and node.get("role") == "button":
                found.append(node["bounds"][0])
            for child in node.get("children", []):
                walk(child, within)

        walk(bar.tree(), False)
        return found

    def has_orange():
        x, y, w, h = find(bar.tree(), item)["bounds"]
        _, _, px = pixels((int(x), int(y), int(w), int(h)))
        return sum(near(px[i:i + 3], (249, 115, 22), 40) for i in range(0, len(px), 3)) > 60

    def press():
        x, y, w, h = find(bar.tree(), item)["bounds"]
        pointer("move", int(x + w / 2), int(y + h / 2))
        time.sleep(0.2)
        pointer("click")
        end = time.monotonic() + 5
        while not rows() and time.monotonic() < end:
            time.sleep(0.1)
        return rows()

    # (Both bars follow it, each once: the service takes three at most.)
    check("menubar.recording-followed-once", len(uses.followers) == 2, {"connections of the two bars": len(uses.followers)})
    uses.tell([use(state="waiting"), use(state="refused"), use(word="camera")])
    time.sleep(1)
    quiet = label(bar, item), find(bar.tree(), "recording-dot") is not None
    check("menubar.recording-only-what-records", quiet == (None, False), {"item, dot": quiet})

    uses.tell([use(), use(), use(app=None, name="ffmpeg")])
    shown = label_once(bar, item, "Microphone in use")
    dot = find(bar.tree(), "recording-dot") is not None
    first = find(bar.tree(), item)
    others = buttons()
    check("menubar.recording-sign", shown == "Microphone in use" and has_orange() and dot and len(others) >= 2 and first["bounds"][0] == min(others),
          {"item": shown, "dot": dot, "at": first and first["bounds"], "the status items start at": others})
    spoken = said()
    check("menubar.recording-said", spoken == ["Recorder is using the microphone"], {"said": spoken})

    found = press()
    want = ["Recorder", "A program that calls itself ffmpeg"]
    words = [label for label, _ in found]
    check("menubar.recording-menu", words == want, {"rows": words})
    calls = os.path.join(image, "recorder-calls")
    with open(calls, "w") as heard:
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Application'"], stdout=heard)
    standin = subprocess.Popen(["dbus-test-tool", "echo", "--session", f"--name={app_id}"])
    try:
        time.sleep(0.5)
        if "Recorder" in words:
            bar.inspect.act(found[words.index("Recorder")][1]["id"], surface="menu-bar")
        end = time.time() + 10
        while "member=Activate" not in open(calls).read() and time.time() < end:
            time.sleep(0.1)
    finally:
        for process in (monitor, standin):
            process.kill()
            process.wait()
    asked = open(calls).read()
    check("menubar.recording-brings-the-app", "member=Activate" in asked and "/org/example/Recorder" in asked, {"asked": asked[-600:]})

    uses.tell(None)
    time.sleep(2)
    held = label(bar, item)
    gray = label_once(bar, item, "Microphone use not known", 10)
    check("menubar.recording-not-known", held == "Microphone in use" and gray == "Microphone use not known" and not has_orange()
          and find(bar.tree(), "recording-dot") is None and said() == [],
          {"after 2 s": held, "later": gray, "said": said()})
    words = [label for label, _ in press()]
    check("menubar.recording-not-known-says-why", words == ["Your computer cannot tell whether the microphone is in use"],
          {"rows": words})
    pointer("click")

    uses.tell([])
    # (Asked for again after a pause that has doubled by now.)
    gone = label_once(bar, item, None, 40)
    check("menubar.recording-over", gone is None, {"item": gone})

    # The service goes for good while a program records: the sign goes once it is found to be no service,
    # after the pause under way, 30 s at most.
    uses.tell([use()])
    before = label_once(bar, item, "Microphone in use", 40)
    uses.stop()
    without = label_once(bar, item, None, 45)
    check("menubar.recording-no-service", before == "Microphone in use" and without is None, {"before": before, "without it": without})


def step(target, sixteenths):
    """The call of `sixteenths` steps of a light."""
    return ("StepBrightness", {"target": target, "delta_bps": 625 * sixteenths})


def key(ours, name, repeat=False):
    send(ours, {"key": name, "repeat": repeat})


def label(app, id):
    """The label of the bar's node `id` (a text's words, an image's label), or None with no such node."""
    node = find(app.tree(), id)
    return None if node is None else node.get("label")


def label_once(app, id, want, timeout=5):
    """The label of node `id` once it is `want` (None: once there is no such node), or as it is
    after `timeout`."""
    end = time.time() + timeout
    got = label(app, id)
    while time.time() < end and got != want:
        time.sleep(0.1)
        got = label(app, id)
    return got


def clock_words(now, offset):
    """What the clock says at `now` (seconds since the epoch) in a zone `offset` minutes east of UTC."""
    t = time.gmtime(now // 60 * 60 + offset * 60)
    hour = t.tm_hour % 12 or 12
    return "%s %s %d  %d:%02d %s" % (WEEKDAYS[t.tm_wday], MONTHS[t.tm_mon - 1], t.tm_mday, hour, t.tm_min,
                                     "AM" if t.tm_hour < 12 else "PM")


def no_display_check():
    env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY", "ROUGE_SHELL_FEED")}
    starts = []
    for _ in range(5):
        p = subprocess.run([NODE, CLI, "start", "--app", PROGRAM, "--bundle", BUNDLE], env=env, capture_output=True, text=True, timeout=60)
        starts.append([p.returncode, p.stdout, [l for l in p.stderr.splitlines() if l.strip()]])
    check("menubar.no-display",
          all(code == 69 and out == "" and len(said) == 1 and said[0].startswith("kit: no shell surface: ") for code, out, said in starts),
          starts)


def full_height(bar, ours):
    """Every item of the bar takes a press on the screen's top row and on the bar's lowest one, and no point
    between two items of a row is none's (T2768)."""
    def items():
        found = []

        def walk(node):
            x, y, w, h = node.get("bounds") or (0, HEIGHT, 0, 0)
            if node.get("role") == "button" and y < HEIGHT and not str(node.get("id", "")).startswith(("bar-now-playing", "kit-popup")):
                found.append((x, y, w, h, str(node.get("id", ""))))
            for child in node.get("children", []):
                walk(child)

        walk(bar.tree())
        return sorted(found)

    found = items()
    short = [(id, y, h) for _, y, _, h, id in found if y > 0 or y + h < HEIGHT]
    # Items that stand by each other (a row's): the next one starts where this one ends. Farther than a shape's
    # own room is bar between two parts, which is nobody's.
    holes = [(a[4], b[4], round(b[0] - a[0] - a[2], 2)) for a, b in zip(found, found[1:]) if 0.01 < b[0] - a[0] - a[2] <= 8]

    def is_open(id):
        return "expanded" in ((find(bar.tree(), id) or {}).get("states") or [])

    def until(want):
        end = time.monotonic() + 5
        while not want() and time.monotonic() < end:
            time.sleep(0.05)
        return bool(want())

    def desktop_asked():
        asked, end = b"", time.monotonic() + 2
        while b'"desktop"' not in asked and time.monotonic() < end:
            if select.select([ours], [], [], 0.2)[0]:
                asked += ours.recv(4096)
        return b'"desktop"' in asked

    missed, spilled = [], []
    for x, _, w, _, id in found:
        for y in (0, HEIGHT - 1):
            pointer("move", int(x + w / 2), y)
            time.sleep(0.1)
            pointer("click")
            if id.startswith("menu-bar-desktop-"):
                if not desktop_asked():
                    missed.append((id, y))
                continue
            if not until(lambda: is_open(id)):
                missed.append((id, y))
                continue
            time.sleep(0.4)
            # What is lit is the shape alone (T2745): the bar between two of them, and over and under, stays black.
            # (A title and the system menu's mark have all of the bar between them and the next on that side.)
            left = [] if id.startswith(("menu-bar-system", "menu-bar-app-menu")) else [(int(x), HEIGHT // 2)]
            # (Rounded: words are parts of a point wide, and the clock's place and width can add up to a hair
            # past the screen's edge, as with an hour of two figures.)
            points = [*left, (math.ceil(round(x + w, 2)) - 1, HEIGHT // 2), (int(x + w / 2), 0), (int(x + w / 2), HEIGHT - 1)]
            colours = [colour_at(*point) for point in points]
            if not all(near(colour, (0, 0, 0), 8) for colour in colours):
                spilled.append((id, colours))
            # A second press there closes it.
            pointer("click")
            if not until(lambda: not is_open(id)):
                missed.append((id, y, "stayed open"))
    check("menubar.full-height", len(found) >= 6 and not short and not holes and not missed,
          {"items": [id for *_, id in found], "short": short, "holes": holes, "missed": missed,
           "the last one ends at": found and found[-1][0] + found[-1][2]})
    check("menubar.pressed-shapes-apart", not spilled, {"lit past the shape": spilled})


def corners(bar):
    """The first item and the last take a press as far as the screen's edges, corner pixels included,
    and no screen beside this one does (T2768). The pointer is moved by the compositor, so that a
    push into a corner ends where a person's would, at any scale."""
    def screen():
        return next(o for o in json.loads(sway("-t", "get_outputs", "-r")) if o["name"] == "HEADLESS-1")

    def told(*words):
        # (After "--": swaymsg takes a number below zero for an option of its own.)
        said = sway("--", *words)
        if '"success": false' in said:
            raise RuntimeError(f"sway refused {words}: {said.strip()}")

    def is_open(id):
        return "expanded" in ((find(bar.tree(), id) or {}).get("states") or [])

    def until(want):
        end = time.monotonic() + 5
        while not want() and time.monotonic() < end:
            time.sleep(0.05)
        return bool(want())

    def put(x, y, dx=0, dy=0):
        # (`cursor set` counts from the left end of all the screens together.)
        left = min(o["rect"]["x"] for o in json.loads(sway("-t", "get_outputs", "-r")) if o["active"])
        told("seat", "seat0", "cursor", "set", str(x - left), str(y))
        if dx or dy:
            told("seat", "seat0", "cursor", "move", str(dx), str(dy))
        time.sleep(0.2)

    def press():
        pointer("click")
        time.sleep(0.4)

    def ends():
        """How far the two items stay from the left edge and the right one."""
        first, last = (find(bar.tree(), f"menu-bar-{id}")["bounds"] for id in ("system", "clock"))
        return round(first[0]), round(screen()["rect"]["width"] - last[0] - last[2])

    first_scale = screen()["scale"]
    try:
        for scale in (1, 1.75, 2):
            told("output", "HEADLESS-1", "scale", str(scale))
            width = screen()["rect"]["width"]
            # The bar is laid out anew at the new width.
            until(lambda: ends() == (0, 0))
            at = ends()
            missed = []
            for name, id, move in (("top left", "menu-bar-system", (100, 10, -9999, -9999)),
                                   ("bottom left", "menu-bar-system", (100, HEIGHT - 1, -9999, 0)),
                                   ("top right", "menu-bar-clock", (width - 100, 10, 9999, -9999)),
                                   ("bottom right", "menu-bar-clock", (width - 100, HEIGHT - 1, 9999, 0))):
                put(*move)
                press()
                if not until(lambda: is_open(id)):
                    missed.append(name)
                    continue
                press()
                if not until(lambda: not is_open(id)):
                    missed.append(name + " stayed open")
            check(f"menubar.corners@{scale}", not missed, {"missed": missed, "items from the edges": at, "width": width})

        # A screen on each side in turn: the last column of the one on the left and the first of the one on
        # the right are not this bar's.
        told("output", "HEADLESS-1", "scale", str(first_scale))
        until(lambda: ends() == (0, 0))
        width = screen()["rect"]["width"]
        # (The bar's screen is held in its place: sway would move one with none as another is put beside it.)
        told("output", "HEADLESS-1", "pos", "0", "0")
        told("create_output")
        other = next(o["name"] for o in json.loads(sway("-t", "get_outputs", "-r")) if o["name"] != "HEADLESS-1")
        told("output", other, "resolution", "800x600", "scale", "1")
        for side, place, beyond, move, id in (("left", -800, -1, (0, 0), "menu-bar-system"),
                                              ("right", width, width, (width - 1, 0), "menu-bar-clock")):
            told("output", other, "pos", str(place), "0")
            time.sleep(0.5)
            put(beyond, 0)
            press()
            reached = is_open("menu-bar-system") or is_open("menu-bar-clock")
            put(*move)
            press()
            own = until(lambda: is_open(id))
            press()
            closed = until(lambda: not is_open(id))
            check(f"menubar.corner-beside-a-screen-on-the-{side}", not reached and own and closed,
                  {"the other screen reached an item": reached, "this screen's corner opened": own, "and closed": closed})
    finally:
        for o in json.loads(sway("-t", "get_outputs", "-r")):
            if o["name"] != "HEADLESS-1":
                told("output", o["name"], "unplug")
        told("output", "HEADLESS-1", "scale", str(first_scale))
        put(screen()["rect"]["width"] // 2, 200)
        until(lambda: ends() == (0, 0))


def row(numbers, shown):
    """The feed's word of these desktops."""
    return {"focus": None, "area": {"end": 0, "backs": 0}, "desktops": {"all": numbers, "inSight": shown}}


def fade_checks(bar, ours):
    """The desktops' dots fade in as they come and out as they go (T2756): the light of the last dot's
    place, read as the clock of the motions runs slowly, and the pictures of the way there for a
    person. Last of the checks: what follows a slowed clock is slow to come to rest."""
    def fade(numbers, name):
        """The most light in the dots' place, over some moments of the change to `numbers`."""
        send(ours, row(numbers, 1))
        lights = []
        for moment in range(8):
            _, _, px = pixels((place[0], 0, place[1], HEIGHT))
            lights.append(max(px))
            subprocess.run(["grim", "-g", f"{place[0] - 40},0 {place[1] + 80}x{HEIGHT}", os.path.join(results_folder(), f"desktop-dots-{name}-{moment}.png")], timeout=10, check=True)
            time.sleep(0.4)
        return lights

    send(ours, row([1, 7], 1))
    label_once(bar, "menu-bar-desktop-2", "Desktop 2")
    time.sleep(1)  # the row takes its place on a spring
    left, _, width, _ = find(bar.tree(), "menu-bar-desktops")["bounds"]
    place = (int(left), int(width))
    send(ours, row([1], 1))
    label_once(bar, "menu-bar-desktops", None)
    time.sleep(1)
    bar.inspect.call("motion_scale", scale=0.05, surface="menu-bar")
    coming = fade([1, 7], "come")
    time.sleep(4)
    going = fade([1], "go")
    time.sleep(4)
    bar.inspect.call("motion_scale", scale=None, surface="menu-bar")
    # The dot in sight is white, the others faint: between nothing and white, something on the way.
    between = lambda lights: any(40 < light < 215 for light in lights)
    check("menubar.desktops-fade", between(coming) and between(going) and coming[-1] > 215 and going[-1] < 40,
          {"the most light, coming": coming, "going": going})


def main():
    no_display_check()
    w = window()
    if FAKE_POWER is None:
        check("menubar.battery", False, {"error": "no stand-in power service: desktop/system's release build has it"})
        return
    upower = UPower()
    upower.start()
    sound, utc_sound = sound_state(), sound_state()
    image = image_folder(tempfile.mkdtemp(prefix="menubar-image-"))
    utc_home = tempfile.mkdtemp(prefix="menubar-home-")
    ours, theirs = socket.socketpair()
    send(ours, {"feed": 1}, {"focus": {"app_id": "com.rougeos.Tasks", "title": "Tasks"}})
    # There from the bar's start: a bar that followed the service would be seen to.
    lights = FakePower()
    lights.start()
    uses = FakeUses(os.environ["XDG_RUNTIME_DIR"])
    bar = start_bar(theirs.fileno(), ZONE, 11, upower.address, sound, image)
    theirs.close()
    utc = None
    try:
        bar.wait_sockets(30)
        surf = shown_surface(bar)
        ow, oh = output_size()
        black = colour_at(ow // 2, HEIGHT // 2)
        mark = ink(8, MARK_END)
        mark_label = label(bar, "menu-bar-system")
        check("menubar.shown", surf.get("label") == "menu-bar" and surf["bounds"][2:] == [ow, SURFACE]
              and near(black, (0, 0, 0), 8) and 8 <= span(mark) <= 20 and mark_label == "System menu",
              {"surface": surf, "output": [ow, oh], "middle_of_the_bar": black, "mark_columns": [mark[:1], mark[-1:]],
               "mark_label": mark_label})

        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        r = window_y_once_moved(w, HEIGHT)
        check("menubar.reserves-its-height", r["y"] == HEIGHT, {"window": r})

        # The keyboard: the window's field focused, keys typed; then a press on the bar's middle
        # (its spacer) and more keys. Every key must reach the field.
        sway("[pid=%d]" % w.p.pid, "focus")
        w.action("sh-field", "focus")
        time.sleep(0.3)
        typed("abc")
        pointer("move", ow // 2, HEIGHT // 2)
        pointer("click")
        time.sleep(0.3)
        typed("xyz")
        time.sleep(0.3)
        field = find(w.tree(), "sh-field").get("value") or ""
        check("menubar.never-takes-the-keyboard", "abc" in field and "xyz" in field, {"field": field})

        first = label_once(bar, "menu-bar-app-menu-name", "Tasks")
        send(ours, {"focus": {"app_id": "org.example.Other", "title": "Untitled"}})
        other = label_once(bar, "menu-bar-app-menu-name", "org.example.Other")
        send(ours, {"focus": None})
        none = label_once(bar, "menu-bar-app-menu-name", None)
        check("menubar.name-follows-the-feed", first == "Tasks" and other == "org.example.Other" and none is None,
              {"com.rougeos.Tasks": first, "org.example.Other": other, "no focus": none})

        # Every app the image ships shows the name it declares, Files first: none its id (T613).
        named = {}
        for folder in SHIPPED:
            with open(os.path.join(folder, "package.json")) as f:
                declared = json.load(f)["kit"]
            send(ours, {"focus": {"app_id": declared["id"], "title": ""}})
            named[declared["id"]] = [declared["name"], label_once(bar, "menu-bar-app-menu-name", declared["name"])]
        check("menubar.names-our-apps", named["com.rougeos.Files"][0] == "Files" and all(want == got for want, got in named.values()),
              {"wanted, shown": named})
        # An app of another maker: by its desktop entry, there from the start or installed since.
        send(ours, {"focus": {"app_id": "org.example.Editor", "title": ""}})
        editor = label_once(bar, "menu-bar-app-menu-name", "Editor")
        send(ours, {"focus": {"app_id": "org.example.Later", "title": ""}})
        before = label_once(bar, "menu-bar-app-menu-name", "org.example.Later")
        entry(image, "org.example.Later", "Installed Since")
        after = label_once(bar, "menu-bar-app-menu-name", "Installed Since")
        check("menubar.names-installed-apps", (editor, before, after) == ("Editor", "org.example.Later", "Installed Since"),
              {"an entry there": editor, "none yet": before, "installed since": after})
        send(ours, {"focus": None})
        label_once(bar, "menu-bar-app-menu-name", None)

        # The desktops.
        send(ours, row([1, 7], 1))
        label_once(bar, "menu-bar-desktop-2", "Desktop 2")
        send(ours, row([1], 1))
        # (The row is there while it fades out.)
        label_once(bar, "menu-bar-desktops", None)
        alone = find(bar.tree(), "menu-bar-desktops")
        send(ours, row([1, 7, 9], 7))
        third = label_once(bar, "menu-bar-desktop-3", "Desktop 3")
        chosen = ["selected" in (find(bar.tree(), f"menu-bar-desktop-{n}").get("states") or []) for n in (1, 2, 3)]
        time.sleep(1)  # the dots take their places on a spring
        at = find(bar.tree(), "menu-bar-desktop-3")["bounds"]  # the bar is at the screen's corner
        x0, y0 = at[0] + at[2] / 2, at[1] + at[3] / 2
        pointer("move", int(x0), int(y0))
        time.sleep(0.2)
        pointer("click")
        asked, end = b"", time.monotonic() + 5
        while b'"desktop"' not in asked and time.monotonic() < end:
            if select.select([ours], [], [], 0.2)[0]:
                asked += ours.recv(4096)
        said = [line for line in asked.decode().split("\n") if '"desktop"' in line]
        check("menubar.desktops", not alone and third == "Desktop 3" and chosen == [False, True, False] and said == ['{"desktop":9}'],
              {"with one": bool(alone), "the third of three": third, "shown": chosen, "pressed": said})
        # A press anywhere over the bar's height is an item's (T2768), with all of them there.
        send(ours, {"focus": {"app_id": "com.rougeos.Tasks", "title": "Tasks"}})
        label_once(bar, "menu-bar-app-menu-name", "Tasks")
        full_height(bar, ours)
        corners(bar)
        send(ours, {"focus": None})
        label_once(bar, "menu-bar-app-menu-name", None)
        # The Control Center's surface goes with the area. A tree read just then still names it, and fails.
        send(ours, {"focus": None, "area": None, "desktops": None})
        end = time.monotonic() + 5
        while time.monotonic() < end:
            try:
                left = bar.tree()
                if find(left, "column") is None and find(left, "menu-bar-desktops") is None:
                    break
            except InspectError:
                pass
            time.sleep(0.1)

        # The system menu (T2200): a row is there only where it works, and Lock Screen is one
        # order on the feed.
        def rows(want=None):
            found, end = {}, time.monotonic() + 5
            while time.monotonic() < end:
                menu = find(bar.tree(), "menu-bar-system-menu")
                found = items(menu) if menu is not None else {}
                if found and (want is None or list(found) == want):
                    break
                time.sleep(0.1)
            return list(found)

        def items(node, out=None):
            out = {} if out is None else out
            if node.get("role") == "menuitem":
                out[node.get("label")] = node
            for child in node.get("children", []):
                items(child, out)
            return out

        send(ours, {"focus": None})
        at = find(bar.tree(), "menu-bar-system")["bounds"]  # the bar is at the screen's corner
        pointer("move", int(at[0] + at[2] / 2), int(at[1] + at[3] / 2))
        pointer("click")
        unlockable = rows()
        # The menu stays open: its rows follow what the compositor says.
        send(ours, {"focus": None, "canLock": True})
        lockable = rows(["Sleep", "Lock Screen"])
        check("menubar.system-menu-rows", unlockable == ["Sleep"] and lockable == ["Sleep", "Lock Screen"],
              {"with no lock": unlockable, "with one": lockable})
        asked, end = b"", time.monotonic() + 5
        if "Lock Screen" in lockable:
            bar.inspect.act(items(find(bar.tree(), "menu-bar-system-menu"))["Lock Screen"]["id"], surface="menu-bar")
            while b'"lock"' not in asked and time.monotonic() < end:
                if select.select([ours], [], [], 0.2)[0]:
                    asked += ours.recv(4096)
        said = [line for line in asked.decode().split("\n") if '"lock"' in line]
        check("menubar.system-menu-locks", said == ['{"lock":"now"}'], {"said": said})
        send(ours, {"focus": None})

        # Game mode's sign (T1961).
        def game(on, stopped):
            return {"focus": None, "awake": [], "game": {"id": "org.example.Editor", "on": on, "stopped": stopped}}

        def game_rows():
            found = []

            def walk(node):
                if (node.get("role") or "").startswith("menuitem"):
                    found.append((node.get("label"), "checked" in (node.get("states") or []), node["id"]))
                for child in node.get("children", []):
                    walk(child)

            walk(find(bar.tree(), "menu-bar-game-menu") or {})
            return found

        def game_row_once(want, timeout=5):
            end = time.monotonic() + timeout
            while [r[:2] for r in game_rows()] != want and time.monotonic() < end:
                time.sleep(0.1)
            return [r[:2] for r in game_rows()]

        send(ours, {"focus": None, "awake": []})
        time.sleep(0.3)
        without = label(bar, "menu-bar-game")
        send(ours, game(True, False))
        shown = label_once(bar, "menu-bar-game", "Game Mode is on")
        at = find(bar.tree(), "menu-bar-game")["bounds"]  # the bar is at the screen's corner
        pointer("move", int(at[0] + at[2] / 2), int(at[1] + at[3] / 2))
        pointer("click")
        rows_on = game_row_once([("Editor", True)])
        asked, end = b"", time.monotonic() + 5
        if rows_on:
            bar.inspect.act(game_rows()[0][2], surface="menu-bar")
            while b'"game"' not in asked and time.monotonic() < end:
                if select.select([ours], [], [], 0.2)[0]:
                    asked += ours.recv(4096)
        said = [line for line in asked.decode().split("\n") if '"game"' in line]
        held = label(bar, "menu-bar-game")
        send(ours, game(False, True))
        off = label_once(bar, "menu-bar-game", "Game Mode is off")
        pointer("click")
        rows_off = game_row_once([("Editor", False)])
        send(ours, {"focus": None, "awake": []})
        over = label_once(bar, "menu-bar-game", None)
        check("menubar.game-mode", (without, shown, held, off, over) == (None, "Game Mode is on", "Game Mode is on", "Game Mode is off", None)
              and rows_on == [("Editor", True)] and rows_off == [("Editor", False)] and said == ['{"game":"stop","id":"org.example.Editor"}'],
              {"no game": without, "on": shown, "its row": rows_on, "pressed": said, "before it is told": held, "turned off": off, "its row then": rows_off, "quit": over})
        send(ours, {"focus": None})

        # Only the bar takes the pointer: the window's button is under the surface's clear part.
        n = lambda text: int((text or "pressed -1").split()[-1])
        x0, y0 = centre(w, "sh-press")
        before = label(w, "sh-press")
        pointer("move", int(x0), int(y0) + 1)
        pointer("move", int(x0), int(y0))
        time.sleep(0.3)
        pointer("click")
        time.sleep(0.5)
        after = label(w, "sh-press")
        check("menubar.passes-presses-under-the-bar", HEIGHT < y0 < SURFACE and n(after) == n(before) + 1,
              {"at": [x0, y0], "before": before, "after": after})

        # Caps Lock. A point inside the pill at rest, past its words: its black, or the window's.
        px, py = ow // 2 + PILL_W // 2 - 20, PILL_Y + PILL_H // 2
        send(ours, {"capsLock": False})
        time.sleep(0.8)
        at_start = label(bar, "bar-overlay-change")
        # Two lines. menubar.caps-lock-pill: the pill is drawn (black at its point within 6 s of the
        # change, its words in the tree, gone once the key is off). menubar.caps-lock-pill.on-time:
        # black within 1.5 s, timed from the feed line, the screen read on its own while a thread
        # reads the words (a read of the tree can take 0.6 s; T555, remote job
        # 20261222-202958-4243: 0.21 to 0.77 s, twenty fresh bars at 2 and 4 CPUs).
        # The second is KNOWN until T577 lands: the graphics driver compiles the blur's pipeline at
        # its first use, about 0.7 s of one core on the remote machine and more on a hosted runner,
        # and a hosted runner's shader cache is empty at every run (T577, remote jobs
        # 20261222-211649-d81e and 20261222-212418-63e2). The cache's key follows the set of CPUs a
        # process may use, so a machine whose cache was filled under another set misses it too.
        sent = time.time()
        words = {}

        def watch_words():
            while time.time() - sent < 3 and "at" not in words:
                if label(bar, "bar-overlay-change") == "Caps Lock on":
                    words["at"] = round(time.time() - sent, 2)
                else:
                    time.sleep(0.05)
        reader = threading.Thread(target=watch_words, daemon=True)
        reader.start()
        send(ours, {"capsLock": True})
        out, black_at = None, None
        while time.time() - sent < 6:
            out = colour_at(px, py)
            if near(out, (0, 0, 0), 8):
                black_at = round(time.time() - sent, 2)
                break
            time.sleep(0.05)
        reader.join(4)
        on_time = black_at is not None and black_at <= 1.5
        # When late or never: what the bar says it drew, and whether it still draws.
        late = None
        if not on_time:
            late = {}
            for what, call in (("frames", lambda: bar.inspect.frames()),
                               ("drawn", lambda: bar.inspect.drawn("bar-overlay", surface="menu-bar")),
                               ("frames_later", lambda: (time.sleep(0.5), bar.inspect.frames())[1])):
                try:
                    late[what] = call()
                except Exception as e:
                    late[what] = "error: %s" % str(e)[:120]
        send(ours, {"capsLock": False})
        off = label_once(bar, "bar-overlay-change", "Caps Lock off", 3)
        gone = label_once(bar, "bar-overlay-change", None, 5)
        time.sleep(0.6)
        after = colour_at(px, py)
        seen = {"at_start": at_start, "black_at_s": black_at, "pill": out, "words_at_s": words.get("at"), "at": [px, py],
                "off": off, "then": gone, "there_after": after, "late": late}
        check("menubar.caps-lock-pill",
              at_start is None and black_at is not None and words.get("at") is not None and off == "Caps Lock off"
              and gone is None and not near(after, (0, 0, 0), 40), seen)
        if on_time:
            print(f"FIXED menubar.caps-lock-pill.on-time: black {black_at} s after the change; remove its known mark (T577)", flush=True)
        else:
            print(f"KNOWN menubar.caps-lock-pill.on-time: T577, black {black_at} s after the change, not within 1.5 s "
                  "(the driver compiles the blur's pipeline at its first use, with an empty shader cache)", flush=True)

        if HELPER is None:
            check("menubar.system-helper", False,
                  {"error": "no system helper, so the volume's checks did not run: none at " + ", ".join(HELPERS)
                            + ", and no cargo to build one (the build job puts it beside the native module)"})
        else:
            volume_checks(bar, ours, sound, lights)

        # A second bar in UTC, which the compositor puts under the first; both clocks read in the
        # same minute, away from a minute's turn. The words are compared space for space as words:
        # how the tree gives the two spaces before the time is not what is checked.
        utc = start_bar(None, "UTC", 12, None, utc_sound, image, home=utc_home)
        utc.wait_sockets(30)
        shown_surface(utc)
        time.sleep(1.0)
        while not 3 <= time.time() % 60 <= 50:
            time.sleep(0.5)
        now = time.time()
        said = {"ours": label(bar, "menu-bar-clock"), "utc": label(utc, "menu-bar-clock")}
        want = {"ours": clock_words(now, ZONE_OFFSET), "utc": clock_words(now, 0)}
        words = lambda text: None if text is None else text.split()
        check("menubar.clock-follows-the-zone", all(words(said[k]) == words(want[k]) for k in want),
              {"said": said, "want": want})

        battery_checks(bar, utc, upower, image)
        recording_checks(bar, uses, image)
        fade_checks(bar, ours)
        utc.stop()
        utc = None
        wake_checks(utc_sound, image)
    except Exception as e:
        check("menubar.run", False, {"error": str(e)[:800], "at": traceback.format_exc()[-1500:]})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        bar.stop()
        if utc is not None:
            utc.stop()
        ours.close()
        lights.stop()
        uses.stop()
        upower.close()
        if failures:
            log_tail(bar)
        w.stop()
        shutil.rmtree(sound, ignore_errors=True)
        shutil.rmtree(utc_sound, ignore_errors=True)
        shutil.rmtree(image, ignore_errors=True)
        shutil.rmtree(utc_home, ignore_errors=True)
    return len(failures)


def volume_checks(bar, ours, sound, lights):
    """The volume's overlay, after Caps Lock's has gone. The stand-in server starts at full, not
    muted; the helper's tool is the stand-in wpctl, a Python start a write (some 30 to 60 ms, where
    the real tool takes 4 to 6)."""
    at_start = label(bar, "bar-overlay-change")
    started = writes(sound)

    # Down a step, up a step, up at full (no write, the pill kept).
    key(ours, "volumeDown")
    down = label_once(bar, "bar-overlay-change", "Volume, 94%")
    key(ours, "volumeUp")
    up = label_once(bar, "bar-overlay-change", "Volume, 100%")
    before = len(writes(sound))
    key(ours, "volumeUp")
    time.sleep(0.6)
    at_full = label(bar, "bar-overlay-change")
    check("menubar.volume-keys",
          at_start is None and started == [] and down == "Volume, 94%" and up == "Volume, 100%" and at_full == "Volume, 100%"
          and len(writes(sound)) == before,
          {"at_start": at_start, "writes_at_start": started, "down": down, "up": up, "up_at_full": at_full,
           "writes": writes(sound)})

    # Mute, then down while muted: unmuted, a step down.
    key(ours, "mute")
    muted = label_once(bar, "bar-overlay-change", "Volume, muted")
    muted_write = writes(sound)[-1:]
    key(ours, "volumeDown")
    unmuted = label_once(bar, "bar-overlay-change", "Volume, 94%")
    check("menubar.volume-mute",
          muted == "Volume, muted" and muted_write == ["set-mute 29 1"] and unmuted == "Volume, 94%"
          and "set-mute 29 0" in writes(sound)[-2:],
          {"muted": muted, "muted_write": muted_write, "then_down": unmuted, "writes": writes(sound)[-3:]})

    # A held key: a press and six repeats, 40 ms apart (a keyboard's 25 a second), seven steps down.
    # The words are read all along, until they say the end or for 3 s (the pill goes 1.5 s after
    # the last step); they never go back up. First with each write ending before the next repeat
    # (the stand-in tool's start, 30 to 60 ms, is near a repeat's spacing): every step is written,
    # from 94% (15 steps) to 50%. Then with a tool that takes half a second a write: a step waiting
    # behind it is replaced by the next (the family answers "superseded"), so only the first and the
    # last are written, from 50% to 6% (1 step), and the words go from one to the other.
    def held_key(end_words):
        before = len(writes(sound))
        seen = []
        pressed = time.time()

        def read_words():
            while time.time() - pressed < 3 and (not seen or seen[-1][1] != end_words):
                got = label(bar, "bar-overlay-change")
                if got and (not seen or seen[-1][1] != got):
                    seen.append((round(time.time() - pressed, 2), got))
                time.sleep(0.02)
        reader = threading.Thread(target=read_words, daemon=True)
        reader.start()
        for i in range(7):
            key(ours, "volumeDown", repeat=i > 0)
            time.sleep(0.04)
        reader.join(4)
        percents = [int(w.split()[-1].rstrip("%")) for _, w in seen if w.endswith("%")]
        return (seen[-1][1] if seen else None), percents == sorted(percents, reverse=True), seen, writes(sound)[before:]

    held, is_down_only, seen, held_writes = held_key("Volume, 50%")
    check("menubar.volume-held-key",
          held == "Volume, 50%" and is_down_only and held_writes[-1:] == ["set-volume 29 " + figure(8 / 16)],
          {"end": held, "words_seen_s": seen, "writes": held_writes})
    open(os.path.join(sound, "slow"), "w").close()
    held, is_down_only, seen, held_writes = held_key("Volume, 6%")
    os.remove(os.path.join(sound, "slow"))
    check("menubar.volume-held-key-slow-writes",
          held == "Volume, 6%" and is_down_only and held_writes == ["set-volume 29 " + figure(7 / 16), "set-volume 29 " + figure(1 / 16)],
          {"end": held, "words_seen_s": seen, "writes": held_writes})

    # The pill goes 1.5 s after the last of a key's changes.
    key(ours, "volumeUp")
    key(ours, "volumeUp")
    up = label_once(bar, "bar-overlay-change", "Volume, 19%")
    changed = time.time()
    gone = label_once(bar, "bar-overlay-change", None, 5)
    gone_after = round(time.time() - changed, 2)
    check("menubar.volume-goes", up == "Volume, 19%" and gone is None and 1.3 <= gone_after <= 4,
          {"shown": up, "then": gone, "gone_after_s": gone_after})

    # By no key (a slider on screen, another app): the mute on and off, then a quarter. No pill. That
    # the bar read the quarter is seen by the next key, which steps from it (levels-behind-the-lock).
    seen = []
    told = []
    for line in ("mute 1", "mute 0", "volume " + figure(0.25)):
        told.append(bool(sound_control(sound, line)))
        until = time.time() + 1
        while time.time() < until:
            seen.append(label(bar, "bar-overlay-change"))
            time.sleep(0.03)
    check("menubar.volume-by-no-key-shows-nothing", all(told) and seen != [] and not any(seen),
          {"told": told, "looks": len(seen), "shown": sorted({s for s in seen if s})})

    light_checks(bar, ours, sound, lights)
    locked_checks(bar, ours)

    # No service (the session manager gone: no default output): a key shows and writes nothing;
    # its return is where the bar starts again, and shows nothing.
    before = len(writes(sound))
    gone_told = sound_control(sound, "wireplumber-gone")
    time.sleep(0.5)
    key(ours, "volumeUp")
    time.sleep(1.0)
    without = label(bar, "bar-overlay-change")
    back_told = sound_control(sound, "wireplumber-back")
    time.sleep(1.0)
    back = label(bar, "bar-overlay-change")
    check("menubar.volume-no-service",
          gone_told and back_told and without is None and back is None and len(writes(sound)) == before,
          {"told": [gone_told, back_told], "key_without_service": without, "service_back": back,
           "writes": writes(sound)[before:]})


def wake_checks(sound, image):
    """The clock when the computer woke (T1866), of a bar by itself. The check sets that bar's clock on, and
    its timers know nothing of it: what a sleep does."""
    work = tempfile.mkdtemp(prefix="menubar-wake-")
    file = os.path.join(work, "set-on")
    ms = 0

    def at():
        """The time of day, as the bar has it."""
        return time.time() + ms / 1000

    def sleeps(minutes, second=None):
        """The clock goes on by so many minutes, and to `second` of that minute."""
        nonlocal ms
        ms += minutes * 60_000 + (0 if second is None else round((second - at() % 60) * 1000))
        with open(file + ".new", "w") as f:
            f.write(str(ms))
        os.rename(file + ".new", file)

    def told(wakes):
        send(ours, {"focus": None, "area": {"end": 0, "backs": 0}, "locked": False, "wakes": wakes})

    def shown():
        # (Where the clock opens the column that is its name, and the time is its description.)
        clock = find(bar.tree(), "menu-bar-clock") or {}
        return (clock.get("description") or clock.get("label") or "").split()

    def shows_soon(timeout):
        """How long it took until the bar says the minute that it is, or None."""
        start = time.monotonic()
        while time.monotonic() - start < timeout:
            if shown() == clock_words(at(), 0).split():
                return round(time.monotonic() - start, 2)
            time.sleep(0.02)
        return None

    os.mkdir(os.path.join(work, "home"))
    sleeps(0, second=10)
    ours, theirs = socket.socketpair()
    send(ours, {"feed": 1})
    bar = start_bar(theirs.fileno(), "UTC", 13, None, sound, image, home=os.path.join(work, "home"),
                    more={"NODE_OPTIONS": "--require=" + CLOCK_SET_ON, "CLOCK_SET_ON": file})
    theirs.close()
    try:
        bar.wait_sockets(30)
        shown_surface(bar)
        first = shows_soon(5)

        # The first count is no wake: a minute that has gone by is not looked for.
        sleeps(3, second=10)
        told(4)
        time.sleep(0.7)
        still = shown()
        check("menubar.clock-the-first-count-is-no-wake", first is not None and still == clock_words(at() - 180, 0).split(),
              {"right at its start after": first, "says": still, "it is": clock_words(at(), 0)})

        # A wake 3 s before a minute's turn, while the bar's timer has some 50 s left.
        sleeps(0, second=57)
        told(5)
        woke, turns = shows_soon(2), 60 - at() % 60
        time.sleep(max(0, turns))
        late = shows_soon(3)
        check("menubar.clock-is-right-at-a-wake", woke is not None and woke < 1, {"after": woke})
        check("menubar.clock-the-minute-after-a-wake-is-on-time", late is not None and late < 1, {"after its start": late})

        sleeps(5, second=20)
        told(6)
        time.sleep(0.2)
        sleeps(7, second=20)
        told(7)
        twice = shows_soon(2)
        check("menubar.clock-two-wakes-within-a-second", twice is not None and twice < 1, {"after": twice, "says": shown()})

        # At rest it draws nothing, and at a wake in the same minute neither.
        time.sleep(1)
        counts = [bar.inspect.frames()]
        for wakes in (None, 8):
            if wakes is not None:
                told(wakes)
            time.sleep(1)
            counts.append(bar.inspect.frames())
        check("menubar.clock-a-wake-in-the-same-minute-draws-nothing", counts[0] == counts[1] == counts[2] and shown() == clock_words(at(), 0).split(),
              {"frames before, a second on, and a second after the wake": counts})

        # The minutes that differ most in width: none, one and two of them are the narrow 1.
        def at_the_end():
            """Each item of the bar's end and where it is; and every time of day in the bar, as it is told."""
            placed, times = {}, []

            def walk(node, within):
                within = within or (node.get("role") == "group" and node.get("label") == "Status")
                if within and node.get("role") == "button":
                    placed[node["id"]] = node["bounds"]
                for text in (node.get("label"), node.get("description"), node.get("value")):
                    times.extend(re.findall(r"\d+:\d\d", str(text or "")))
                for child in node.get("children", []):
                    walk(child, within)

            walk(bar.tree(), False)
            return placed, times

        rows = {}
        for wakes, minute in enumerate((9, 10, 11, 12), 9):
            sleeps((16 * 60 + minute - int(at() // 60)) % (24 * 60), second=20)
            told(wakes)
            rows[f"4:{minute:02d}"] = (shows_soon(2) is not None, *at_the_end())
        first = rows["4:09"][1]
        check("menubar.clock-the-minute-moves-nothing",
              len(first) >= 2 and "menu-bar-clock" in first and all(is_shown and placed == first for is_shown, placed, _ in rows.values()),
              {when: placed for when, (_, placed, _) in rows.items()})
        check("menubar.clock-tells-one-time", all(set(times) == {when} for when, (_, _, times) in rows.items()),
              {when: times for when, (_, _, times) in rows.items()})
    finally:
        bar.stop()
        ours.close()
        if failures:
            log_tail(bar)
        shutil.rmtree(work, ignore_errors=True)


def battery_checks(bar, utc, upower, image):
    """The battery's item and menu over the stand-in power service."""
    # A menu's trigger has the menu's id.
    item = "menu-bar-battery"

    def rows():
        tree = bar.tree()
        found = {row: find(tree, "menu-bar-battery-menu-" + row) for row in ("charge", "source", "time", "settings")}
        return {row: (node.get("label"), node.get("description")) for row, node in found.items() if node is not None}

    def rows_once(want, timeout=5):
        end = time.time() + timeout
        got = rows()
        while time.time() < end and got != want:
            time.sleep(0.1)
            got = rows()
        return got

    def menu(charge, source, status=None, **more):
        said = {"charge": ("Battery", charge), "source": (source, None), **more}
        if status is not None:
            said["time"] = (status, None)
        return said

    on_battery, adapter = "Power Source: Battery", "Power Source: Power Adapter"
    said = label_once(bar, item, "Battery 57%")
    check("menubar.battery", said == "Battery 57%", {"item": said})

    def case(name, change, label_want, want):
        if change:
            upower.tell(**change)
        got = rows_once(want)
        said = label_once(bar, item, label_want)
        check("menubar." + name, got == want and said == label_want, {"item": said, "rows": got})

    # The bar is a layer at the screen's corner, with no window that the session knows of.
    x, y, w, h = find(bar.tree(), item)["bounds"]
    pointer("move", int(x + w / 2), int(y + h / 2))
    time.sleep(0.2)
    pointer("click")
    case("battery-menu", None, "Battery 57%", menu("57%", on_battery, "About 1 h 30 min Left"))
    case("battery-charging", {"State": 1, "Percentage": 58, "TimeToEmpty": 0, "TimeToFull": 7200},
         "Battery 58%, charging", menu("58%", adapter, "2 h Until Full"))
    case("battery-full", {"State": 4, "Percentage": 100, "TimeToFull": 0},
         "Battery 100%, on power", menu("100%", adapter, "Fully Charged"))
    case("battery-no-estimate", {"State": 2, "Percentage": 57}, "Battery 57%", menu("57%", on_battery))

    # Settings, installed while the menu is open: the row comes. A press asks it for its battery's page.
    want = menu("57%", on_battery, settings=("Battery Settings…", None))
    with settings_stand_in(image) as heard:
        got = rows_once(want)
        if "settings" in got:
            bar.inspect.act(find(bar.tree(), "menu-bar-battery-menu-settings")["id"], surface="menu-bar")
        end = time.time() + 10
        while not heard() and time.time() < end:
            time.sleep(0.1)
        asked = heard()
    closed = rows_once({})
    check("menubar.battery-settings", got == want and asked == ["rouge-settings:battery"] and closed == {},
          {"rows": got, "asked": asked, "after": closed})

    upower.stop()
    gone = label_once(bar, item, None)
    upower.start()
    back = label_once(bar, item, "Battery 57%")
    check("menubar.battery-service-goes-and-comes-back", gone is None and back == "Battery 57%",
          {"without it": gone, "with it again": back})

    upower.tell(IsPresent=False)
    gone = label_once(bar, item, None)
    # And the second bar, which has no power service at all.
    check("menubar.no-battery", gone is None and label(utc, item) is None and find(utc.tree(), "menu-bar-clock") is not None,
          {"none, the service says": gone, "no service": label(utc, item)})


def light_checks(bar, ours, sound, power):
    """The brightness keys, over the stand-in power service."""
    pill = lambda want: label_once(bar, "bar-overlay-change", want)
    said = lambda: open(bar.err_path, errors="replace").read().count("[menu-bar] the power service")

    def gone():
        return label_once(bar, "bar-overlay-change", None, 5)

    def nothing_shows(name):
        """A key, and a second later what the bar shows (nothing, if all is well)."""
        key(ours, name)
        time.sleep(1.0)
        return label(bar, "bar-overlay-change")

    gone()
    sound_writes = len(writes(sound))
    shown = []
    for name, want in (("brightnessUp", "Brightness, 66%"), ("brightnessDown", "Brightness, 60%"),
                       ("keyboardLightUp", "Keyboard light, 56%"), ("keyboardLightDown", "Keyboard light, 50%")):
        key(ours, name)
        shown.append([name, want, pill(want)])
    calls = list(power.calls)
    check("menubar.brightness-keys",
          all(want == got for _, want, got in shown) and len(writes(sound)) == sound_writes
          and calls == [step("display", 1), step("display", -1), step("keyboard", 1), step("keyboard", -1)],
          {"shown": shown, "calls": calls, "sound_writes": writes(sound)[sound_writes:]})

    # A level no sum of the bar's own gives: the pill says what was answered.
    power.answer = 1234
    key(ours, "brightnessUp")
    odd = pill("Brightness, 12%")
    power.answer = None
    check("menubar.brightness-shows-the-answer", odd == "Brightness, 12%", {"shown": odd})

    ends = []
    for light, level, name, want in (("display", 10000, "brightnessUp", "Brightness, 100%"),
                                     ("display", 500, "brightnessDown", "Brightness, 5%"),
                                     ("keyboard", 0, "keyboardLightDown", "Keyboard light, 0%")):
        gone()
        power.level[light] = level
        key(ours, name)
        ends.append([name, want, pill(want)])
    check("menubar.brightness-end-of-range", all(want == got for _, want, got in ends), {"shown": ends})

    # A held key: a press and six repeats, 40 ms apart, each answer a quarter of a second late.
    gone()
    power.level["display"], power.delay, power.most_open = 10000, 0.25, 0
    before = len(power.calls)
    seen = []
    for i in range(7):
        key(ours, "brightnessDown", repeat=i > 0)
        time.sleep(0.04)
    end = time.time() + 3
    while time.time() < end and seen[-1:] != ["Brightness, 56%"]:
        got = label(bar, "bar-overlay-change")
        if got and seen[-1:] != [got]:
            seen.append(got)
        time.sleep(0.02)
    time.sleep(0.6)
    power.delay = 0
    held = power.calls[before:]
    percents = [int(w.split()[-1].rstrip("%")) for w in seen]
    check("menubar.brightness-held-key",
          power.most_open == 1 and 1 < len(held) < 7 and held[0] == step("display", -1)
          and sum(asked.get("delta_bps", 0) for _, asked in held) == -7 * 625 and power.level["display"] == 5625
          and label(bar, "bar-overlay-change") in ("Brightness, 56%", None) and seen[-1:] == ["Brightness, 56%"]
          and percents == sorted(percents, reverse=True),
          {"calls": held, "most_at_once": power.most_open, "words_seen": seen})

    gone()
    power.stop()
    without = [nothing_shows("brightnessUp"), nothing_shows("keyboardLightUp")]
    power.start()
    key(ours, "brightnessUp")
    back = pill("Brightness, 63%")
    check("menubar.brightness-no-service", without == [None, None] and back == "Brightness, 63%" and said() == 1,
          {"without": without, "the service back": back, "log_lines": said()})

    gone()
    power.refusal, before = "NotAllowed", len(power.calls)
    refused = [nothing_shows("brightnessUp"), nothing_shows("brightnessUp")]
    asked = power.calls[before:]
    power.refusal = None
    key(ours, "brightnessDown")
    power_back = pill("Brightness, 56%")
    check("menubar.brightness-refused",
          refused == [None, None] and asked == [step("display", 1)] * 2 and power_back == "Brightness, 56%" and said() == 1,
          {"refused": refused, "calls": asked, "then": power_back, "log_lines": said()})

    gone()
    power.there["keyboard"], before = False, len(power.calls)
    absent = [nothing_shows("keyboardLightUp"), nothing_shows("keyboardLightDown")]
    asked = [method for method, _ in power.calls[before:]]
    key(ours, "brightnessDown")
    other_light = pill("Brightness, 50%")
    check("menubar.brightness-no-such-light",
          absent == [None, None] and asked == ["StepBrightness", "GetState"] * 2 and other_light == "Brightness, 50%",
          {"shown": absent, "calls": asked, "the display's": other_light})

    # Automatic brightness, Settings: no key, no pill.
    gone()
    power.set("display", 2000)
    time.sleep(1.0)
    elsewhere = label(bar, "bar-overlay-change")
    methods = sorted({method for method, _ in power.calls})
    check("menubar.brightness-changed-elsewhere",
          elsewhere is None and methods == ["GetState", "StepBrightness"] and power.followers == [],
          {"shown": elsewhere, "methods": methods, "followers": len(power.followers)})

    # The volume and then the brightness: one pill, its content another.
    key(ours, "mute")
    muted = pill("Volume, muted")
    key(ours, "brightnessUp")
    then = pill("Brightness, 26%")
    time.sleep(0.5)
    pills = ids(bar.tree(), "bar-overlay").count("bar-overlay-change")
    check("menubar.volume-then-brightness", muted == "Volume, muted" and then == "Brightness, 26%" and pills == 1,
          {"volume": muted, "then": then, "pills": pills})
    key(ours, "mute")
    gone()


def locked_checks(bar, ours):
    """The keys behind the lock, where the compositor asks how a level stands then."""
    heard = b""

    def is_it(lines, last):
        # (The sound server is written three decimals.)
        return last is not None and lines != [] and abs(lines[-1]["at"] - last["at"]) <= 10 and {**lines[-1], "at": last["at"]} == last

    def said(last, timeout=5):
        """The levels said by the time `last` is."""
        nonlocal heard
        lines, end = [], time.monotonic() + timeout
        while time.monotonic() < end and not is_it(lines, last):
            if select.select([ours], [], [], 0.1)[0]:
                heard += ours.recv(4096)
            lines = [json.loads(line) for line in heard.decode().split("\n")[:-1] if '"level"' in line]
        heard = b""
        return lines

    pill = lambda want: label_once(bar, "bar-overlay-change", want)
    volume = lambda at, muted=False: {"level": "volume", "at": at, "muted": muted}
    # (All that was said until now, while nobody asked: none of it a level.)
    unasked = said(None, 0.5)
    key(ours, "volumeUp")
    first = pill("Volume, 31%")
    unasked += said(None, 0.5)
    send(ours, {"focus": None, "levels": True})
    seen = []
    for name, last in (("volumeUp", volume(3750)), ("mute", volume(3750, True)), ("volumeDown", volume(3125)),
                       ("brightnessDown", {"level": "brightness", "at": 2000, "muted": False})):
        key(ours, name)
        seen.append((said(last), last))
    send(ours, {"focus": None})
    key(ours, "volumeDown")
    then = pill("Volume, 25%")
    after = said(None, 0.5)
    check("menubar.levels-behind-the-lock",
          first == "Volume, 31%" and unasked == [] and all(is_it(lines, last) and len(lines) <= 4 for lines, last in seen) and then == "Volume, 25%" and after == [],
          {"before": [first, unasked], "asked for": seen, "after": [then, after]})
    pill(None)


if __name__ == "__main__":
    sys.exit(main())
