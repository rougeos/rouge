#!/usr/bin/env python3
"""What the first opening of a part of the desktop costs on this machine when the graphics driver has
nothing kept, and when it has (T1046). One command, as root, under two minutes, on an image with the
compositor's control socket (the test image):

    python3 first_opening_lab.py       or, from another machine: ssh root@MACHINE python3 - < first_opening_lab.py

Signed in, unlocked, the screen on, no app open, nobody at the keyboard: it looks first, and else says
so and changes nothing.

What happens on the screen, in this order, done twice (first with nothing kept, then with what the first
time kept):
  1. the menu bar, the dock and the launcher go away for a second or two and come back (the desktop's
     program is ended; the compositor starts it again);
  2. the launcher opens (Command-Space) and closes;
  3. the system menu opens (Control-Escape);
  4. the Control Center opens in its place (the Left arrow) and closes (Escape);
  5. the volume's pill shows (volume down, then up), and the volume is set back to what it was;
  6. a Settings window opens, and is ended.
It never presses Return. The dock's menus are not opened: no key opens them.

The kept drawing programs of the signed-in account are not lost: their folders are renamed beside
themselves (`NAME.first-opening-kept`), the measurement makes folders of its own, and at the end those are
removed and the renames are undone. So also on a signal and after LIMIT seconds. What a killed run left is
put back by the next one before anything else.

It needs root for one thing, a keyboard of its own (/dev/uinput), and is the session's user from then on.
A row that could not be read says why in place of its figures.

The figures of a real machine go by message, never into a file of the repository.

Under a compositor with no screen that was started for tests it presses by the control socket and needs
no root, which is how it is tried."""
import fcntl, glob, json, os, pwd, shutil, signal, socket, stat, struct, subprocess, sys, tempfile, time

LIMIT = 115
ASIDE = ".first-opening-kept"
# The folders the renderer, Mesa and Nvidia's driver keep their programs in, under XDG_CACHE_HOME.
PROGRAMS = ("rune", "mesa_shader_cache", "mesa_shader_cache_db", "mesa_shader_cache_sf", "nvidia")
SETTINGS = "com.rougeos.Settings"
# What a program of the session is started with, of what the desktop's program has (the compositor's own list,
# shell.rs `PASSED`). Never WAYLAND_SOCKET: it is the desktop's own connection, and no child can use it.
SESSION = ("HOME", "USER", "LOGNAME", "PATH", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "XDG_SESSION_ID", "XDG_SEAT", "XDG_CURRENT_DESKTOP",
           "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "XDG_DATA_DIRS", "XDG_STATE_HOME", "LANG", "LANGUAGE", "PANGO_LANGUAGE",
           "KIT_LANG", "TZ", "DBUS_SESSION_BUS_ADDRESS")

ESC, CTRL, SPACE, LEFT, VOLUME_DOWN, VOLUME_UP, COMMAND = 1, 29, 57, 105, 114, 115, 125
# linux/uinput.h and linux/input-event-codes.h.
UI_SET_EVBIT, UI_SET_KEYBIT, UI_DEV_SETUP = 0x40045564, 0x40045565, 0x405C5503
UI_DEV_CREATE, UI_DEV_DESTROY, UI_GET_SYSNAME = 0x5501, 0x5502, 0x8040552C
EV_SYN, EV_KEY = 0, 1


class Stop(Exception):
    """Why there are no times."""


def wait_for(what, seconds, step=0.02):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if value := what():
            return value
        time.sleep(step)
    return None


class Control:
    """The compositor's control socket, a connection a question."""

    def __init__(self, path):
        self.path = path

    def ask(self, cmd):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(5)
            s.connect(self.path)
            s.sendall(json.dumps({"cmd": cmd}).encode() + b"\n")
            answer = json.loads(s.makefile("rb").readline())
        if not answer.get("ok"):
            raise Stop(f"the compositor refuses `{cmd}`: {answer.get('error')}")
        return answer


class Keyboard:
    """One of the kernel's."""

    def __init__(self):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK | os.O_CLOEXEC)
        fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_KEY)
        # With a whole keyboard's keys, or the system does not take it for one; not the power key (116).
        for code in (*range(1, 116), COMMAND):
            fcntl.ioctl(self.fd, UI_SET_KEYBIT, code)
        fcntl.ioctl(self.fd, UI_DEV_SETUP, struct.pack("<4H80sI", 6, 0x1209, 0x0103, 1, b"first-opening", 0))
        fcntl.ioctl(self.fd, UI_DEV_CREATE)

    def is_taken_by(self, pid):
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
        os.write(self.fd, struct.pack("@llHHi", 0, 0, EV_KEY, code, int(is_down)) + struct.pack("@llHHi", 0, 0, EV_SYN, 0, 0))

    def close(self):
        fcntl.ioctl(self.fd, UI_DEV_DESTROY)
        os.close(self.fd)


