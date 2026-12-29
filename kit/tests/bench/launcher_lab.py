#!/usr/bin/env python3
"""The launcher's times on this machine, in the session that is on its screen (T972; kit/docs/proposals/
launcher.md, "How it is measured"), with 40 apps and with 500 beside the image's own. One command, as
root, under three minutes:

    python3 launcher_lab.py            or, from another machine: ssh root@MACHINE python3 - < launcher_lab.py

Signed in, the display on, no app open, and nobody at the keyboard. The compositor's control socket must
be on, as in the test image. It prints one table:

- from the key to the refresh that shows the panel, by the compositor's own clock. Where the screen's driver
  answers sooner than a refresh can come, it says so: that is no time on the screen;
- from a letter to the last refresh it changed: the refreshes are counted every 2 ms or so, and the time is
  that much too long at the most. The words are typed twice. The first time no list has shown the apps they
  find: an icon that was not read ahead is the last change. The second time it is the results;
- what the session used of a processor from the apps' coming until all was calm again: their names, their
  icons read by the base's helper, and whatever else the session did meanwhile;
- the memory of the desktop's program at rest, shared out.

It needs root for one thing, a keyboard of its own (/dev/uinput), and is the session's user from then on. It
presses Command-Space and letters, never Return, and a letter only while the panel is open. The apps are
entries that start nothing, in two folders named `launcher-times` in the person's own data folder. They are
gone at the end, on a signal and after LIMIT seconds, and the next run takes away what a killed one left. That
the launcher lists them, and no longer at the end, is seen in its own pictures, which are kept nowhere.

Under a compositor with no screen that was started for tests, it presses by the control socket and needs no
root (desktop/apps/shell-launcher/test/launcher.py, `Desktop`): how it is tried."""
import fcntl, glob, json, os, pwd, random, shutil, signal, socket, stat, statistics, struct, sys, time, zlib

LIMIT = 240
APPS = (40, 500)
OPENINGS = 30
OURS = "launcher-times"
WORDS = ["Disk", "Photo", "Music", "Mail", "Text", "Video", "Color", "Font", "Map", "Task", "Sound", "Web", "Code", "Clock", "Game", "Paint"]
KINDS = ["Viewer", "Editor", "Manager", "Player", "Tools", "Studio", "Browser", "Monitor", "Center", "Recorder"]
# No other app's name has it.
MARK = "zqx"

COMMAND, SPACE = 125, 57
CODES = dict(zip("qwertyuiop", range(16, 26))) | dict(zip("asdfghjkl", range(30, 39))) | dict(zip("zxcvbnm", range(44, 51)))
# linux/uinput.h and linux/input-event-codes.h.
UI_SET_EVBIT, UI_SET_KEYBIT, UI_DEV_SETUP = 0x40045564, 0x40045565, 0x405C5503
UI_DEV_CREATE, UI_DEV_DESTROY, UI_GET_SYSNAME = 0x5501, 0x5502, 0x8040552C
EV_SYN, EV_KEY = 0, 1


class Stop(Exception):
    """Why there are no times."""


def wait_for(what, seconds, step=0.02):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if what():
            return True
        time.sleep(step)
    return False


class Control:
    """The compositor's control socket."""

    def __init__(self, path):
        self.path, self.kept = path, None

    def ask(self, cmd, **more):
        request = json.dumps({"cmd": cmd, **more}).encode() + b"\n"
        # A connection is kept once its answer is read whole: a signal may come in the middle of one, and
        # the clean-up asks too. The compositor closes one that was idle, so there is a second try.
        for connection in (self.kept, None):
            self.kept = None
            try:
                sock, file = connection or self.connect()
                sock.sendall(request)
                if not (line := file.readline()):
                    continue
                answer = json.loads(line)
                if not answer.get("ok"):
                    raise Stop(f"the compositor refuses `{cmd}`: {answer.get('error')}")
                if cmd == "picture":
                    answer["png"] = file.read(answer["bytes"])
                self.kept = sock, file
                return answer
            except OSError:
                pass
        raise Stop("the compositor does not answer")

    def connect(self):
        sock = socket.socket(socket.AF_UNIX)
        sock.settimeout(5)
        sock.connect(self.path)
        return sock, sock.makefile("rb")

    def launcher(self):
        return self.ask("launcher")["launcher"]


