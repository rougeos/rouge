#!/usr/bin/env python3
"""The program that draws the locked screen, as it ships, under our compositor (T2218;
docs/shell-surfaces.md, "The locked screen"). The compositor's own check
(desktop/compositor/test/headless-check.py, `lock_line`) holds the line and the cover with a stand-in for
this program; this one holds the program:

- while the desktop is open it has its picture ready and rests: nothing of it is seen, and nothing drawn;
- locked, the first picture is its own and whole, never the cover;
- each letter is a dot, and the compositor's own field is not seen; the button for Return, pressed with
  the pointer, asks for the check once, and a press beside it does nothing;
- a key for the volume is followed by its pill, black, at the top of the main display, which goes by itself
  and is not in the picture as somebody sees it again (T2219);
- the bar has the battery's sign and the network's, and never the network's name (T2219);
- the bar has the orange sign while a program records, with no word of which, and a gray one while that
  is not known (T110);
- a press on the network's sign, and no sooner, lists those near by that the computer has saved, and no other;
  one that is chosen is the desktop's program's to join, and that it was not is said without its name;
- by the keys alone, Tab goes to its menu, which starts Sleep, Restart and Shut Down through the desktop's
  program, the last two after a question; why one came to nothing is said; for a person with several keyboard
  layouts the bar says which is on, and Control-Space and its menu go to another (T2485); none of it costs the password
  anything (T2219; what the menu, the question and the sentences say: lockScreen.test.mjs);
- a wrong password is said; Caps Lock too; a wait is said while it runs and somebody sees it, and it ends
  with no word from the compositor;
- locked, lit and left alone on battery, nothing is drawn;
- a second display has the background alone, and its going leaves the first as it was, also one that
  comes just as the program starts;
- while nobody sees it (another session in front here; a sleep is the same to it) no frame is made; the first
  one after it has no time, letter or message of before: it is the picture at rest, or the cover where the
  program did not come to rest; and the time is back after that;
- killed in the middle of a password, and stopped in the middle of one: the cover has the dots, nothing
  typed is lost, the program is started again, and the password opens;
- an error that nothing catches, in a render or from a timer, ends the program, and it is started again.

The password service is a stand-in, with the words of os/accounts/src/check.rs. Our compositor's binary
as for the painter's check (packages/components/test/painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one the part prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux:

    python3 ../desktop/apps/lock/test/lock.py

What is drawn here is what changed, as the program draws without a graphics card: the background is then one
still picture (kit/crates/backend-rune/src/scene.rs). With one it moves for a minute after the last thing done,
on battery too (T2837; lockScreen.test.mjs holds that rule). No check here waits that minute out: with no input for
it the compositor turns a locked screen dark and drops what was typed (unused.rs, lock.rs).

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import base64, collections, contextlib, glob, json, os, platform, re, shutil, signal, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APP = os.path.join(KIT, "..", "desktop", "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import Inspect  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from upower import FAKE_POWER, UPower  # noqa: E402
from uses import FakeUses  # noqa: E402

BUILT = os.path.join(APP, "dist", "app.mjs")
BUNDLE = os.path.join(APP, "dist", "check.mjs")  # a copy, which gets an error planted in it
MESSAGE = "Caps Lock is on"
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
PASSWORD = "zaymaxqw"
# The most the program may hold as its own at rest, open, where software draws: about a fifth above what hosted runners
# measured (121 to 140 MB on x86_64, 190 to 194 on arm64). Raised only with the reason said.
OWN_MEMORY_MB = 170 if platform.machine() == "x86_64" else 230
KEYS = dict(zip("qwertyuiopasdfghjklzxcvbnm", (*range(16, 26), *range(30, 39), *range(44, 51))))
ESCAPE, ENTER, CAPS = 1, 28, 58
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# The field on the program's picture (packages/lock-look/src/places.ts): its middle, and its button's.
FIELD_Y = H - round(H * 0.1) - 212 + 156 + 14
BUTTON = (W // 2 + 110, FIELD_Y)
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20


class Accounts:
    """The password service: one password after the other, each noted."""

    def __init__(self, path):
        self.asked = []
        self.wait = 0  # the seconds a wrong one brings
        self.beside = {}  # what else is said of a wrong one
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                s, _ = self.listener.accept()
                threading.Thread(target=self.answer, args=(s,), daemon=True).start()

    def answer(self, s):
        with contextlib.suppress(OSError), s, s.makefile("rb") as told:
            s.sendall(b'{"answer":"ready"}\n')
            for line in iter(told.readline, b""):
                self.asked.append(told.read(json.loads(line)["length"]).decode())
                answer = {"answer": "right"} if self.asked[-1] == PASSWORD else {"answer": "wrong", "seconds": self.wait, **self.beside}
                s.sendall(json.dumps(answer).encode() + b"\n")


class Networks:
    """The network service, as far as it lists what is near by: to whoever asks, for as long as they listen."""

    def __init__(self, path):
        self.near = []
        self.asked, self.listening = 0, 0
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                s, _ = self.listener.accept()
                threading.Thread(target=self.answer, args=(s,), daemon=True).start()

    def answer(self, s):
        with contextlib.suppress(OSError), s:
            told = b""
            while not told.endswith(b"\0"):
                more = s.recv(4096)
                if not more:
                    return
                told += more
            if json.loads(told[:-1])["method"] != "com.rougeos.Network.Look":
                return
            self.asked += 1
            self.listening += 1
            s.sendall(json.dumps({"parameters": {"networks": self.near, "is_looking": False, "is_complete": True}, "continues": True}).encode() + b"\0")
            s.recv(1)
            self.listening -= 1


# The desktop's program, as far as the lock hears of it: a key for the volume makes it 56%, and what the person
# starts at the lock comes to nothing, each for another reason; the file beside it says what it was asked for.
DESKTOP = """import json, os, socket
WHY = {"sleep": "failed", "restart": "work", "shutDown": "people"}
feed = socket.socket(fileno=int(os.environ["ROUGE_SHELL_FEED"]))
for line in feed.makefile():
    said = json.loads(line)
    if said.get("key") == "volumeUp":
        feed.sendall(b'{"level":"volume","at":5625,"muted":false}\\n')
    if "leave" in said:
        with open(__file__ + ".leave", "a") as f:
            f.write(said["leave"] + "\\n")
        if said["leave"] in WHY:
            feed.sendall(b'{"leaves":"%s","n":%d}\\n' % (WHY[said["leave"]].encode(), said["n"]))
    if "join" in said:
        with open(__file__ + ".join", "a") as f:
            f.write(said["join"] + "\\n")
        feed.sendall(b'{"joins":"failed","n":%d}\\n' % said["n"])