class TestKeys:
    """The control socket's, under a compositor with no screen."""

    def __init__(self, control):
        self.control = control

    def put(self, code, is_down):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(5)
            s.connect(self.control.path)
            s.sendall(json.dumps({"cmd": "test_key", "code": code, "state": "press" if is_down else "release"}).encode() + b"\n")
            if not json.loads(s.makefile("rb").readline()).get("ok"):
                raise Stop("the compositor refuses the test key")

    def close(self):
        pass


# ------------------------------------------------------------------ the session

def find_session():
    folder = "/run/user/*" if os.getuid() == 0 else os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")
    found = [p for p in glob.glob(f"{folder}/*.control") if stat.S_ISSOCK(os.stat(p).st_mode)]
    if len(found) != 1:
        raise Stop(f"{len(found)} compositors with a control socket in {folder}; there must be one")
    return found[0], os.stat(found[0]).st_uid


def become(uid):
    user = pwd.getpwuid(uid)
    os.initgroups(user.pw_name, user.pw_gid)
    os.setresgid(user.pw_gid, user.pw_gid, user.pw_gid)
    os.setresuid(uid, uid, uid)


def processes(ends):
    """This user's processes that were started with a bundle whose path ends so."""
    found = set()
    for folder in glob.glob("/proc/[0-9]*"):
        try:
            if os.stat(folder).st_uid != os.getuid():
                continue
            with open(f"{folder}/cmdline", "rb") as f:
                words = f.read().split(b"\0")
        except OSError:
            continue
        if b"--bundle" in words and any(w.endswith(ends) for w in words):
            found.add(int(folder.split("/")[2]))
    return found


def desktop_program():
    return next(iter(processes(b"apps/shell/dist/app.mjs")), None)


def environment(pid):
    with open(f"/proc/{pid}/environ", "rb") as f:
        return dict(v.decode(errors="replace").split("=", 1) for v in f.read().split(b"\0") if b"=" in v)


def processor_ms(pid):
    with open(f"/proc/{pid}/stat") as f:
        rest = f.read().rsplit(")", 1)[1].split()
    return (int(rest[11]) + int(rest[12])) * 1000 // os.sysconf("SC_CLK_TCK")


def is_screen_on():
    states = []
    for status in glob.glob("/sys/class/drm/card*-*/status"):
        with open(status) as f, open(os.path.join(os.path.dirname(status), "dpms")) as d:
            if f.read().strip() == "connected":
                states.append(d.read().strip())
    return "On" in states


# ------------------------------------------------------------------ the kept programs

def programs(cache):
    """How many files the folders hold, their indexes aside."""
    return sum(f not in ("index", "marker") for name in PROGRAMS for _, _, files in os.walk(os.path.join(cache, name)) for f in files)


def move_aside(cache):
    moved = []
    for name in PROGRAMS:
        path = os.path.join(cache, name)
        if os.path.isdir(path):
            os.rename(path, path + ASIDE)
            moved.append(name)
    return moved


def put_back(cache, made):
    """The folders set aside, in their places again. `made`: the measurement's own are removed too where
    nothing was set aside for them, as there was none of that name before."""
    for name in PROGRAMS:
        path = os.path.join(cache, name)
        is_aside = os.path.isdir(path + ASIDE)
        if not is_aside and name not in made:
            continue
        # The one that stands there goes first: renamed away in one step, so that the person's can take its
        # place even where the program still writes into it.
        if os.path.isdir(path):
            os.rename(path, path + ".first-opening-made")
        if is_aside:
            os.rename(path + ASIDE, path)
        shutil.rmtree(path + ".first-opening-made", ignore_errors=True)


# ------------------------------------------------------------------ the measurement

