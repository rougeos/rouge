#!/usr/bin/env python3
"""The pack (run.py) tried without a screen and without root, under our compositor: in a hosted job.

    python3 trial.py parts       the trace's reading, and the put-back after a cut at every step
    python3 trial.py run         the whole pack
    python3 trial.py cut         the whole pack ended by a signal in the middle: everything is put back

Not tried here: root, the kernel's trace, the keyboard of the kernel (the control socket's keys are
pressed), `rouge-session`, the image's own paths, and every figure: there is no card."""
import contextlib, json, os, shutil, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, os.path.join(KIT, "apps", "shell-launcher", "test"))
import run  # noqa: E402

lab = run.lab
FILES = os.path.join(KIT, "..", "apps", "files")
OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "..", "build", "t2213", "trial")
FAILED = []


def check(name, is_so, seen=""):
    print(f"{'PASS' if is_so else 'FAIL'} {name} {seen}", flush=True)
    if not is_so:
        FAILED.append(name)


class Trial(run.Machine):
    """A compositor with no screen that is ours to start and end; one home folder through its starts."""

    def __init__(self, work):
        super().__init__()
        self.work = work
        self.home = os.path.join(work, "home")
        self.out = os.path.join(work, "out")
        self.d, self.masked = None, False
        self.uid, self.gid = os.getuid(), os.getgid()
        os.makedirs(self.home, exist_ok=True)

    def root(self):
        return contextlib.nullcontext()

    def commit(self):
        return "a trial"

    def find(self):
        self.session_start()

        def is_up():
            try:
                return lab.desktop_program(self.uid)
            except lab.Stop:
                return None

        if not lab.wait_for(is_up, 30, 0.2):
            raise run.Stop("the desktop's program does not run")
        # The control socket's answers as the compositor gives them.
        self.refuse_busy(self.control())

    def session_start(self):
        import launcher
        env = {"HOME": self.home, "XDG_CACHE_HOME": os.path.join(self.home, "cache"),
               "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120"}
        self.d = launcher.Desktop(launcher.BUNDLE, compositor_env=env)

    def session_stop(self):
        if not self.d:
            return
        try:
            program = lab.desktop_program(self.uid)
        except lab.Stop:
            program = None

        def is_gone():
            try:
                with open(f"/proc/{program}/cmdline", "rb") as f:
                    return not f.read()
            except OSError:
                return True

        self.d.p.terminate()
        self.d.p.wait(20)
        if not lab.wait_for(is_gone, 10, 0.1):
            raise run.Stop("the desktop's program outlives its compositor")
        self.d = None

    def mask_dev_apps(self, is_masked):
        self.masked = is_masked

    def is_masked(self):
        return self.masked

    def control(self):
        return lab.Control(self.d.ctl)

    def keyboard(self):
        machine = self

        class Keys:
            def put(self, code, is_down):
                machine.control().ask("test_key", code=code, state="press" if is_down else "release")

            def close(self):
                pass

        return Keys()

    def take_keyboard(self, keys, control):
        pass

    def trace_start(self, tid):
        pass

    def trace_stop(self):
        return ""

    def trace_remove(self):
        pass

    def start_app(self, unit, env, words):
        given = dict(os.environ, **self.d.ours, HOME=self.home, **env)
        if words == self.files_words():
            # Its own data folder, as the image's wrapper makes it (os/files/kit-launcher/kit-react).
            given["XDG_DATA_HOME"] = os.path.join(self.home, "apps", "com.rougeos.Files", "data")
            os.makedirs(given["XDG_DATA_HOME"], exist_ok=True)
        return subprocess.Popen(words, env=given, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                text=True, errors="replace", start_new_session=True)

    def stop_app(self, unit, process):
        os.killpg(process.pid, signal.SIGTERM)
        process.wait(20)
        if not lab.wait_for(lambda: not self.control().ask("windows")["windows"], 10, 0.1):
            raise run.Stop("the app's window stays")

    def files_words(self):
        from kitapp import CLI, NODE
        return [NODE, CLI, "start", "--app", os.path.realpath(FILES)]

    # No user manager here: Files is started as the pack's own app is, and read from its own lines.
    def files_traced(self, is_on):
        pass

    def files_stop(self):
        pass

    def files_start(self):
        began = time.monotonic()
        process = self.start_app(None, {"KIT_TRACE_LAUNCH": "1"}, self.files_words())
        lines, seen, at = [], threading.Event(), []

        def read():
            for line in process.stderr:
                if not seen.is_set():
                    lines.append(line.strip())
                    if '"what":"first-frame"' in line:
                        at.append(time.monotonic())
                        seen.set()
            seen.set()

        threading.Thread(target=read, daemon=True).start()
        seen.wait(15)
        self.stop_app(None, process)
        if not at:
            print("\n".join(lines), flush=True)
            return None
        times = {r["what"]: r["ms"] for r in (json.loads(l) for l in list(lines) if l.startswith('{"event":"trace-launch"'))}
        return (at[0] - began) * 1000, times

    def own_app(self, folder):
        from kitapp import CLI, NODE
        return [NODE, CLI, "start", "--app", folder, "--bundle", "dist/app.mjs", "--size", "1000x700"], {"KIT_ADDON": self.module()}

    def module(self):
        return os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")

    def runtime_dir(self):
        return self.d.work