class Keyboard:
    """One of the kernel's."""

    def __init__(self):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK | os.O_CLOEXEC)
        fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_KEY)
        # With a whole keyboard's keys, or the system does not take it for one; not the power key (116).
        for code in (*range(1, 112), COMMAND):
            fcntl.ioctl(self.fd, UI_SET_KEYBIT, code)
        fcntl.ioctl(self.fd, UI_DEV_SETUP, struct.pack("<4H80sI", 6, 0x1209, 0x0103, 1, OURS.encode(), 0))
        fcntl.ioctl(self.fd, UI_DEV_CREATE)

    def is_taken_by(self, pid):
        """Whether that process has it open."""
        name = fcntl.ioctl(self.fd, UI_GET_SYSNAME, bytes(64)).split(b"\0")[0].decode()
        devices = {"/dev/input/" + os.path.basename(e) for e in glob.glob(f"/sys/devices/virtual/input/{name}/event*")}
        for link in glob.glob(f"/proc/{pid}/fd/*"):
            try:
                if os.readlink(link) in devices:
                    return True
            except OSError:
                pass
        return False

    def put(self, code, is_down):
        # The kernel gives the events their time.
        os.write(self.fd, struct.pack("@llHHi", 0, 0, EV_KEY, code, int(is_down)) + struct.pack("@llHHi", 0, 0, EV_SYN, 0, 0))

    def close(self):
        fcntl.ioctl(self.fd, UI_DEV_DESTROY)
        os.close(self.fd)


class TestKeys:
    """The control socket's, under a compositor with no screen."""

    def __init__(self, control):
        self.control = control

    def put(self, code, is_down):
        self.control.ask("test_key", code=code, state="press" if is_down else "release")

    def close(self):
        pass


def find_session():
    """The one compositor with a control socket: its socket and its user."""
    folder = "/run/user/*" if os.getuid() == 0 else os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")
    found = [p for p in glob.glob(f"{folder}/*.control") if stat.S_ISSOCK(os.stat(p).st_mode)]
    if len(found) != 1:
        raise Stop(f"{len(found)} compositors with a control socket in {folder}; there must be one")
    return found[0], os.stat(found[0]).st_uid


def become(uid):
    """The session's user, for good."""
    user = pwd.getpwuid(uid)
    os.initgroups(user.pw_name, user.pw_gid)
    os.setresgid(user.pw_gid, user.pw_gid, user.pw_gid)
    os.setresuid(uid, uid, uid)


def desktop_program(uid):
    """The process that draws the bar and the launcher."""
    for folder in glob.glob("/proc/[0-9]*"):
        try:
            if os.stat(folder).st_uid != uid:
                continue
            with open(f"{folder}/cmdline", "rb") as f:
                words = f.read().split(b"\0")
        except OSError:
            continue
        if b"--bundle" in words and any(w.endswith(b"../desktop/apps/shell/dist/app.mjs") for w in words):
            return int(folder.split("/")[2])
    raise Stop("the desktop's program does not run")


def data_folder(pid):
    """Where the desktop's program looks for the person's own apps."""
    with open(f"/proc/{pid}/environ", "rb") as f:
        env = dict(v.split(b"=", 1) for v in f.read().split(b"\0") if b"=" in v)
    own = env.get(b"XDG_DATA_HOME", b"").decode()
    return own if own.startswith("/") else os.path.join(env[b"HOME"].decode(), ".local", "share")


def session_time(pid):
    """What all processes of the session's unit have used, those that ended too, in seconds."""
    with open(f"/proc/{pid}/cgroup") as f:
        unit = next(l.strip().split("::", 1)[1] for l in f if l.startswith("0::"))
    with open(f"/sys/fs/cgroup{unit}/cpu.stat") as f:
        return int(next(l.split()[1] for l in f if l.startswith("usage_usec"))) / 1e6