class Session:
    def __init__(self, control, keys, cache):
        self.control, self.keys, self.cache, self.held = control, keys, cache, set()
        self.has_screen = not control.ask("info")["backend"].startswith("headless")

    def refreshes(self):
        frames = self.control.ask("frames")["frames"]
        return frames["flips"] if self.has_screen else frames["drawn"]

    def put(self, code, is_down):
        (self.held.add if is_down else self.held.discard)(code)
        self.keys.put(code, is_down)

    def tap(self, code, held=None):
        if held:
            self.put(held, True)
        self.put(code, True)
        time.sleep(0.02)
        self.put(code, False)
        if held:
            self.put(held, False)

    def release(self):
        for code in list(self.held):
            self.put(code, False)

    def width(self):
        return self.control.ask("desktop_corners")["desktop_corners"]["area"]["width"]

    def watch(self, pid, act, quiet=0.6, most=8.0):
        """`act`, then every refresh until none came for `quiet` seconds: the milliseconds to the first and
        the last, the longest time between two, the program's processor time and the programs it kept."""
        used, kept, seen = processor_ms(pid), programs(self.cache), self.refreshes()
        start = time.monotonic()
        act()
        first = last = None
        gap = 0.0
        while (now := time.monotonic()) - start < most and (now - (last or start) < quiet or (last is None and now - start < 2)):
            n = self.refreshes()
            if n != seen:
                seen = n
                if last is not None:
                    gap = max(gap, now - last)
                first, last = first or now, now
            time.sleep(0.002)
        ms = lambda t: None if t is None else round((t - start) * 1000)
        return {"first": ms(first), "last": ms(last), "gap": round(gap * 1000), "processor": processor_ms(pid) - used, "programs": programs(self.cache) - kept}

    def at_rest(self, pid):
        end, before, calm = time.monotonic() + 20, processor_ms(pid), 0
        while calm < 4:
            if time.monotonic() > end:
                return
            time.sleep(0.25)
            now = processor_ms(pid)
            calm, before = (calm + 1 if now - before <= 20 else 0), now

    def start_again(self):
        """Ends the desktop's program once and times what the compositor starts in its place."""
        old = desktop_program()
        began = time.monotonic()
        os.kill(old, signal.SIGTERM)
        new = wait_for(lambda: (p := desktop_program()) and p != old and p, 15, 0.05)
        if not new:
            raise Stop("the desktop's program did not come again")
        if not wait_for(lambda: self.control.ask("launcher")["launcher"]["ready"], 30, 0.01):
            raise Stop("the launcher was not ready again")
        ready = round((time.monotonic() - began) * 1000)
        self.at_rest(new)
        return new, {"last": ready, "processor": processor_ms(new), "programs": programs(self.cache)}

    def settings(self, pid, env):
        """A window of Settings, and its end; or why it was not read, in words. The window's own programs are
        the app's, kept elsewhere: what is read is the desktop's answer to a first window."""
        folders = env.get("XDG_DATA_DIRS", "/usr/share").split(":")
        entry = next((p for folder in folders if os.path.exists(p := f"{folder}/applications/{SETTINGS}.desktop")), None)
        if not entry:
            return f"no {SETTINGS}.desktop in XDG_DATA_DIRS"
        ends = b"apps/settings/dist/app.mjs"
        before, seen = processes(ends), set()
        is_mapped = lambda: any(w.get("mapped") for w in self.control.ask("windows")["windows"])
        # What the app says goes to a file, for its last line where no window comes.
        with tempfile.TemporaryFile() as said:
            def launch():
                subprocess.Popen(["gio", "launch", entry], env=env, stdin=subprocess.DEVNULL, stdout=said, stderr=said)

            def has_window():
                seen.update(processes(ends) - before)
                return is_mapped()

            try:
                began = time.monotonic()
                row = self.watch(pid, launch, quiet=1.5, most=10)
                if wait_for(has_window, 8, 0.1):
                    return row
                waited = round(time.monotonic() - began)
                state = "still runs" if processes(ends) - before else "had ended" if seen else "was never seen"
                said.seek(0)
                lines = said.read().decode(errors="replace").split("\n")
                last = next((l.strip() for l in reversed(lines) if l.strip()), "it said nothing")
                return f"no window within {waited} s; its program {state}; last said: {cell(last)}"
            except OSError as why:
                return f"`gio` could not be run: {why.strerror}"
            finally:
                for p in processes(ends) - before:
                    os.kill(p, signal.SIGTERM)
                wait_for(lambda: not is_mapped(), 5, 0.1)

    def volume(self, pid, env):
        """The volume's pill, or why it was not read, in words."""
        def wpctl(*words):
            return subprocess.run(["wpctl", *words], env=env, capture_output=True, text=True, timeout=5, check=True).stdout

        try:
            was = wpctl("get-volume", "@DEFAULT_AUDIO_SINK@").split()
        except OSError:
            return "no sound output: there is no `wpctl` here"
        except subprocess.CalledProcessError as why:
            return f"no sound output: {cell(why.stderr) or 'wpctl failed'}"
        except subprocess.TimeoutExpired:
            return "no sound output: wpctl did not answer within 5 s"
        try:
            def keys():
                self.tap(VOLUME_DOWN)
                self.tap(VOLUME_UP)

            return self.watch(pid, keys, quiet=2.0)
        finally:
            wpctl("set-volume", "@DEFAULT_AUDIO_SINK@", was[1])
            wpctl("set-mute", "@DEFAULT_AUDIO_SINK@", "1" if "[MUTED]" in was else "0")

    def round(self):
        pid, start = self.start_again()
        env = {k: v for k, v in environment(pid).items() if k in SESSION}
        rows = {"the desktop's start (to the launcher ready)": start}
        rows["launcher"] = self.watch(pid, lambda: self.tap(SPACE, held=COMMAND))
        self.tap(SPACE, held=COMMAND)
        self.at_rest(pid)
        rows["system menu"] = self.watch(pid, lambda: self.tap(ESC, held=CTRL))
        width = self.width()
        row = self.watch(pid, lambda: self.tap(LEFT))
        rows["Control Center"] = row if self.width() < width else "the desktop's area did not narrow: it did not open"
        self.tap(ESC)
        self.at_rest(pid)
        rows["volume pill"] = self.volume(pid, env)
        self.at_rest(pid)
        rows["first window (Settings)"] = self.settings(pid, env)
        self.at_rest(pid)
        return rows