class Tried(run.Run):
    def heard(self, lines):
        print("the app's last lines:", *lines[-30:], sep="\n  ", flush=True)

    def pictured(self, name, png):
        os.makedirs(OUT, exist_ok=True)
        with open(os.path.join(OUT, f"{name}.png"), "wb") as f:
            f.write(png)


def marked(machine):
    """Two folders of kept programs, as a session that has run has them, each with a file that says so."""
    kept = [os.path.join(machine.home, "cache", n) for n in ("rune/pipeline-cache", "mesa_shader_cache")]
    for p in kept:
        os.makedirs(p, exist_ok=True)
        with open(os.path.join(p, "mark"), "w") as f:
            f.write(p)
    return kept


def as_before(machine, kept):
    """Whether each mark is in its place and nothing of the pack is left beside."""
    there = all(os.path.exists(os.path.join(p, "mark")) and open(os.path.join(p, "mark")).read() == p for p in kept)
    left = [os.path.join(at, n) for at, names, _ in os.walk(machine.home) for n in names if ".looks-" in n]
    return there and not left, f"marks {'in place' if there else 'GONE'}, left beside: {left}"


class Cut(BaseException):
    pass


def parts(work):
    refusals()
    # An earlier start's line is before the asking; of the others the first first-frame counts.
    entry = lambda at, message: json.dumps({"__REALTIME_TIMESTAMP": str(int(at * 1e6)), "MESSAGE": message})
    said = lambda what, ms: json.dumps({"event": "trace-launch", "what": what, "ms": ms}, separators=(",", ":"))
    journal = "\n".join((entry(99.0, said("first-frame", 1)), entry(100.02, "another line"), entry(100.05, [1, 2]),
                         entry(100.1, said("first-commit", 80)), entry(100.14, said("first-frame", 110))))
    found = run.first_frame(journal, 100.0)
    check("files.first-frame-from-the-journal", bool(found) and abs(found[0] - 140) < 0.01
          and found[1] == {"first-commit": 80, "first-frame": 110} and run.first_frame(journal, 101.0) is None, found)
    # The thread works 0 to 30 ms with a sleep of 1 ms in it, sleeps 5, works 10; preempted time counts as work.
    line = lambda t, prev, state, after: f"x-1 [000] d..2. {t:.6f}: sched_switch: prev_comm=a b prev_pid={prev} prev_prio=120 prev_state={state} ==> next_comm=c next_pid={after} next_prio=120"
    trace = "\n".join([line(1.000, 0, "S", 7), line(1.010, 7, "R", 0), line(1.013, 0, "S", 7), line(1.020, 7, "S", 0), line(1.021, 0, "S", 7),
                       line(1.030, 7, "S", 0), line(1.035, 0, "S", 7), line(1.045, 7, "D", 0)])
    got = run.stretches(trace, 7)
    check("trace.longest-stretch", abs(got - 30) < 0.01, f"{got:.3f} ms, 30 asked")

    class Still(Trial):
        def cache_places(self):
            return [os.path.join(self.home, "cache", n) for n in ("rune/pipeline-cache", "mesa_shader_cache", "nvidia")]

        def session_start(self):
            pass

        def session_stop(self):
            pass

        def trace_remove(self):
            pass

    real, steps = os.rename, 0
    for after in range(1, 40):
        machine = Still(os.path.join(work, f"cut{after}"))
        kept = marked(machine)
        r = run.Run(machine)
        data, done = r.keep(), 0

        def counted(a, b):
            nonlocal done
            real(a, b)
            done += 1
            if done == after:
                raise Cut

        os.rename = counted
        try:
            # What the starts do: aside, our own programs made, back, aside again, made again, back.
            for turn in range(4):
                r.place(data, turn % 2 == 0, turn)
                for p in data["places"]:
                    os.makedirs(p, exist_ok=True)
        except Cut:
            pass
        finally:
            os.rename = real
        if done < after:
            break
        steps += 1
        run.Run(machine).put_back()
        is_so, seen = as_before(machine, kept)
        if not is_so or os.path.exists(r.journal) or os.path.exists(os.path.join(machine.home, "cache", "nvidia")):
            check(f"putback.after-rename-{after}", False, seen)
    check("putback.cut-after-every-rename", steps >= 10, f"{steps} places to cut at, each put back unless said above")


