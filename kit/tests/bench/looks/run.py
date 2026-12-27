#!/usr/bin/env python3
"""Four times that only a machine with a graphics card can say (T2213), on the TEST image, as root:

    python3 -I run.py            the readings, under 5 minutes; the result is out/result.txt
    python3 -I run.py restore    after a run that was killed: puts back what it left

What it changes, and puts back, also when it is stopped: the kept drawing programs of the test person are
moved aside and back (never deleted; the ones its own starts made are removed); their session is ended and
started 12 times; rouge-dev-apps.service is masked for the run and Files' unit has a drop-in; apps are opened and ended; a keyboard of the
kernel and a kernel trace of one thread come and go. Root does the last two and the session, no more.

It refuses, before it touches anything, when an app is open, the screen is off or locked, or the session is
not the test account's alone. See README.md."""
import contextlib, glob, json, os, pwd, re, shutil, signal, statistics, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import launcher_lab as lab  # noqa: E402

PERSON = "dev"
LIMIT = 290
TURNS = 5  # without the kept programs, and with them
STARTS = 20
SCROLL_S, SCROLL_SKIP_S = 8.0, 2.0
# A sleep of the drawing thread shorter than this does not end a stretch of work.
SHORT_SLEEP_S = 0.002
TRACE = "/sys/kernel/tracing/instances/looks"
DEV_APPS = "rouge-dev-apps.service"
FILES_UNIT = "app-com.rougeos.Files.service"
# As the person: says when it asks, and then asks the session bus to start Files.
ASK_FILES = ("import subprocess,time;print(time.time(),flush=True);subprocess.run(['/usr/bin/gdbus','call','--session',"
             "'--timeout','30','--dest','com.rougeos.Files','--object-path','/com/rougeos/Files','--method',"
             "'org.freedesktop.Application.Activate','@a{sv} {}'],stdout=subprocess.DEVNULL)")
KIT = "/usr/lib/rouge/kit"


class Stop(lab.Stop):
    pass


def stretches(trace, tid):
    """From the kernel's sched_switch lines: the longest time the thread worked without a real sleep, ms."""
    line = re.compile(r" (\d+\.\d+): sched_switch: .*?prev_pid=(\d+) prev_prio=\d+ prev_state=(\S+) ==> .*?next_pid=(\d+)")
    longest, began, left = 0.0, None, None  # left: when it went to sleep
    for found in filter(None, map(line.search, trace.splitlines())):
        t, prev, state, after = float(found[1]), int(found[2]), found[3], int(found[4])
        if after == tid:
            if began is None or (left is not None and t - left >= SHORT_SLEEP_S):
                began = t
            left = None
        elif prev == tid and began is not None:
            longest = max(longest, t - began)
            left = None if state.startswith("R") else t
    return longest * 1000