def processor_time(pid):
    """What that process and those it started have used, in seconds."""
    parents, used = {}, {}
    for path in glob.glob("/proc/[0-9]*/stat"):
        try:
            with open(path) as f:
                rest = f.read().rsplit(")", 1)[1].split()
        except OSError:
            continue
        p = int(path.split("/")[2])
        parents[p], used[p] = int(rest[1]), sum(map(int, rest[11:15]))
    its = {pid}
    while more := {p for p, parent in parents.items() if parent in its} - its:
        its |= more
    return sum(used.get(p, 0) for p in its) / os.sysconf("SC_CLK_TCK")


def memory(pid):
    with open(f"/proc/{pid}/smaps_rollup") as f:
        return next(int(l.split()[1]) for l in f if l.startswith("Pss:")) / 1024


def icon(path, seed):
    """A PNG of 128 by 128, a disk in two colors on nothing."""
    rnd = random.Random(seed)
    a, b = (bytes(rnd.randrange(256) for _ in range(3)) + b"\xff" for _ in range(2))
    rows = b"".join(b"\0" + b"".join((a if x > y else b) if (x - 64) ** 2 + (y - 64) ** 2 < 3600 else b"\0\0\0\0" for x in range(128)) for y in range(128))
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 128, 128, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 1)) + chunk(b"IEND", b""))


class Apps:
    """The entries of a measurement, in the person's own folder."""

    def __init__(self, data):
        self.entries, self.kept = os.path.join(data, "applications", OURS), os.path.join(data, OURS)
        # Folders that are made here go at the end.
        self.made, folder = [], os.path.dirname(self.entries)
        while not os.path.isdir(folder):
            self.made.append(folder)
            folder = os.path.dirname(folder)
        os.makedirs(os.path.dirname(self.entries), exist_ok=True)

    def install(self, n):
        self.remove()
        new = os.path.join(self.kept, "entries")
        os.makedirs(new)
        for i in range(n):
            name = f"{WORDS[i % len(WORDS)]} {KINDS[i // len(WORDS) % len(KINDS)]}" + (f" {i // 160 + 1}" if i >= 160 else "")
            picture = os.path.join(self.kept, f"{i}.png")
            icon(picture, i)
            with open(os.path.join(new, f"org.example.App{i}.desktop"), "w") as f:
                f.write(f"[Desktop Entry]\nType=Application\nName={name if i else MARK.title()}\nExec=/bin/true\nIcon={picture}\n")
        os.rename(new, self.entries)

    def remove(self):
        for folder in (self.entries, self.kept):
            if os.path.isdir(folder):
                shutil.rmtree(folder)

    def close(self):
        self.remove()
        for folder in self.made:
            try:
                os.rmdir(folder)
            except OSError:
                break  # something else is in it by now