def refusals():
    """run.py's own look before it touches anything, over a system that is made up."""
    import types
    ok = {"root": 0, "person": "dev", "sessions": {"1": (1000, "wayland", "user")}, "own": False, "dpms": "On",
          "stage": "open", "windows": []}
    cases = [("a machine at rest", {}, None), ("without root", {"root": 1000}, "root"), ("another account's session", {"person": "sam"}, "test account"),
             ("somebody else at the screen", {"sessions": {"1": (1000, "wayland", "user"), "2": (1001, "wayland", "user")}}, "another person"),
             ("somebody over SSH", {"sessions": {"1": (1000, "wayland", "user"), "2": (0, "tty", "user")}}, None),
             ("a session with settings", {"own": True}, "settings"), ("a screen off", {"dpms": "Off"}, "screen is off"),
             ("a locked screen", {"stage": "locked"}, "locked"), ("an app open", {"windows": [{}]}, "windows are open")]
    for name, changes, word in cases:
        has, became = {**ok, **changes}, []

        class Control:
            def __init__(self, path):
                pass

            def ask(self, cmd):
                return {"lock_state": {"lock": {"stage": has["stage"]}}, "windows": {"windows": has["windows"]}}[cmd]

        def loginctl(cmd, **kw):
            if cmd[1] == "list-sessions":
                return types.SimpleNamespace(stdout="".join(f"{n} x\n" for n in has["sessions"]))
            uid, kind, cls = has["sessions"][cmd[2]]
            return types.SimpleNamespace(stdout=f"User={uid}\nType={kind}\nClass={cls}\n")

        fakes = {(os, "getuid"): lambda: has["root"], (os, "seteuid"): became.append, (os, "setegid"): lambda g: None,
                 (os.path, "exists"): lambda p: has["own"], (run.glob, "glob"): lambda p: ["dpms"],
                 (run.subprocess, "run"): loginctl, (lab, "find_session"): lambda: ("socket", 1000), (lab, "Control"): Control,
                 (run.pwd, "getpwuid"): lambda uid: types.SimpleNamespace(pw_name=has["person"], pw_gid=1000, pw_dir="/home/x")}
        real = {key: getattr(*key) for key in fakes}
        run.open = lambda path: __import__("io").StringIO(has["dpms"] + "\n")
        for (on, attr), fake in fakes.items():
            setattr(on, attr, fake)
        try:
            run.Machine().find()
            said = None
        except lab.Stop as why:
            said = str(why)
        finally:
            del run.open
            for (on, attr), was in real.items():
                setattr(on, attr, was)
        is_so = said is None and became == [1000] if word is None else said is not None and word in said and not became
        check(f"refuses.{name.replace(' ', '-')}", is_so, f"said: {said}")


def whole(work):
    machine = Trial(work)
    kept = marked(machine)
    r = Tried(machine)
    try:
        status = run_it(r)
    finally:
        # Also when it broke off: a session left running would be taken for the next one's.
        with contextlib.suppress(Exception):
            if r.apps_running:
                r.end_app()
        if sys.exc_info()[0] and machine.d:
            machine.d.p.kill()
    with open(os.path.join(machine.out, "result.txt")) as f:
        text = f.read()
    os.makedirs(OUT, exist_ok=True)
    shutil.copy(os.path.join(machine.out, "result.txt"), OUT)
    print(text)
    check("run.every-section", status == 0 and "NOT " not in text.replace("not in this image", ""), f"exit {status}")
    for name in ("under an opaque bar", "under the blurred bar", "behind an open menu"):
        check(f"run.{name.replace(' ', '-')}", any(name in l and "frames a second" in l for l in text.splitlines()))
    check("run.ten-openings", len([l for l in text.splitlines() if "programs " in l and "start " in l]) == 10)
    check("run.files-starts", "first frame: the first" in text)
    check("run.put-back", "put back;" in text and not os.path.exists(r.journal), "")
    check("run.kept-programs-as-before", *as_before(machine, kept))
    if machine.d:
        machine.session_stop()


def run_it(r):
    for number in run.ENDS:
        signal.signal(number, run.ended)
    return r.all()


def cut(work):
    """The pack in its own process, ended while the programs are aside."""
    machine = Trial(work)
    kept = marked(machine)
    child = subprocess.Popen([sys.executable, os.path.abspath(__file__), "child", work], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    aside = lab.wait_for(lambda: os.path.exists(kept[1] + ".looks-kept"), 90, 0.05)
    check("cut.programs-were-aside", bool(aside))
    time.sleep(1)
    child.send_signal(signal.SIGTERM)
    said = child.communicate(timeout=120)[0]
    print(said)
    check("cut.put-back", "put back;" in said and "ended by SIGTERM" in said, f"exit {child.returncode}")
    check("cut.kept-programs-as-before", *as_before(machine, kept))
    check("cut.no-journal", not os.path.exists(os.path.join(machine.out, "undo.json")))


if __name__ == "__main__":
    what = sys.argv[1] if sys.argv[1:] else ""
    if what == "child":
        machine = Trial(sys.argv[2])
        try:
            sys.exit(run_it(run.Run(machine)))
        except run.Ended as e:
            sys.exit(f"run.py: {e}")
        finally:
            if machine.d:
                machine.d.p.terminate()
    scratch = os.path.join(KIT, "..", "build", "t2213", "work")
    os.makedirs(scratch, exist_ok=True)
    work = tempfile.mkdtemp(prefix="looks-", dir=scratch)
    {"parts": parts, "run": whole, "cut": cut}[what](work)
    print(f"{what}: {'PASS: 0 failed' if not FAILED else f'FAIL: {len(FAILED)} failed'}")
    sys.exit(len(FAILED))