class Machine:
    """What differs between the test PC and a trial under a compositor with no screen (trial.py)."""

    out = os.path.join(HERE, "out")

    def __init__(self):
        self.uid = self.gid = None

    def commit(self):
        """What the pack was made from."""
        with self.root(), open(os.path.join(HERE, "commit")) as f:
            return f.read().strip()

    # --- who does what ----------------------------------------------------------------

    @contextlib.contextmanager
    def root(self):
        os.seteuid(0)
        os.setegid(0)
        try:
            yield
        finally:
            os.setegid(self.gid)
            os.seteuid(self.uid)

    def as_person(self, *cmd):
        """The command as that account, in their session's service manager's runtime folder."""
        return ["setpriv", f"--reuid={self.uid}", f"--regid={self.gid}", "--init-groups", "--",
                "env", f"XDG_RUNTIME_DIR=/run/user/{self.uid}", f"HOME={self.home}", *cmd]

    def run(self, cmd, limit=90):
        with self.root():
            done = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
        if done.returncode:
            # Not what it printed: that may name the machine's hardware.
            raise Stop(f"`{' '.join(c for c in cmd if not c.startswith(('--re', 'XDG', 'HOME')))}` ended with {done.returncode}")
        return done.stdout

    # --- the session ----------------------------------------------------------------

    def find(self):
        """The session to measure. Refuses, before anything is touched, what is not a test machine at rest."""
        if os.getuid() != 0:
            raise Stop("it needs root")
        path, uid = lab.find_session()
        person = pwd.getpwuid(uid)
        if person.pw_name != PERSON:
            raise Stop("the session is not the test account's")
        self.uid, self.gid, self.home = uid, person.pw_gid, person.pw_dir
        for line in subprocess.run(["loginctl", "list-sessions", "--no-legend"], capture_output=True, text=True, check=True).stdout.split("\n"):
            words = line.split()
            if not words:
                continue
            said = subprocess.run(["loginctl", "show-session", words[0], "-p", "User", "-p", "Type", "-p", "Class"],
                                  capture_output=True, text=True, check=True).stdout
            has = dict(v.split("=", 1) for v in said.split())
            if has.get("Class") == "user" and has.get("Type") in ("wayland", "x11") and int(has["User"]) != uid:
                raise Stop("another person is signed in at the screen")
        if os.path.exists(f"/run/systemd/system/rouge-session@{PERSON}.service.d/50-rouge-session.conf"):
            raise Stop("the session was started with settings of its own, which a new start would lose")
        if not any(open(f).read().strip() == "On" for f in glob.glob("/sys/class/drm/card*-*/dpms")):
            raise Stop("the screen is off")
        self.refuse_busy(lab.Control(path))
        os.setegid(self.gid)
        os.seteuid(self.uid)

    def refuse_busy(self, control):
        if control.ask("lock_state")["lock"]["stage"] != "open":
            raise Stop("the screen is locked")
        if windows := control.ask("windows")["windows"]:
            raise Stop(f"{len(windows)} windows are open; close every app first")

    def session_stop(self):
        self.run(["rouge-session", "stop", PERSON])

    def session_start(self):
        self.run(["rouge-session", "start", PERSON])

    def mask_dev_apps(self, is_masked):
        """The dev image opens two windows at each start: not while we measure."""
        self.run(self.as_person("systemctl", "--user", "--quiet", "mask" if is_masked else "unmask", "--runtime", DEV_APPS))

    def is_masked(self):
        return os.path.islink(f"/run/user/{self.uid}/systemd/user/{DEV_APPS}")

    def control(self):
        if not lab.wait_for(lambda: len(glob.glob(f"/run/user/{self.uid}/*.control")) == 1, 30, 0.1):
            raise Stop("the session has no control socket")
        return lab.Control(glob.glob(f"/run/user/{self.uid}/*.control")[0])

    def keyboard(self):
        with self.root():
            return lab.Keyboard()

    def take_keyboard(self, keys, control):
        pid = control.ask("info")["pid"]
        with self.root():
            if not lab.wait_for(lambda: keys.is_taken_by(pid), 10, 0.2):
                raise Stop("the compositor did not take the keyboard")

    def desktop_pid(self):
        return lab.desktop_program(self.uid)

    def cache_places(self):
        """Every folder where drawing programs are kept, there now or not."""
        with open(f"/proc/{self.desktop_pid()}/environ", "rb") as f:
            env = dict(v.split(b"=", 1) for v in f.read().split(b"\0") if b"=" in v)
        cache = env.get(b"XDG_CACHE_HOME", b"").decode() or os.path.join(self.home, ".cache")
        names = ("rune/pipeline-cache", "mesa_shader_cache", "mesa_shader_cache_db", "nvidia")
        return [os.path.join(cache, n) for n in names] + [os.path.join(self.home, ".nv")]

    # --- the trace ----------------------------------------------------------------

    def trace_start(self, tid):
        with self.root():
            os.makedirs(TRACE, exist_ok=True)
            for name, value in (("tracing_on", "0"), ("trace_clock", "mono"), ("buffer_size_kb", "8192"),
                                ("events/sched/sched_switch/filter", f"prev_pid == {tid} || next_pid == {tid}"),
                                ("events/sched/sched_switch/enable", "1"), ("trace", ""), ("tracing_on", "1")):
                with open(f"{TRACE}/{name}", "w") as f:
                    f.write(value)

    def trace_stop(self):
        with self.root():
            with open(f"{TRACE}/tracing_on", "w") as f:
                f.write("0")
            with open(f"{TRACE}/trace") as f:
                return f.read()

    def trace_remove(self):
        with self.root():
            if os.path.isdir(TRACE):
                os.rmdir(TRACE)

    # --- apps ----------------------------------------------------------------

    def in_manager(self, *cmd):
        """Run by root as a transient unit of the person's manager: their bus refuses one asked through setpriv."""
        return ["systemd-run", "--user", "-M", f"{PERSON}@", "--quiet", "--collect", "--pipe", "--expand-environment=no", *cmd]

    def start_app(self, unit, env, words):
        """An app of the pack as a transient unit of the person's manager; its lines come back."""
        cmd = self.in_manager("--slice=app.slice", f"--unit={unit}", *(f"--setenv={k}={v}" for k, v in env.items()), "--", *words)
        with self.root():
            return subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace")

    def stop_app(self, unit, process):
        self.run(self.as_person("systemctl", "--user", "stop", unit), 30)
        process.wait(20)

    # --- Files, through its own unit -------------------------------------------------

    def files_traced(self, is_on):
        """Files' unit says its launch times, by a drop-in that lives in the person's runtime folder."""
        folder = f"{self.runtime_dir()}/systemd/user/{FILES_UNIT}.d"
        if is_on:
            os.makedirs(folder, exist_ok=True)
            with open(f"{folder}/looks.conf", "w") as f:
                f.write("[Service]\nEnvironment=KIT_TRACE_LAUNCH=1\n")
        elif os.path.isdir(folder):
            shutil.rmtree(folder)
        else:
            return
        self.run(self.as_person("systemctl", "--user", "daemon-reload"))

    def files_stop(self):
        self.run(self.as_person("systemctl", "--user", "stop", FILES_UNIT), 30)

    def files_start(self):
        """One start of Files, which hands every other way of starting it to this unit: ms from the asking to
        the line that says its first frame is out, and the times the launcher says, or None."""
        self.files_stop()
        time.sleep(0.6)
        asked_at = float(self.run(self.in_manager("--wait", "--", "/usr/bin/python3", "-I", "-c", ASK_FILES), 40).split()[0])
        end = time.monotonic() + 15
        while True:
            journal = self.run(["journalctl", "--no-pager", "-q", "-o", "json", f"--since=@{int(asked_at) - 1}",
                                f"_SYSTEMD_USER_UNIT={FILES_UNIT}"])
            found = first_frame(journal, asked_at)
            if found or time.monotonic() >= end:
                return found
            time.sleep(0.1)

    def own_app(self, folder):
        """Our app's command and environment: the image's node, module and fonts. The wrapper kit-react runs
        the image's apps alone, so this is what it would run."""
        env = {"KIT_ADDON": f"{KIT}/kit_node_host.node",
               "KIT_FONT_INTERFACE": f"{KIT}/fonts/InterVariable.ttf:{KIT}/fonts/InterVariable-Italic.ttf",
               "KIT_FONT_CODE": f"{KIT}/fonts/FiraCode-VF.ttf"}
        return ["/usr/bin/node", "--disable-sigusr1", f"{KIT}/kit-react.mjs", "start", "--app", folder, "--bundle", "dist/app.mjs",
                "--size", "1000x700"], env

    def module(self):
        return f"{KIT}/kit_node_host.node"

    def runtime_dir(self):
        return f"/run/user/{self.uid}"