class Launcher:
    def __init__(self, control, keys):
        self.control, self.keys, self.held = control, keys, set()
        info = control.ask("info")
        self.backend, self.output = info["backend"], info["output"]
        self.has_screen = not self.backend.startswith("headless")

    def refreshes(self):
        frames = self.control.ask("frames")["frames"]
        return frames["flips"] if self.has_screen else frames["drawn"]

    def put(self, code, is_down):
        if is_down:
            self.held.add(code)
        self.keys.put(code, is_down)
        if not is_down:
            self.held.discard(code)

    def chord(self):
        self.put(COMMAND, True)
        self.put(SPACE, True)
        time.sleep(0.01)
        self.put(SPACE, False)
        self.put(COMMAND, False)

    def leave(self):
        """The panel closed, wherever the script was: a key that is down does nothing when it is pressed."""
        for code in list(self.held):
            self.put(code, False)
        time.sleep(0.3)  # what was pressed last is done by then
        self.close()

    def open(self):
        """Opens the panel: the milliseconds from the key to the refresh that shows it."""
        before = self.control.launcher()
        if before["open"] or not before["ready"]:
            raise Stop(f"the panel cannot be opened: {before}")
        self.chord()
        if not wait_for(lambda: self.control.launcher()["shown_us"] != before["shown_us"], 3, 0.01):
            raise Stop(f"Command-Space did not show the panel: {self.control.launcher()}")
        return self.control.launcher()["shown_us"][-1] / 1000

    def close(self):
        if self.control.launcher()["open"]:
            self.chord()
        if not wait_for(lambda: (lambda l: l["ready"] and not l["open"])(self.control.launcher()), 5):
            raise Stop(f"the panel does not close: {self.control.launcher()}")

    def wait_for_the_clock(self):
        """Past the minute's start if it is near: the bar's clock changes there, and would be taken for the letter's."""
        left = 60 - time.time() % 60
        if left < 0.6:
            time.sleep(left + 0.3)

    def type(self, letter, quiet=0.15, most=2.0):
        """Types a letter: the milliseconds to the last refresh it changed, once none came for `quiet`."""
        if not self.control.launcher()["open"]:
            raise Stop("the panel closed by itself; no letter was typed")
        self.wait_for_the_clock()
        seen, last, is_down = self.refreshes(), None, True
        start = time.monotonic()
        self.put(CODES[letter], True)
        while (now := time.monotonic()) - start < most and (last is None or now - last < quiet):
            n = self.refreshes()
            if n != seen:
                seen, last = n, time.monotonic()
            if is_down and now - start > 0.03:
                self.put(CODES[letter], False)
                is_down = False
            time.sleep(0.001)
        if is_down:
            self.put(CODES[letter], False)
        return None if last is None else (last - start) * 1000

    def results(self):
        """The panel's lower part with MARK typed, as the compositor draws it: no field, no caret."""
        self.open()
        time.sleep(0.3)
        for letter in MARK:
            self.type(letter)
        time.sleep(0.3)
        (w, h), scale = self.output["size"], self.output["scale"]
        area = [round(v) for v in (w / 2 - 260 * scale, h / 2 - 180 * scale, 520 * scale, 410 * scale)]
        png = self.control.ask("picture", rect=area)["png"]
        self.close()
        return png

    def times(self):
        """From the key; what the compositor draws a frame in; from a first letter and from a later one, with the
        icons there; the same with icons still to come."""
        shown = []
        for _ in range(OPENINGS):
            time.sleep(random.uniform(0.1, 0.15))  # anywhere in a frame, and after the closing's
            shown.append(self.open())
            time.sleep(0.15)
            self.close()
        drawn = [us / 1000 for _, us in self.control.ask("frames")["frames"]["recent"]]
        letters = []
        for _ in range(2):
            first, later = [], []
            for word in WORDS:
                time.sleep(0.1)
                self.open()
                time.sleep(0.3)
                took = [self.type(c) for c in word.lower()]
                first += took[:1]
                later += took[1:]
                self.close()
            letters = [first, later, *letters]
        return shown, drawn, *letters


def at_rest(pid):
    """Once the desktop's program has nothing left to do."""
    time.sleep(3)  # an app is seen, and its icon begun, within that
    end, before, calm = time.monotonic() + 60, processor_time(pid), 0
    while calm < 3:
        if time.monotonic() > end:
            raise Stop("the desktop's program is never at rest")
        time.sleep(0.5)
        now = processor_time(pid)
        calm = calm + 1 if now - before <= 0.03 else 0
        before = now


def spread(ms):
    told = sorted(m for m in ms if m is not None)
    if not told:
        return "nothing seen"
    s = f"{statistics.median(told):.1f} / {told[int(len(told) * 0.95)]:.1f} / {told[-1]:.1f} ms"
    return s if len(told) == len(ms) else f"{s} ({len(ms) - len(told)} not seen)"