"""
VOLUME_UP, TAB, DOWN, BACKSPACE = 115, 15, 108, 14
CTRL, SPACE = 29, 57
# What the program reads of the network (packages/system/src/network.ts), here a file of the check's.
NETWORK = "/run/rouge/network/state.json"
NETWORK_SERVICE = "/run/rouge-network/socket"


# The end of a temporary folder's name as it stands in the log: eight of a-z, 0-9 and _, made up anew by each run.
MADE_UP = re.compile(r"(/tmp/[a-z-]+-)[a-z0-9_]{8}")


def typed_in_the_log(log_path, work):
    """What the log holds of the password (all of it, its first six letters, its first three), with the lines
    around the first of those places; empty where it holds none. Where it holds one, every run of three or more
    typed letters is masked, there and in the whole log, which is what goes to the run's saved files. The made-up
    names are taken out first: any three letters can stand in one by chance (in about one run in 4,000)."""
    with open(log_path, errors="replace") as f:
        said = MADE_UP.sub(r"\1~", f.read())
    names = {PASSWORD: "all of it", PASSWORD[:6]: "its first six", PASSWORD[:3]: "its first three"}
    places = list(re.finditer("|".join(map(re.escape, names)), said))
    if not places:
        return {}
    typed = {PASSWORD[a:b] for a in range(len(PASSWORD)) for b in range(a + 3, len(PASSWORD) + 1)} | {"abc"}
    hidden = {at for run in typed for m in re.finditer(f"(?={re.escape(run)})", said) for at in range(m.start(), m.start() + len(run))}
    masked = "".join("*" if at in hidden else c for at, c in enumerate(said))
    copies = [log_path]
    if os.environ.get("KIT_CI_LOGS"):
        copies.append(os.path.join(os.environ["KIT_CI_LOGS"], "lock-password-masked.log"))
    for path in copies:
        with open(path, "w") as f:
            f.write(masked)
    lines = masked.split("\n")
    around = []
    for place in places[:5]:
        row, column = said.count("\n", 0, place.start()), place.start() - said.rfind("\n", 0, place.start()) - 1
        # (A line can be very long: a piece of it, about the place.)
        around.append([line[max(0, column - 100):column + 100] if at == row else line[:200]
                       for at, line in enumerate(lines[max(0, row - 1):row + 2], max(0, row - 1))])
    return {"found": sorted({names[p[0]] for p in places}), "times": len(places), "around": around}


def pid_of_program():
    for p in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            args = open(f"/proc/{p}/cmdline").read().split("\0")
            if CLI in args and BUNDLE in args:
                return int(p)
    return None


def main():
    if FAKE_POWER is None:
        check("lock.power", False, "no stand-in power service: desktop/system's release build has it")
        return
    if not os.path.exists(BUILT):
        check("lock.app", False, f"no bundle at {os.path.relpath(BUILT, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("lock.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED lock: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-lock-", dir="/tmp")
    built = open(BUILT).read()
    for place, stand_in in ((NETWORK, "network/state.json"), (NETWORK_SERVICE, "networks")):
        if built.count(place) != 1:
            check("lock.network", False, f"{place} is {built.count(place)} times in the bundle")
            return
        built = built.replace(place, f"{work}/{stand_in}")
    with open(BUNDLE, "w") as f:
        f.write(built)
    try:
        run(work, built)
    finally:
        os.remove(BUNDLE)
        saved = os.path.join(KIT, "tests", "results", "lock")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith((".log", ".png")):
                shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


def run(work, built):
    folder, credentials, keyboard = (os.path.join(work, n) for n in ("shell.d", "credentials", "keyboard"))
    for made in (folder, credentials, keyboard):
        os.makedirs(made)
    # The stand-in of the power service starts on battery.
    upower = UPower()
    upower.start()
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        # The compositor hands a shell part a few variables alone: the bus's address goes in its command.
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS={upower.address} KIT_INSPECT={work}/inspect {shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE}\nlock = yes\n")
    with open(os.path.join(work, "desktop.py"), "w") as f:
        f.write(DESKTOP)
    with open(os.path.join(folder, "desktop.shell"), "w") as f:
        f.write(f"command = {sys.executable} {work}/desktop.py\nfeed = yes\nends = yes\nkeys = system\n")
    # A session starts locked, but for the permission to open once: good for a minute here.
    with open(os.path.join(credentials, "permit"), "w") as f:
        f.write(f"{int((time.clock_gettime(time.CLOCK_BOOTTIME) + 60) * 1e6)}\n")
    accounts = Accounts(os.path.join(work, "accounts"))
    uses = FakeUses(work)
    networks = Networks(os.path.join(work, "networks"))
    env = dict(os.environ, XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1", CREDENTIALS_DIRECTORY=credentials,
               ROUGE_COMPOSITOR_TEST_CHECK=os.path.join(work, "accounts"), ROUGE_SHORTCUT_KEY_FOLDER=keyboard, KIT_LANG="en")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path, ctl = os.path.join(work, "compositor.log"), os.path.join(work, "lock.control")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{W}x{H}", "--scale", "1", "--renderer", "pixman", "--socket", "lock", "--control",
                             "--shell-folders", folder, "--wallpaper", "none", "--start", "locked"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    lock = lambda: told(cmd="lock_state")["lock"]
    program = lambda: told(cmd="lock_state")["program"]
    drawn_frames = lambda: told(cmd="frames")["frames"]["drawn"]

    def typed(text):
        for letter in text:
            told(cmd="test_key", code=KEYS[letter])

    def picture(name=None, **of):
        png = told(cmd="picture", **of)["png"]
        if name:
            with open(os.path.join(work, f"{name}.png"), "wb") as f:
                f.write(png)
        return png

    def answered():
        """The program has drawn all that it was told, and is seen as the compositor says."""
        p = program()
        return p if p["runs"] and p["told"] and p["drawn"] == p["told"] else None

    def is_seen():
        return bool(answered()) and program()["shown"] == 1

    def is_composed(output=None):
        """What it has drawn is in the frame that `picture` reads, too: a fast machine draws several states a frame."""
        return bool(answered()) and not told(cmd="frames", output=output)["due"]

    def white(rows, top, bottom, left=0, right=W):
        """How much white there is between two heights: text over the background."""
        return sum(1 for y in range(top, bottom, 2) for x in range(left, right, 2) if min(pixel(rows, x, y)) > 200)

    def is_cover(rows):
        """The compositor's own picture: one color from edge to edge."""
        return all(near(pixel(rows, x, y), COVER) for x, y in ((4, 4), (W - 5, 4), (4, H - 5), (W - 5, H - 5), (W // 2, H // 4)))

    def another_display(name):
        """A display more, and gone: whether both have a picture of the program's, and what each shows."""
        second = told(cmd="test_screen_add", width=800, height=600)["output"]
        # (Less than the compositor waits before it ends a program that does not answer.)
        both = bool(wait_for(lambda: program()["shown"] == 2 and is_composed() and is_composed(second), 4, 0.01))
        # (The time fades in after the program's first picture.)
        wait_for(lambda: time_in(png_rows(picture())) > 300, 4)
        first, other = png_rows(picture(f"{name}-first")), png_rows(picture(name, output=second))
        # The background is lighter in its middle than the cover, or a surface with nothing in it.
        saw = {"both": both, "the time on the first": time_in(first), "white on the other": white(other, 0, 600, 0, 800), "the other's middle": pixel(other, 400, 300)}
        told(cmd="test_screen_remove", output=second)
        saw["after it"] = bool(wait_for(is_seen, SOON))
        return both and saw["the time on the first"] > 300 and saw["white on the other"] < 40 and min(saw["the other's middle"]) > 21 and saw["after it"], saw

    def wakes(pid, seconds, how=None):
        """How often each of the program's threads woke in that time: its name, and its number from the first one's on,
        as a thread with no name of its own has the one that started it. `how` is given what the first thread's wakes were
        like: how many came so many ms after the one before, and its page faults, those from the disk and its CPU time
        meanwhile. (What it sleeps in is not to be read: the program lets no other look into it.)"""
        def count():
            n = collections.Counter()
            for thread in os.listdir(f"/proc/{pid}/task"):
                with contextlib.suppress(OSError), open(f"/proc/{pid}/task/{thread}/status") as f:
                    said = dict(line.rstrip("\n").split(":\t", 1) for line in f if ":\t" in line)
                    n[f"{said['Name']} +{int(thread) - pid}"] = int(said["voluntary_ctxt_switches"])
            return n
        def first():
            with open(f"/proc/{pid}/status") as status, open(f"/proc/{pid}/stat") as stat:
                n = next(int(line.split()[1]) for line in status if line.startswith("voluntary"))
                said = stat.read().rpartition(")")[2].split()
                return n, [int(said[7]), int(said[9]), 10 * (int(said[11]) + int(said[12]))]
        before = count()
        if how is None:
            time.sleep(seconds)
        else:
            (last, spent), at = first(), time.monotonic()
            end, gaps = at + seconds, collections.Counter()
            while (now := time.monotonic()) < end:
                n, _ = first()
                if n > last:
                    gaps[round((now - at) * 1000)] += n - last
                    last, at = n, now
                time.sleep(0.002)
            how["ms apart"] = dict(gaps.most_common(12))
            how["faults, from the disk, CPU ms"] = [b - a for a, b in zip(spent, first()[1])]
        return dict(count() - before)

    # The time's line, above the middle; the field without its button, light with dark dots; the line
    # under it, white when it says something and grey when it is the note.
    time_in = lambda rows: white(rows, H // 10, H // 10 + 116, W // 4, W * 3 // 4)
    dots_in = lambda rows: sum(1 for y in range(FIELD_Y - 10, FIELD_Y + 10) for x in range(W // 2 - 116, W // 2 + 90) if max(pixel(rows, x, y)) < 70)
    message_in = lambda rows: white(rows, FIELD_Y + 22, FIELD_Y + 42, W // 4, W * 3 // 4)

    # On the cover the letters are light dots, in a field in its middle.
    cover_dots = lambda rows: sum(min(pixel(rows, (W - 240) // 2 + 22 + 14 * i, H // 2 + 56 + 18)) > 150 for i in range(13))

    def behind(name, rests=True):
        """Another session in front, and then ours again: whether the program came to rest, the frames made
        meanwhile, and the first one after it. The program is stopped before the return, so that nothing newer of it
        can be in that one; and before it is told to rest, if it is not to (`rests`)."""
        pid, n = pid_of_program(), program()["told"]
        if not rests:
            os.kill(pid, signal.SIGSTOP)
        try:
            told(cmd="test_lock", event="away")
            left = drawn_frames()
            rested = bool(wait_for(lambda: program()["told"] > n and (answered() or not rests), 5, 0.01)) and rests
            time.sleep(0.3)
            os.kill(pid, signal.SIGSTOP)
            made = drawn_frames() - left
            told(cmd="test_lock", event="front")
            # (Before it is late, after a second: then the cover is shown whatever it had drawn.)
            is_new = bool(wait_for(lambda: drawn_frames() > left + made, 0.7, 0.002))
            rows = png_rows(picture(name))
        finally:
            os.kill(pid, signal.SIGCONT)
        saw = {"cover": is_cover(rows), "time": time_in(rows), "message": message_in(rows), "dots": cover_dots(rows) if is_cover(rows) else dots_in(rows), "menu": white(rows, 76, 126, W - 120, W - 50)}
        return rested, made, is_new and saw

    try:
        if not wait_for(lambda: os.path.exists(ctl), 15) or not wait_for(answered, SOON):
            check("lock.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return
        # Open: ready, and at rest.
        time.sleep(1)
        frames, p = drawn_frames(), program()
        # (What it draws is under the desktop, and in no frame of the compositor's: so its wakes are counted.)
        how = {}
        woke = wakes(pid_of_program(), 5, how)
        if sum(woke.values()) >= 40:
            # Now and then it wakes for some seconds after its start, and then no more (T2471). One that goes on is red.
            print(f"KNOWN lock.rests-while-open.first: T2471, {sum(woke.values())} wakes in the first 5 s: {woke}; the first thread's: {how}", flush=True)
            woke = wakes(pid_of_program(), 5)
        # As on the image: the session has the accessibility service, which the program looks for.
        address = subprocess.run(["gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus", "--method", "org.a11y.Bus.GetAddress"], capture_output=True, text=True)
        check("lock.has-the-accessibility-bus", "unix:" in address.stdout, {"it is at": address.stdout.strip() or address.stderr.strip()})
        check("lock.rests-while-open", lock()["stage"] == "open" and p["shown"] == 0 and drawn_frames() == frames and program()["told"] == p["told"] and sum(woke.values()) < 40,
              {"stage": lock()["stage"], "program": p, "frames": drawn_frames() - frames, "wakes in 5 s": woke})
        # What it took for its start and no longer uses goes back to the system a few seconds after its last frame.
        said = Inspect(os.path.join(work, "inspect")).call("memory")["malloc"]
        check("lock.gives-memory-back-at-rest", said["last_release_ms"] is not None, said)
        # What the program holds that is its own (not the files it shares), so that it does not grow unseen. The status
        # file is read: the program lets nobody read its maps.
        own = sum(int(line.split()[1]) for line in open(f"/proc/{pid_of_program()}/status") if line.startswith(("RssAnon:", "RssShmem:"))) // 1024
        print(f"FIGURE lock.own-memory: {own} MB", flush=True)
        check("lock.keeps-within-memory", own < OWN_MEMORY_MB, {"MB of its own": own, "limit": OWN_MEMORY_MB})

        # Locked: each picture from the first locked one on is the program's.
        told(cmd="lock")
        seen = []
        end = time.monotonic() + SOON
        while time.monotonic() < end and len(seen) < 4:
            if lock()["stage"] == "locked":
                rows = png_rows(picture())
                seen.append({"cover": is_cover(rows), "time": time_in(rows), "shown": program()["shown"]})
        picture("locked")
        check("lock.the-first-picture-is-its-own", len(seen) == 4 and all(not s["cover"] and s["time"] > 300 and s["shown"] == 1 for s in seen), seen)

        # (The cover may come in between: the first motion of its life makes its drawing programs, a second and more where
        # there is no graphics card: T1046.)
        def once(what, is_so, name=None):
            """`what` of the picture that has all it was told, once it is so; None if it does not come."""
            def look():
                n = what(png_rows(picture(name))) if is_seen() and is_composed() else None
                return n is not None and is_so(n) and (n,)
            return (wait_for(look, 5, 0.01) or (None,))[0]

        # Letters.
        empty = dots_in(png_rows(picture()))
        typed(PASSWORD[:3])
        three = once(dots_in, lambda n: True, "typed")
        typed(PASSWORD[3:6])
        six = once(dots_in, lambda n: True)
        check("lock.a-dot-for-each-letter", bool(empty < 6 and three and three > 18 and six and abs(six - 2 * three) <= 8 and is_seen()), {"dark in the field": [empty, three, six], "program": program()})

        # Alone, lit, on battery. The minute's turn draws the new time, with its move, which takes longer the
        # slower the machine: between two turns, once it rests.
        def rests():
            n = drawn_frames()
            time.sleep(1)
            return drawn_frames() == n
        if (left := 60 - time.time() % 60) < 20:
            n = drawn_frames()
            time.sleep(left)
            wait_for(lambda: drawn_frames() > n, 5, 0.01)
        # Now and then after it has drawn, the language engine's helpers (node-V8Worker) work once, for a second or two,
        # and the thread of the program's code (WorkerThread) a little with them, also when it has been quiet for some:
        # 22 to 66 wakes, up to 9 s later. So too many wakes are counted again, twice at most: a timer comes back.
        looks = []
        for _ in range(3):
            calm, frames = wait_for(rests, 10, 0), drawn_frames()
            woke = wakes(pid_of_program(), 4)
            is_still, is_quiet = bool(calm) and drawn_frames() == frames, sum(woke.values()) < 32
            looks.append({"at rest": bool(calm), "frames": drawn_frames() - frames, "wakes in 4 s": woke, "into the minute": round(time.time() % 60, 1)})
            if is_quiet or not is_still:
                break
        check("lock.draws-nothing-when-left-alone", is_still and is_quiet, {"again": len(looks) - 1, "looks": looks})

        # The battery in the bar, at the top's end, is the power service's: its sign and figure go with
        # the service and come back with it (T2223).
        corner = lambda name=None: white(png_rows(picture(name)), 0, 100, W * 3 // 4, W)
        shown = corner("battery")
        upower.stop()
        gone = wait_for(lambda: is_composed() and corner() < shown - 10, 5, 0.1)
        picture("battery-gone")
        upower.start()
        back = wait_for(lambda: is_composed() and abs(corner() - shown) <= 5, 5, 0.1)
        check("lock.the-battery-is-the-power-services", bool(gone and back), {"white in the corner": shown, "less without the service": bool(gone), "again with it": bool(back), "now": corner()})

        # The network's sign (T2219): that there is one, and how strong it is, and never which.
        def network(**wifi):
            os.makedirs(os.path.join(work, "network"), exist_ok=True)
            state = {"version": 1, "kept": True, "saved": 2, "internet": "unknown", "cable": "unplugged", "wifi": wifi}
            with open(os.path.join(work, "network.new"), "w") as f:
                json.dump(state, f)
            os.replace(os.path.join(work, "network.new"), os.path.join(work, "network", "state.json"))
        def joined(name, bars):
            network(on=True, joined={"name": {"text": name, "bytes": base64.b64encode(name.encode()).decode()}, "security": "password", "bars": bars, "network": "7f3a90c2"})
        def bar(name=None):
            rows = png_rows(picture(name))
            return [pixel(rows, x, y) for y in range(20, 80, 2) for x in range(W * 3 // 4, W, 2)]
        def comes(is_so, name=None):
            return bool(wait_for(lambda: is_composed() and is_so(bar(name)), 5, 0.1))
        without = bar()
        joined("Home", 3)
        came = comes(lambda b: b != without)
        strong = bar("network")
        joined("Another Network With A Long Name", 3)
        time.sleep(1)
        same = comes(lambda b: b == strong, "network-other-name")
        joined("Home", 1)
        weak = comes(lambda b: b not in (strong, without), "network-weak")
        network(on=False)
        off = comes(lambda b: b not in (strong, without), "network-off")
        os.remove(os.path.join(work, "network", "state.json"))
        os.rmdir(os.path.join(work, "network"))
        gone = comes(lambda b: b == without, "network-gone")
        check("lock.the-networks-sign-is-in-the-bar-and-never-its-name", came and same and weak and off and gone,
              {"joined": came, "the same for another name": same, "fewer bars": weak, "Wi-Fi off": off, "no network service": gone})

        # The bar's menu by the keys alone, and what it starts (T2219).
        def key(*codes):
            for code in codes:
                told(cmd="test_key", code=code)
        def orders():
            with contextlib.suppress(FileNotFoundError):
                return open(os.path.join(work, "desktop.py.leave")).read().split()
            return []
        # What is under the bar's end, light on the dark background: the menu, or the card of the question and of the
        # sentences, which reaches further from the edge.
        under = lambda rows: (white(rows, 76, 126, W - 120, W - 50), white(rows, 76, 126, W - 310, W - 250))
        shows = lambda name=None: once(under, lambda n: n[1] > 300, name)
        lists = lambda name=None: once(under, lambda n: n[0] > 300 and n[1] < 20, name)
        bare = lambda name=None: once(under, lambda n: max(n) < 20, name)
        at_first, plain = bare(), bar()
        key(TAB)
        ring = comes(lambda b: b != plain, "bar-ring")
        key(ENTER)
        menu = lists("bar-menu")
        key(ESCAPE)
        closed = bare("bar-menu-closed")
        key(ESCAPE)
        check("lock.tab-goes-to-the-bars-menu", None not in (at_first, menu, closed) and ring and comes(lambda b: b == plain) and program()["bar"] is False and abs(dots_in(png_rows(picture())) - six) <= 8,
              {"under the bar": [at_first, menu, closed], "a ring": ring, "dots": dots_in(png_rows(picture())), "before": six, "program": program()})
        saw = {}
        for downs, what, asks in ((0, "sleep", False), (1, "restart", True), (2, "shutDown", True)):
            n = len(orders())
            key(TAB, ENTER)
            menu = lists()
            key(*[DOWN] * downs, ENTER)
            question = None
            if asks:
                question = {"asked": shows(f"{what}-question") is not None}
                # Cancel, and once more.
                key(TAB, ENTER)
                question["gone with Cancel"] = bare() is not None
                question["started by neither"] = orders()[n:] == []
                key(TAB, ENTER)
                question["the menu again"] = lists() is not None
                key(*[DOWN] * downs, ENTER)
                question["asked again"] = shows() is not None
                key(ENTER)
            ordered = wait_for(lambda: orders()[n:n + 1] == [what], 5)
            said = shows(f"{what}-came-to-nothing")
            time.sleep(0.3)
            stays = shows()
            key(ESCAPE)
            # (An answer later than 1 s after a press is no answer to it, and the cover is seen: the log says so.)
            cover = open(log_path, errors="replace").read().count("does not answer: the cover is shown")
            saw[what] = {"menu": bool(menu), "question": question, "ordered": orders()[n:], "said": bool(said and stays), "gone at a key": bare() is not None, "late so far": cover}
            check(f"lock.starts-{what}", bool(menu) and all((question or {}).values()) and bool(ordered) and set(orders()[n:]) <= {what, "back"} and bool(said and stays) and saw[what]["gone at a key"] and accounts.asked == [], saw[what])
        # And by the pointer: a press on the button, and one on the menu's first row.
        def click(x, y):
            for state in ("press", "release"):
                told(cmd="test_button", x=x, y=y, state=state)
        n = len(orders())
        click(W - 34 - 17, 50)
        menu = lists("pointer-menu")
        click(W - 100, 88)
        ordered = wait_for(lambda: orders()[n:n + 1] == ["sleep"], 5)
        said = shows()
        click(W // 2, H // 2)
        key(ESCAPE)
        check("lock.the-menu-by-the-pointer", bool(menu) and bool(ordered) and bool(said) and bare() is not None, {"menu": bool(menu), "ordered": orders()[n:], "said": bool(said)})
        # A press beside the menu closes it and does nothing else, on the button for Return either; and a button held
        # on the bar chooses what it is let go over.
        n = len(orders())
        typed(PASSWORD[:3])
        click(W - 34 - 17, 50)
        opened = lists()
        click(*BUTTON)
        beside = bare("pointer-beside")
        time.sleep(0.5)
        asked = len(accounts.asked)
        accounts.asked.clear()
        key(ESCAPE)
        told(cmd="test_button", x=W - 34 - 17, y=50, state="press")
        held = lists("pointer-held")
        none_yet = orders()[n:] == []
        told(cmd="test_motion", x=W - 100, y=88)
        time.sleep(0.2)
        told(cmd="test_button", x=W - 100, y=88, state="release")
        chosen = wait_for(lambda: orders()[n:n + 1] == ["sleep"], 5)
        shows()
        key(ESCAPE)
        check("lock.a-press-beside-the-menu-only-closes-it", bool(opened and beside) and none_yet and asked == 0, {"opened": bool(opened), "closed": bool(beside), "started nothing": none_yet, "asked": asked})
        check("lock.the-menu-by-a-held-button", bool(held and chosen) and bare() is not None, {"opened": bool(held), "ordered": orders()[n:]})
        # The networks near by that the computer has saved, after a press and no sooner. (One that needs a password is
        # not there, saved or not, and one that has none only while the computer is on no network.)
        def near_by(name, bars, network=None, **more):
            known = {"network": network} if network else {}
            return {"name": {"text": name, "bytes": base64.b64encode(name.encode()).decode()}, "security": "password", "bars": bars, **known, **more}
        def list_at(name=None):
            # (Beside the time, whose last digit may turn meanwhile.)
            rows = png_rows(picture(name))
            return [pixel(rows, x, y) for y in range(76, 320, 4) for x in range(W - 400, W, 4)]
        def rests_at(name=None):
            looks = []
            def look():
                looks.append(is_composed() and list_at(name))
                return len(looks) > 1 and looks[-1] and looks[-1] == looks[-2]
            return looks[-1] if wait_for(look, 5, 0.2) else None
        empty_list, known = rests_at(), [near_by("Home", 3, "7f3a90c2"), near_by("Den", 2, "a1")]
        networks.near = known
        joined("Home", 3)
        has_sign = comes(lambda b: b != plain)
        too_soon = networks.asked
        key(TAB, ENTER)
        listens = wait_for(lambda: networks.listening == 1, 5)
        time.sleep(0.5)
        only_known = rests_at("networks-known")
        key(ESCAPE, ESCAPE)
        closed = wait_for(lambda: list_at() == empty_list, 5) and wait_for(lambda: networks.listening == 0, 5)
        networks.near = [*known, near_by("Next Door", 3), near_by("Cafe", 2, security="open"), near_by("Airport", 2, "b2", security="open"), near_by("Work", 2, "c41d07be", wrong_password=True)]
        key(TAB, ENTER)
        no_more = wait_for(lambda: is_composed() and list_at("networks-all") == only_known, 5)
        check("lock.the-saved-networks-after-a-press-alone", has_sign and too_soon == 0 and bool(listens) and only_known not in (None, empty_list) and bool(closed) and bool(no_more),
              {"the sign": has_sign, "asked before the press": too_soon, "asked after it": bool(listens), "a list": only_known not in (None, empty_list), "let go with the menu": bool(closed), "the same with others near by": bool(no_more)})
        key(DOWN, DOWN, ENTER)
        def joins():
            with contextlib.suppress(FileNotFoundError):
                return open(os.path.join(work, "desktop.py.join")).read().split()
            return []
        asked_for = wait_for(lambda: joins() == ["a1"], 5)
        said = shows("network-not-joined")
        key(ESCAPE)
        over = bare() is not None and wait_for(lambda: networks.listening == 0, 5)
        os.remove(os.path.join(work, "network", "state.json"))
        os.rmdir(os.path.join(work, "network"))
        check("lock.joins-a-saved-network", bool(asked_for) and bool(said) and bool(over) and comes(lambda b: b == plain) and accounts.asked == [], {"asked for": joins(), "said that it was not": bool(said), "gone at a key": bool(over)})
        # With nothing marked in it Return closes it too, and the next one is the password's again.
        click(W - 34 - 17, 50)
        opened = lists()
        key(ENTER)
        closed = bare("pointer-return")
        typed(PASSWORD[:3])
        key(ENTER)
        asked = wait_for(lambda: accounts.asked == [PASSWORD[:3]], 5)
        check("lock.return-closes-a-menu-with-nothing-marked", bool(opened) and closed is not None and bool(asked), {"opened": bool(opened), "closed": closed, "then asked": len(accounts.asked)})
        # (Answered: while one is checked the bar has no keys.)
        wait_for(lambda: message_in(png_rows(picture())) > 60, 5)
        accounts.asked.clear()
        # One that is open as nobody sees the screen any more is not in the picture that it is seen again with.
        # Held against the same return with nothing opened, pixel by pixel over the whole screen: a count of white
        # pixels lets most of a gray menu pass (T2506). No time stands on a screen at rest.
        def whole(name):
            with open(os.path.join(work, f"{name}.png"), "rb") as f:
                rows = png_rows(f.read())
            return [pixel(rows, x, y) for y in range(0, H, 2) for x in range(0, W, 2)]
        def left_over(name):
            return sum(not near(a, b) for a, b in zip(whole(name), without))
        behind("unseen-nothing")
        without = whole("unseen-nothing")
        key(TAB, ENTER)
        opened = lists()
        rested, _, first = behind("unseen-menu")
        left = left_over("unseen-menu") if first else None
        check("lock.no-menu-as-it-is-seen-again", bool(opened) and rested and bool(first) and not first["cover"] and left == 0 and bare() is not None, {"opened": bool(opened), "at rest": rested, "pixels that differ": left, "the first after it": first})
        # Nor is one that has just begun to leave by itself, nor the question before a restart that has: an exit gets no
        # more frames (T2506). At three moments of its 0.2 s, as a slow computer may be past it at the last or not at
        # it yet at the first.
        for what in ("menu", "question"):
            closing = []
            for after in (0.03, 0.07, 0.11):
                wait_for(lambda: bare() is not None, 5)
                key(TAB, ENTER)
                opened = lists()
                if what == "question":
                    key(DOWN, ENTER)
                    opened = opened and shows("unseen-question-open")
                key(ESCAPE)
                time.sleep(after)
                rested, _, first = behind(f"unseen-closing-{what}")
                closing.append({"opened": bool(opened), "at rest": rested, "pixels that differ": left_over(f"unseen-closing-{what}") if first else None})
            check(f"lock.no-closing-{what}-as-it-is-seen-again", all(c == {"opened": True, "at rest": True, "pixels that differ": 0} for c in closing), closing)
        # Closed for the compositor too: what is typed next is the field's, and the arrows are no menu's.
        closed = wait_for(lambda: not (program()["menu"] or program()["bar"]), 5)
        typed("abc")
        dots = bool(wait_for(lambda: is_composed() and dots_in(png_rows(picture())) > 10, 5))
        key(BACKSPACE, BACKSPACE, BACKSPACE)
        check("lock.the-keys-are-the-fields-after-a-rest-with-a-menu", bool(closed) and dots, {"closed": bool(closed), "dots": dots, "program": program()})
        # The same for the question before a restart, which ends with the rest.
        key(TAB, ENTER)
        opened = lists()
        key(DOWN, ENTER)
        asked = shows("unseen-question-asked")
        rested, _, first = behind("unseen-question")
        left = left_over("unseen-question") if first else None
        check("lock.no-question-as-it-is-seen-again", bool(opened) and asked is not None and rested and bool(first) and left == 0 and bare() is not None, {"asked": asked is not None, "at rest": rested, "pixels that differ": left, "the first after it": first})
        # The keyboard's layouts, for a person who has several (T2485).
        def file_says(*layouts):
            with open(os.path.join(work, "keyboard.new"), "w") as f:
                json.dump({"methods": [{"layout": layout} for layout in layouts]}, f)
            os.replace(os.path.join(work, "keyboard.new"), os.path.join(keyboard, "keyboard.json"))
        def layout_is(name):
            return bool(wait_for(lambda: is_composed() and told(cmd="lock_state")["layout"] == name, 5))
        before = bar()
        file_says("fr", "de")
        said = [comes(lambda b: b != before, "layouts") and layout_is("English (US)")]
        own = bar()
        told(cmd="test_key", code=CTRL, state="press")
        key(SPACE)
        told(cmd="test_key", code=CTRL, state="release")
        said.append(layout_is("French") and comes(lambda b: b not in (before, own), "layouts-french"))
        french = bar()
        key(TAB, ENTER)
        opened = wait_for(lambda: program()["menu"] and is_composed(), 5)
        time.sleep(0.3)
        picture("layouts-menu")
        key(DOWN, DOWN, ENTER)
        said.append(bool(opened) and layout_is("German") and comes(lambda b: b not in (before, own, french), "layouts-german"))
        file_says()
        said.append(layout_is("English (US)") and comes(lambda b: b == before))
        check("lock.the-layout-that-is-on-is-said", said == [True] * 4, {"with several, the account's own": said[0], "after its key": said[1], "from the menu": said[2], "one alone": said[3], "now": told(cmd="lock_state")["layout"]})
        # None of it costs the password anything.
        typed(PASSWORD[:3])
        key(TAB)
        typed(PASSWORD[3:])
        key(ENTER)
        opened = wait_for(lambda: lock()["stage"] == "open", 5)
        check("lock.from-the-bar-a-letter-is-the-passwords", bool(opened) and accounts.asked == [PASSWORD], {"opened": bool(opened), "asked": len(accounts.asked)})
        told(cmd="lock")
        wait_for(lambda: lock()["stage"] == "locked" and is_seen(), SOON)
        typed(PASSWORD[:6])
        once(dots_in, lambda n: abs(n - six) <= 8)
        accounts.asked.clear()

        # The button for Return.
        click(W // 2 - 60, FIELD_Y)
        click(W // 2, H // 2)
        time.sleep(0.5)
        beside, quiet = list(accounts.asked), message_in(png_rows(picture()))
        click(*BUTTON)
        wrong = wait_for(lambda: is_seen() and message_in(png_rows(picture("wrong"))) > 60, 5)
        time.sleep(0.5)
        message = message_in(png_rows(picture("wrong")))
        check("lock.the-button-asks-once", beside == [] and accounts.asked == [PASSWORD[:6]], {"after presses beside it": len(beside), "after one on it": len(accounts.asked)})
        check("lock.says-that-it-was-wrong", quiet < 20 and bool(wrong) and message > 60, {"before": quiet, "white in the line under the field": message})

        # A wrong one where another was set (T2499): who did that is said in its place. (The base's service says it here with T2500.)
        accounts.beside = {"password_set": {"what": "password_by_administrator", "time": 4102444800, "by": {"name": "eve", "display_name": "Eve Quillfeather"}}}
        typed(PASSWORD[:2])
        told(cmd="test_key", code=ENTER)
        changed = wait_for(lambda: message_in(png_rows(picture("changed"))) > message * 1.2, 5)
        accounts.beside = {}
        told(cmd="test_key", code=ESCAPE)
        cleared = once(message_in, lambda n: n < 20)
        check("lock.says-who-changed-the-password", bool(changed) and cleared is not None, {"a longer line": bool(changed), "white in it with the next key": cleared})

        # A wrong one that brings a wait: its time is said in place of "Try again", and it ends by itself.
        accounts.wait = 6
        typed(PASSWORD[:2])
        told(cmd="test_key", code=ENTER)
        # (A longer line than any other here.)
        waits = wait_for(lambda: message_in(png_rows(picture("waits"))) > message * 1.2, 5)
        rested, made, first = behind("wait-unseen")
        again = wait_for(lambda: message_in(png_rows(picture())) > message * 1.2, 3)
        n = program()["told"]
        # (Away, the answer is forgotten: what is under the field is the note, as before any password.)
        over = wait_for(lambda: message_in(png_rows(picture("wait-over"))) < 20, 10, 0.1)
        accounts.wait = 0
        check("lock.a-wait-is-said-and-ends-by-itself", bool(waits) and rested and made == 0 and bool(first) and not first["cover"] and first["message"] < 20 and bool(again) and bool(over) and program()["told"] == n,
              {"said": bool(waits), "at rest": rested, "frames with nobody there": made, "the first after it": first, "said again": bool(again), "over": bool(over), "lines meanwhile": program()["told"] - n})

        # Caps Lock.
        told(cmd="test_key", code=ESCAPE)
        off = once(message_in, lambda n: n < 20)
        told(cmd="test_key", code=CAPS)
        on = once(message_in, lambda n: n > 40, "caps")
        told(cmd="test_key", code=CAPS)
        gone = once(message_in, lambda n: n < 20)
        check("lock.says-that-caps-lock-is-on", None not in (off, on, gone), {"white in the line under the field": [off, on, gone]})

        # The volume's key, and its pill: at the desktop's place, but clear of the time, which is high up here.
        # Its black, its level's white and the rest of its track.
        top = min(36, H // 10 - 52)
        in_pill = {"black": (W // 2 + 60, top + 8), "level": (W // 2 - 60, top + 22), "track": (W // 2 + 60, top + 22)}
        def pill(png):
            rows = png_rows(png, top + 44)
            return {what: pixel(rows, *at) for what, at in in_pill.items()}
        is_pill = lambda p: near(p["black"], (0, 0, 0), 3) and near(p["level"], (255, 255, 255), 3) and near(p["track"], (51, 51, 51), 3)
        # What the graphics driver has kept of the drawing programs that it made.
        def made():
            caches = os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache")
            return sorted((name, os.path.getsize(name)) for name in glob.glob(f"{caches}/mesa_shader_cache*/**", recursive=True) if os.path.isfile(name))
        for is_first in (True, False):
            before, n, kept = picture(), program()["told"], made()
            no_pill = pill(before)
            # Until it has come and gone. (Taken first and read afterwards: it is whole for a second, and reading one
            # takes a part of that.)
            shots, since = [], time.monotonic()
            told(cmd="test_key", code=VOLUME_UP)
            while (at := time.monotonic() - since) < 5 and not (len({png for _, png in shots}) > 1 and shots[-1][1] == before):
                shots.append((round(at, 2), picture()))
                time.sleep(0.05)
            looks = [(at, png, pill(png)) for at, png in shots]
            begins = [at for at, _, is_ in looks if near(is_["black"], (0, 0, 0), 3)]
            whole = [(at, png) for at, png, is_ in looks if is_pill(is_)]
            # As the bar's own (menubar.py): the driver makes the blur's programs at the first pill of an account, a second
            # and more with no graphics card, and the pill's time is over by then. Only a pill that had them made is
            # not judged, and then the next one is.
            if whole or not is_first or made() == kept:
                break
            print(f"KNOWN lock.the-volumes-key-shows-its-pill.first: T577, black at {begins[:1]}, never whole", flush=True)
        with open(os.path.join(work, "volume.png"), "wb") as f:
            f.write(whole[-1][1] if whole else shots[-1][1])
        time_beside = time_in(png_rows(whole[-1][1])) if whole else 0
        went = wait_for(lambda: pill(picture("volume-gone")) == no_pill, 5, 0.05)
        check("lock.the-volumes-key-shows-its-pill", bool(whole) and not near(no_pill["black"], (0, 0, 0), 3) and time_beside > 300 and bool(went) and program()["told"] == n,
              {"before": no_pill, "black at": begins[:1], "whole at": [at for at, _ in whole][:1], "of pictures": len(shots), "the last": pill(shots[-1][1]), "white where the time is": time_beside, "gone": bool(went), "states meanwhile": program()["told"] - n})
        # Another session in front, and ours again while the pill would still be there. Behind, nothing need be
        # composed (T2314), so it is the first picture at the return that counts. A pill in it would be on its way out
        # within a tenth of a second, so that the picture is taken first and read afterwards, and any black counts.
        def black(png):
            rows = png_rows(png, top + 44)
            return sum(near(pixel(rows, x, y), (0, 0, 0), 3) for x in range(W // 2 - 120, W // 2 + 120, 4) for y in range(0, top + 44, 2))
        for _ in range(5):
            n, since = program()["told"], time.monotonic()
            told(cmd="test_key", code=VOLUME_UP)
            came = wait_for(lambda: black(picture()) > 500, 5, 0.01)
            told(cmd="test_lock", event="away")
            # (Of two states that come together it reads the last alone, and would never have rested.)
            rested = wait_for(lambda: program()["told"] > n and answered(), 5, 0.001)
            told(cmd="test_lock", event="front")
            back = wait_for(lambda: is_seen() and is_composed(), 5, 0.001)
            seen_again, took = [picture("volume-seen-again"), picture(), picture()], time.monotonic() - since
            if took < 1.4:
                break
            wait_for(lambda: black(picture()) == 0, 5, 0.05)
        blacks = [black(png) for png in seen_again]
        check("lock.no-pill-as-it-is-seen-again", bool(came) and bool(rested) and bool(back) and blacks == [0] * 3 and took < 1.4,
              {"before": bool(came), "at rest": bool(rested), "black as it is seen again": blacks, "seconds": round(took, 2)})

        # A display more, and gone.
        check("lock.another-display-has-the-background-alone", *another_display("second"))

        # Nobody sees it, and then again: with its picture at rest, and where it did not come to rest. (On the picture
        # at rest the field is empty: up to 5 dark points are its edge.)
        for how, rests in (("no-time-while-nobody-sees-it", True), ("the-cover-where-it-did-not-come-to-rest", False)):
            typed(PASSWORD[:3])
            dots = once(dots_in, lambda n: n > 18)
            before = time_in(png_rows(picture()))
            rested, made, first = behind(f"unseen-{'at-rest' if rests else 'not-at-rest'}", rests)
            after = once(time_in, lambda n: n > 300, "seen-again")
            is_right = bool(first) and first["cover"] is not rests and first["time"] == 0 and first["message"] < 20 and first["dots"] < (6 if rests else 1)
            check(f"lock.{how}", before > 300 and bool(dots) and rested is rests and made == 0 and is_right and bool(after),
                  {"before": {"time": before, "dots": dots}, "at rest": rested, "frames with nobody there": made, "the first after it": first, "the time after it": after})

        # It ends, or hangs, in the middle of a password.
        for how, sent in (("killed", signal.SIGKILL), ("stopped", signal.SIGSTOP)):
            if lock()["stage"] == "open":
                told(cmd="lock")
                wait_for(lambda: lock()["stage"] == "locked" and is_seen(), SOON)
            typed(PASSWORD[:3])
            wait_for(is_seen, 5, 0.01)
            was = pid_of_program()
            os.kill(was, sent)
            typed(PASSWORD[3:6])
            wait_for(lambda: program()["shown"] == 0, 4, 0.01)
            # The pictures from there on, while there are others than the program's.
            shots, end = [], time.monotonic() + 0.5
            while time.monotonic() < end and program()["shown"] == 0:
                if (shot := picture(f"{how}-{len(shots)}")) not in shots:
                    shots.append(shot)
            covers = [rows for rows in map(png_rows, shots) if is_cover(rows)]
            dots = [cover_dots(rows) for rows in covers]
            again = wait_for(lambda: is_seen() and pid_of_program() not in (None, was), 40)
            picture(f"{how}-again")
            n = len(accounts.asked)
            typed(PASSWORD[6:])
            told(cmd="test_key", code=ENTER)
            opened = wait_for(lambda: lock()["stage"] == "open", 5)
            check(f"lock.{how}-in-the-middle-of-a-password", 6 in dots and bool(again) and bool(opened) and accounts.asked[n:] == [PASSWORD],
                  {"pictures": len(shots), "the cover's dots": dots, "started again": bool(again), "opened": bool(opened), "asked": len(accounts.asked) - n})

        # A display that comes just as the program starts: it is told of it before its own connection knows it.
        if lock()["stage"] == "open":
            told(cmd="lock")
            wait_for(lambda: lock()["stage"] == "locked" and is_seen(), SOON)
        os.kill(pid_of_program(), signal.SIGKILL)
        wait_for(lambda: program()["shown"] == 0, 4, 0.005)
        wait_for(lambda: program()["shown"] == 1, SOON, 0.005)
        check("lock.a-display-that-comes-at-its-start", *another_display("second-at-start"))

        # An error that nothing catches, planted where the line for Caps Lock is made (and a question's own).
        places = re.findall(f"([\"`]){MESSAGE}\\1", built)
        for how, error in (("a-render", '(()=>{throw Error("planted")})()'), ("a-timer", f'(setTimeout(()=>{{throw Error("planted")}},100),"{MESSAGE}")')):
            if lock()["stage"] == "open":
                told(cmd="lock")
                wait_for(lambda: lock()["stage"] == "locked" and is_seen(), SOON)
            with open(BUNDLE, "w") as f:
                f.write(re.sub(f"([\"`]){MESSAGE}\\1", lambda m: error if m[1] == '"' else f"`${{{error}}}`", built))
            was = pid_of_program()
            os.kill(was, signal.SIGKILL)
            faulty = wait_for(lambda: is_seen() and pid_of_program() not in (None, was) and pid_of_program(), SOON)
            told(cmd="test_key", code=CAPS)
            # (Well before the compositor ends one that does not answer.)
            ended = wait_for(lambda: pid_of_program() != faulty, 3, 0.005)
            with open(BUNDLE, "w") as f:
                f.write(built)
            told(cmd="test_key", code=CAPS)
            back = wait_for(is_seen, SOON)
            check(f"lock.an-error-in-{how}-ends-it", bool(places) and bool(faulty) and bool(ended) and bool(back), {"places": len(places), "began": bool(faulty), "ended": bool(ended), "back": bool(back)})

        # The microphone's sign (T110): orange while a program records, whichever it is; as it was for a
        # moment when the service stops answering, then gray; and gone when nothing records.
        # (Last: it waits long, and what is typed in the field is not kept for that long.)
        # The bar once it stands still: the program was started again just above, and its signs come one by one.
        def still():
            def same():
                first = bar()
                time.sleep(3)
                return first if is_composed() and bar() == first else None
            return wait_for(same, 30, 0.1)
        without = still()
        picture("recording-before")
        is_amber = lambda p: near(p, (249, 115, 22), 40)
        is_orange = lambda b: sum(map(is_amber, b)) > 30
        uses.tell([{"word": "microphone", "state": "open", "app": "org.example.Recorder", "name": "", "since": 5}])
        recording = comes(is_orange, "recording")
        place = [i for i, p in enumerate(bar()) if is_amber(p)]
        uses.tell(None)
        time.sleep(2)
        held = comes(is_orange)
        gray = bool(wait_for(lambda: is_composed() and not is_orange(bar()) and bar() != without, 10, 0.2))
        picture("recording-not-known")
        grayed = bar()
        uses.tell([])
        over = bool(wait_for(lambda: is_composed() and bar() == without, 40, 0.5))
        # The sign itself, apart from the rest of the bar: whether its gray still stands where it was.
        now = bar()
        stays = sum(near(now[i], grayed[i], 6) for i in place) > len(place) // 2
        picture("recording-over")
        check("lock.the-microphones-sign-is-in-the-bar", without is not None and recording and held and gray and over and not stays,
              {"while one records": recording, "2 s after the service went": held, "later, gray": gray, "with nothing recording": over, "the sign stays": stays})

        # Nothing of the lock is in the log but that it was locked and opened.
        with open(log_path, errors="replace") as f:
            lines = f.read().count("\n")
        found = typed_in_the_log(log_path, work)
        check("lock.no-password-in-the-log", not found, {"lines": lines, **found})
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        uses.stop()
        upower.close()


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