def first_frame(journal, asked_at):
    """From the journal's lines, one JSON object each: (ms from `asked_at` to the arrival of the first
    frame's line, the launcher's times by name) for what came after `asked_at`; None with no first frame."""
    times, arrived = {}, None
    for line in journal.splitlines():
        entry = json.loads(line)
        message, at = entry.get("MESSAGE"), int(entry["__REALTIME_TIMESTAMP"]) / 1e6
        if at < asked_at or not isinstance(message, str) or not message.startswith('{"event":"trace-launch"'):
            continue
        said = json.loads(message)
        times.setdefault(said["what"], said.get("ms", float("nan")))
        if said["what"] == "first-frame" and arrived is None:
            arrived = at
    return None if arrived is None else ((arrived - asked_at) * 1000, times)


class Run:
    def __init__(self, machine):
        self.m = machine
        self.lines = []
        self.journal = os.path.join(machine.out, "undo.json")
        self.keys = self.apps_running = None

    def say(self, line=""):
        self.lines.append(line)
        # A connection that was cut must not end the run before everything is put back.
        with contextlib.suppress(OSError):
            print(line, flush=True)

    # --- what is changed, and put back ----------------------------------------------

    def keep(self):
        """Writes down what there is, before the first change."""
        places = self.m.cache_places()
        data = {"uid": self.m.uid, "gid": self.m.gid, "home": getattr(self.m, "home", None), "places": places,
                "present": [p for p in places if os.path.lexists(p)], "was_masked": self.m.is_masked()}
        with self.m.root():
            os.makedirs(self.m.out, exist_ok=True)
            with open(self.journal, "x") as f:
                json.dump(data, f)
        return data

    def place(self, data, is_aside, turn):
        """The kept programs aside, or back. What a start of ours made goes to a folder of its own."""
        for p in data["places"]:
            kept, made = p + ".looks-kept", f"{p}.looks-made-{turn}"
            if is_aside:
                if not os.path.lexists(kept) and p in data["present"]:
                    os.rename(p, kept)
                elif os.path.lexists(p):
                    os.rename(p, made)
            elif os.path.lexists(kept):
                if os.path.lexists(p):
                    os.rename(p, made)
                os.rename(kept, p)

    def put_back(self):
        """Everything as it was; also after a kill, from what was written down."""
        with self.m.root():
            if not os.path.exists(self.journal):
                return
            with open(self.journal) as f:
                data = json.load(f)
        failed = []

        def attempt(what, step):
            try:
                step()
            except Exception as e:
                failed.append(f"{what}: {type(e).__name__}: {e}")

        def caches():
            self.place(data, False, "last")
            for p in data["places"]:
                if p not in data["present"] and os.path.lexists(p):
                    os.rename(p, p + ".looks-made-new")
                for made in glob.glob(glob.escape(p) + ".looks-made-*"):
                    shutil.rmtree(made)

        # Each step whatever became of the one before: the kept programs go back also under a session that
        # would not end.
        attempt("the trace", self.m.trace_remove)
        # Before the session ends: its new start brings Files up again, without it.
        attempt("Files' drop-in", lambda: self.m.files_traced(False))
        attempt("ending the session", self.m.session_stop)
        attempt("the kept programs", caches)
        # The session before the unmasking: its start is to open no window that was not there.
        attempt("starting the session", self.m.session_start)
        if not data["was_masked"]:
            attempt("unmasking the dev image's windows", lambda: self.m.mask_dev_apps(False))
        if failed:
            raise Stop("; ".join(failed))
        with self.m.root():
            os.remove(self.journal)

    # --- T1046 ----------------------------------------------------------------

    def ready(self):
        control = self.m.control()
        if not lab.wait_for(lambda: control.ask("launcher")["launcher"]["ready"], 30, 0.1):
            raise Stop("the launcher is never ready")
        self.m.take_keyboard(self.keys, control)
        pid = self.m.desktop_pid()
        lab.at_rest(pid)
        return control, pid

    def first_openings(self, data):
        self.say("1. T1046, the launcher's first picture and the bar, after a start of the session")
        self.say("   key to the refresh that shows the panel, by the compositor's clock; then, after a letter, to the last refresh.")
        self.say("   'thread' is a PROXY for the bar: the longest the desktop program's one thread, which draws bar and launcher,")
        self.say("   worked without a sleep of 2 ms, at the key and at the letter. It reads low where the work waits on other")
        self.say("   threads. The compositor tells no surface's own pictures, so the bar's frames are not read.")
        if not data["present"]:
            self.say("   NOT AS MEANT: nothing was kept at the start, so the starts 'with' are not with kept programs.")
        got = {True: [], False: []}
        tell = lambda v: "none seen" if v is None else f"{v:.0f}"
        for turn in range(2 * TURNS):
            is_aside = turn % 2 == 0
            self.m.session_stop()
            self.place(data, is_aside, turn)
            self.m.session_start()
            control, pid = self.ready()
            launcher = lab.Launcher(control, self.keys)
            self.m.trace_start(pid)
            opened = launcher.open()
            time.sleep(0.8)
            at_key = stretches(self.m.trace_stop(), pid)
            self.m.trace_start(pid)
            letter = launcher.type("f")
            time.sleep(0.3)
            at_letter = stretches(self.m.trace_stop(), pid)
            launcher.leave()
            got[is_aside].append((opened, letter, at_key or None, at_letter or None))
            self.say(f"   start {turn + 1:2}, programs {'removed' if is_aside else 'kept   '}: key {tell(opened)} ms, letter {tell(letter)} ms;"
                     f" thread {tell(at_key or None)} and {tell(at_letter or None)} ms")
        for is_aside, turns in got.items():
            mid = [tell(statistics.median(v for v in column if v is not None)) if any(v is not None for v in column) else tell(None) for column in zip(*turns)]
            self.say(f"   middle of 5, {'removed' if is_aside else 'kept'}: key {mid[0]}, letter {mid[1]}, thread {mid[2]} and {mid[3]} ms")
        self.place(data, False, "end")

    # --- T590 ----------------------------------------------------------------

    def app_starts(self):
        self.say(f"2. T590, Files from its start to the frame that shows its first content, {STARTS} starts, ms")
        self.say("   'asked': from the call on the session bus that starts its unit to the arrival of the app's line that says")
        self.say("   the frame is out. 'launcher': from the framework's launcher starting, inside that unit, by the app's own clock.")
        asked, content, frames = [], [], []
        try:
            self.m.files_traced(True)
            for n in range(STARTS):
                found = self.m.files_start()
                if not found:
                    raise Stop(f"start {n + 1} said no first frame in 15 s")
                asked.append(found[0])
                content.append(found[1].get("first-commit", float("nan")))
                frames.append(found[1]["first-frame"])
                time.sleep(0.3)
        finally:
            self.m.files_stop()
            self.m.files_traced(False)
        self.say("   each, asked: " + " ".join(f"{v:.0f}" for v in asked))
        self.say("   each, launcher: " + " ".join(f"{v:.0f}" for v in frames))
        for name, values in (("asked to first frame", asked), ("launcher to content ready", content), ("launcher to first frame", frames)):
            v = sorted(values)
            self.say(f"   {name}: the first {values[0]:.0f}, the middle one {statistics.median(v):.0f}, the slowest {v[-1]:.0f}")

    # --- T061 and T535 ----------------------------------------------------------------

    def scrolled(self, mode, folder, more=None):
        """Our app, scrolling by itself: what its own record says of its frames."""
        record = os.path.join(folder, f"{mode}.jsonl")
        words, env = self.m.own_app(folder)
        env.update(LOOKS_MODE=mode, KIT_SCROLL_RECORD=record, KIT_SCROLL_RECORD_KEYS="looks-list", **(more or {}))
        unit = f"app-com.rougeos.Looks@{mode}.service"
        process = self.m.start_app(unit, env, words)
        self.apps_running = (unit, process)
        said = []
        reader = threading.Thread(target=lambda: said.extend(process.stderr), daemon=True)
        reader.start()
        control = self.m.control()
        if not lab.wait_for(lambda: control.ask("windows")["windows"], 15, 0.1):
            raise Stop("the app of the pack opened no window")
        time.sleep(SCROLL_SKIP_S + SCROLL_S)
        drawn = control.ask("frames")["frames"]["recent"]
        picture = control.ask("picture")["png"]
        self.m.stop_app(unit, process)
        self.apps_running = None
        reader.join(5)
        with open(record) as f:
            rows = [json.loads(l) for l in f if l.endswith("}\n")]
        return rows, [us / 1000 for _, us in drawn], picture, said

    def pacing(self, rows):
        """From the frames that reached the screen: the rate, the times between them, the refreshes with none."""
        enc = [r for r in rows if r["k"] == "enc"]
        if not enc:
            raise Stop("the app recorded no frame")
        hz = statistics.median(r["hz"] for r in enc if r.get("hz"))
        start = enc[0]["t"] + SCROLL_SKIP_S
        shown = sorted(r["t"] for r in rows if r["k"] == "pr" and r["t"] is not None and start <= r["t"] <= start + SCROLL_S)
        moved = len({r["y"].get("looks-list") for r in rows if r["k"] == "fr" and r["t"] >= start})
        if len(shown) < 2 or moved < 10:
            raise Stop(f"the rows did not scroll on the screen ({len(shown)} frames presented, {moved} places)")
        gaps = sorted((b - a) * 1000 for a, b in zip(shown, shown[1:]))
        due = sum(max(1, round(g * hz / 1000)) for g in gaps)
        return (f"screen {hz:.0f} Hz; {len(gaps) / (shown[-1] - shown[0]):.0f} frames a second; between frames {gaps[len(gaps) // 2]:.1f} ms the middle one,"
                f" {gaps[int(len(gaps) * 0.99)]:.1f} the 99th, {gaps[-1]:.1f} the longest; {due - len(gaps)} of {due} refreshes with no frame")

    def blur(self):
        folder = os.path.join(self.m.runtime_dir(), "looks")
        # Copied as root and given to the person, who may not be able to read where the pack lies.
        with self.m.root():
            shutil.rmtree(folder, ignore_errors=True)
            shutil.copytree(os.path.join(HERE, "app"), folder)
            for at, _, files in os.walk(folder):
                for name in (at, *(os.path.join(at, f) for f in files)):
                    os.chown(name, self.m.uid, self.m.gid)
        try:
            self.say("3. T061, rows that scroll by themselves in a window of 1000 x 700: how evenly its frames reach the screen")
            self.say("   (the pacing a person sees; the card's own time for a frame is not to be had on this image)")
            for mode, name in (("plain", "under an opaque bar (control)"), ("frosted", "under the blurred bar"), ("menu", "behind an open menu")):
                try:
                    rows, _, picture, _ = self.scrolled(mode, folder)
                    self.pictured(mode, picture)
                    self.say(f"   {name}: {self.pacing(rows)}")
                except Exception as e:
                    self.failed = True
                    self.say(f"   {name}: NOT MEASURED: {e}")
                    self.end_app()
            self.say("4. T535, the menu in a surface of its own with its blur, one frame at 60 Hz (16.7 ms)")
            with open(self.m.module(), "rb") as f:
                is_built = b"KIT_OVERLAY_SURFACES" in f.read()
            if not is_built:
                self.say("   not in this image: its framework module is built without menus in surfaces of their own")
                return
            rows, drawn, picture, said = self.scrolled("menu", folder, {"KIT_OVERLAY_SURFACES": "1", "KIT_OVERLAY_TRACE": "1"})
            self.pictured("menu-surface", picture)
            if not any("path=surface" in l for l in said):
                raise Stop("NOT AS MEANT: the menu did not open in a surface of its own")
            self.say(f"   the window behind it: {self.pacing(rows)}")
            d = sorted(drawn)
            self.say(f"   the compositor's own time for a picture, the last {len(d)}: {d[len(d) // 2]:.1f} ms the middle one, {d[-1]:.1f} the longest")
        finally:
            shutil.rmtree(folder, ignore_errors=True)

    def pictured(self, name, png):
        """For trial.py alone."""

    def heard(self, lines):
        """An app's lines when it failed, for trial.py alone: they may name the machine's hardware."""

    def end_app(self):
        if self.apps_running:
            with contextlib.suppress(Exception):
                self.m.stop_app(*self.apps_running)
            self.apps_running = None

    # --- the whole ----------------------------------------------------------------

    def all(self):
        began = time.monotonic()
        self.failed = False
        self.m.find()
        with self.m.root():
            if os.path.exists(self.journal):
                raise Stop("a run before this one was not put back: python3 -I run.py restore")
        self.say(f"Looks on the image (T2213), {time.strftime('%Y-%m-%d %H:%M')}, pack of {self.m.commit()}")
        data = self.keep()
        try:
            if not data["was_masked"]:
                self.m.mask_dev_apps(True)
            self.keys = self.m.keyboard()
            self.section(lambda: self.first_openings(data))
            # The later readings are with the kept programs in their places, whatever became of the first.
            self.m.session_stop()
            self.place(data, False, "after")
            self.m.session_start()
            control, _ = self.ready()
            screen = control.ask("info")["output"]
            self.say(f"   the screen: {screen['size'][0]} x {screen['size'][1]} at scale {screen['scale']:g}, {screen['refresh_mhz'] / 1000:.0f} Hz")
            self.section(self.app_starts)
            self.section(self.blur)
        finally:
            for number in ENDS:
                signal.signal(number, signal.SIG_IGN)
            self.end_app()
            try:
                if self.keys:
                    self.keys.close()
                self.put_back()
                self.say(f"put back; {time.monotonic() - began:.0f} s in all")
            except Exception as e:
                self.failed = True
                self.say(f"NOT PUT BACK ({type(e).__name__}: {e}): run `python3 -I run.py restore`")
            self.write()
        return 1 if self.failed else 0

    def section(self, what):
        try:
            what()
        except Exception as e:
            self.failed = True
            self.say(f"   NOT MEASURED from here on: {type(e).__name__}: {e}")
            self.end_app()

    def write(self):
        with self.m.root():
            os.makedirs(self.m.out, exist_ok=True)
            with open(os.path.join(self.m.out, "result.txt"), "w") as f:
                f.write("\n".join(self.lines) + "\n")


class Ended(BaseException):
    """A signal or the time limit: no section catches it, and everything is put back."""


ENDS = (signal.SIGALRM, signal.SIGTERM, signal.SIGHUP, signal.SIGINT)


def ended(number, frame):
    for n in ENDS:
        signal.signal(n, signal.SIG_IGN)
    raise Ended(f"ended by {signal.Signals(number).name}")


def main(machine):
    run = Run(machine)
    for number in ENDS:
        signal.signal(number, ended)
    try:
        if sys.argv[1:] == ["restore"]:
            with open(run.journal) as f:
                data = json.load(f)
            machine.uid, machine.gid, machine.home = data["uid"], data["gid"], data["home"]
            os.setegid(machine.gid)
            os.seteuid(machine.uid)
            run.put_back()
            print("put back")
            return 0
        if sys.argv[1:]:
            sys.exit(__doc__)
        signal.alarm(LIMIT)
        return run.all()
    except Ended as e:
        sys.exit(f"run.py: {e}")
    except Exception as e:
        sys.exit(f"run.py: nothing was measured: {type(e).__name__}: {e}")


if __name__ == "__main__":
    sys.exit(main(Machine()))