def cell(text):
    """Words that fit a cell of the table: one line, not long."""
    return " ".join(text.split()).replace("|", "/")[:160]


def table(cold, kept):
    print("ms, nothing kept / kept. first and last: the refresh after the key; gap: the longest wait between two;")
    print("processor: of the desktop's program; programs: what the driver and the renderer kept meanwhile.\n")
    print("| | first | last | gap | processor | programs |\n|" + " --- |" * 6)
    for name in cold:
        a, b = cold[name], kept[name]
        # A row that was not read is its reason, in words.
        if whys := [f"{when}: {row}" for when, row in (("nothing kept", a), ("kept", b)) if isinstance(row, str)]:
            why = a if a == b else "; ".join(whys)
            print(f"| {name} | not read: {why} | | | | |")
            continue
        cells = [f"{a.get(k, '')} / {b.get(k, '')}" if k in a else "" for k in ("first", "last", "gap", "processor", "programs")]
        print(f"| {name} | " + " | ".join(cells) + " |")


def on_signals(what):
    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP, signal.SIGALRM):
        signal.signal(number, what)


def main():
    on_signals(lambda n, _: sys.exit(f"first_opening_lab.py: ended by {signal.Signals(n).name}"))
    signal.alarm(LIMIT)
    keys = session = cache = None
    made = []
    try:
        path, uid = find_session()
        control = Control(path)
        info = control.ask("info")
        is_headless = info["backend"].startswith("headless")
        if is_headless:
            keys = TestKeys(control)
        elif os.getuid() != 0:
            raise Stop("it needs root, for a keyboard of its own")
        else:
            keys = Keyboard()
            if not wait_for(lambda: keys.is_taken_by(info["pid"]), 10, 0.2):
                raise Stop("the compositor did not take the keyboard; nothing was pressed")
            become(uid)
        pid = desktop_program()
        if not pid:
            raise Stop("the desktop's program does not run")
        env = environment(pid)
        folder = env.get("XDG_CACHE_HOME") or os.path.join(env["HOME"], ".cache")
        # First of all what a killed run left aside.
        if any(os.path.isdir(os.path.join(folder, name + ASIDE)) for name in PROGRAMS):
            put_back(folder, [])
            print("first_opening_lab.py: put back what an earlier run left aside", file=sys.stderr)
        lock = control.ask("lock_state")["lock"]
        if lock["stage"] != "open":
            raise Stop("the screen is locked; nothing was changed")
        if not is_headless and not is_screen_on():
            raise Stop("the screen is not on; nothing was changed")
        if any(w.get("mapped") for w in control.ask("windows")["windows"]):
            raise Stop("an app is open; nothing was changed")
        cache = folder
        missing = [name for name in ("rune", "mesa_shader_cache") if not os.path.isdir(os.path.join(cache, name))]
        session = Session(control, keys, cache)
        move_aside(cache)
        made = list(PROGRAMS)
        cold = session.round()
        kept = session.round()
        (w, h) = info["output"]["size"]
        print(f"First openings (T1046), {time.strftime('%Y-%m-%d %H:%M')}, {info['backend']}, {info.get('renderer')}, {w} x {h}")
        if missing:
            print(f"There was no {', '.join(missing)} folder before: nothing was set aside for it.")
        table(cold, kept)
    except Stop as why:
        sys.exit(f"first_opening_lab.py: no times: {why}")
    finally:
        on_signals(signal.SIG_IGN)
        try:
            if session:
                session.release()
        finally:
            if cache and made:
                put_back(cache, made)
            if keys:
                keys.close()


if __name__ == "__main__":
    main()