def measure(launcher, apps, pid):
    """The table's columns, and what is said over it."""
    openings, notes = launcher.control.launcher()["openings"], []
    was = launcher.refreshes()
    time.sleep(3)
    alone = (launcher.refreshes() - was) / 3
    notes.append(f"With nothing going on the screen is drawn {alone:.1f} times a second" + (": SOMETHING ELSE DRAWS, so the letters' times are not to be used." if alone > 4 else "."))
    cold = launcher.open()
    launcher.close()
    notes.append(f"The first opening since the session started took {cold:.1f} ms." if openings == 0 else f"The panel had been opened {openings} times before, so its first opening is not here.")
    with_none = launcher.results()
    if launcher.results() != with_none:
        raise Stop("two pictures of the same results differ: something draws over the panel")
    columns, frame, is_early = [], 1e6 / launcher.output["refresh_mhz"], False
    for n in APPS:
        apps.remove()
        at_rest(pid)
        used = session_time(pid)
        apps.install(n)
        at_rest(pid)
        used = session_time(pid) - used
        if launcher.results() == with_none:
            raise Stop(f"the launcher does not list the {n} apps")
        times = launcher.times()
        at_rest(pid)
        columns.append([*map(spread, times), f"{used:.1f} s", f"{memory(pid):.0f} MB"])
        # The key comes at any moment of a refresh, so half of the openings wait for more than half of one.
        is_early |= statistics.median(times[0]) < frame / 2
    apps.close()
    at_rest(pid)
    if launcher.results() != with_none:
        raise Stop("the apps are removed, and the launcher still lists them")
    if is_early:
        notes.append("THIS SCREEN'S DRIVER ANSWERS SOONER THAN A REFRESH CAN COME, so these times, the letters' too, are to its answer and not to the screen.")
    notes.append("The apps are gone again, from the disk and from the launcher.")
    return columns, notes


def on_signals(what):
    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP, signal.SIGALRM):
        signal.signal(number, what)


def main():
    on_signals(lambda n, _: sys.exit(f"launcher_lab.py: ended by {signal.Signals(n).name}"))
    signal.alarm(LIMIT)
    keys = launcher = apps = None
    try:
        path, uid = find_session()
        control = Control(path)
        info = control.ask("info")
        if info["backend"].startswith("headless"):
            keys = TestKeys(control)
        elif os.getuid() != 0:
            raise Stop("it needs root, for a keyboard of its own")
        else:
            keys = Keyboard()
            if not wait_for(lambda: keys.is_taken_by(info["pid"]), 10, 0.2):
                raise Stop("the compositor did not take the keyboard; nothing was pressed")
            become(uid)
            time.sleep(1)
        if not control.launcher()["surface"]:
            raise Stop("this desktop has no launcher (it is in main since b6fe0bf4e)")
        pid = desktop_program(uid)
        launcher = Launcher(control, keys)
        apps = Apps(data_folder(pid))
        apps.remove()
        at_rest(pid)
        columns, notes = measure(launcher, apps, pid)
        (w, h), hz = launcher.output["size"], launcher.output["refresh_mhz"] / 1000
        print(f"The launcher's times (T972), {time.strftime('%Y-%m-%d %H:%M')}, {launcher.backend}")
        print(f"{w} x {h} at scale {launcher.output['scale']:g}, {hz:.1f} Hz: one frame is {1000 / hz:.1f} ms. The median / the 95th percentile / the most.\n")
        rows = [f"From the key to the refresh that shows the panel, {OPENINGS} times", "The compositor draws one frame, the last 64",
                *(f"From a {which} letter to its {what}, {n} times" for what in ("results", "last change, the first time those apps are found")
                  for which, n in (("first", len(WORDS)), ("later", sum(map(len, WORDS)) - len(WORDS)))),
                "Processor time from the apps' coming until all was calm", "The desktop's program at rest"]
        print("| | " + " | ".join(f"{n} apps" for n in APPS) + " |\n|" + " --- |" * (len(APPS) + 1))
        for row, cells in zip(rows, zip(*columns)):
            print(f"| {row} | " + " | ".join(cells) + " |")
        print("\n" + "\n".join(notes))
    except Stop as why:
        sys.exit(f"launcher_lab.py: no times: {why}")
    finally:
        on_signals(signal.SIG_IGN)
        try:
            if apps:
                apps.close()
            if launcher:
                launcher.leave()
        except Stop as why:
            print(f"launcher_lab.py: {why}", file=sys.stderr)
        finally:
            if keys:
                keys.close()


if __name__ == "__main__":
    main()
