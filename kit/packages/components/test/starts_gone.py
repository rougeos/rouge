"""Apps that start while their compositor goes away and comes back (T1583). Run by hand, long; the
short check in the behaviour parts is compositor_gone.py.

Many starts, side by side. In each, our compositor (headless, one of its own) is ended at a point of
the app's start and started again on the same socket a while later. The point is one of the marks of
the start in the app's own log (WAYLAND_DEBUG), plus a random while: `exec` (the process started),
`connected` (it asked for the registry), `surface` (it made a surface), `commit` (it committed one),
`frame` (its first frame was shown). The compositor is ended by SIGTERM, SIGKILL or SIGABRT (a
crash of its own), in turn.

How a start ended: `status N` with the line that says why, a signal (also as 128+N), `alive` (it
still ran, and ended when the new compositor was killed: so it was connected to that one), or `hang`.
A child of the app that died by a fault is counted from the preloaded starts_gone.c. `starting`: the
rounds in which the app had shown no frame yet when the old compositor was gone.

It prints counts only: it is run on public runners. STARTS_STACKS=1 (not in the workflow) keeps the
stack of each death in STARTS_OUT/stacks.

    python3 packages/components/test/starts_gone.py
STARTS_SECONDS (600) how long it goes on; STARTS_SIDE (3 a processor) starts side by side;
STARTS_VARIANTS plain,shaped,named,files,files-unit; STARTS_PAINTERS gpu,cpu; STARTS_PLANT_MS;
STARTS_OUT. Build test/app/appWindow.tsx, test/app/windowNames.tsx and apps/files first; the
compositor as for compositor_gone.py."""
import collections, ctypes, itertools, json, os, platform, random, re, shutil, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import compositor_gone as gone  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402

FILES = os.path.abspath(os.path.join(KIT, "..", "apps", "files"))
VARIANTS = os.environ.get("STARTS_VARIANTS", "plain,shaped,named,files,files-unit").split(",")
PAINTERS = os.environ.get("STARTS_PAINTERS", "gpu,cpu").split(",")
SECONDS = float(os.environ.get("STARTS_SECONDS", "600"))
SIDE = int(os.environ.get("STARTS_SIDE", str(3 * (os.cpu_count() or 4))))
PLANT = os.environ.get("STARTS_PLANT_MS")
STACKS = os.environ.get("STARTS_STACKS") == "1" and not os.environ.get("GITHUB_ACTIONS")
OUT = os.environ.get("STARTS_OUT") or os.path.join(KIT, "tests", "results", "starts-gone")
SIGNALS = {"term": signal.SIGTERM, "kill": signal.SIGKILL, "abrt": signal.SIGABRT}
# Each mark, what shows it in the app's log, and how long after it the end is spread.
MARKS = [("exec", None, 0.4), ("connected", ".get_registry(", 0.25), ("surface", ".create_surface(", 0.25),
         ("commit", ".commit()", 0.3), ("frame", '"event":"first-frame"', 0.5)]
END_BOUND_S = 15.0
libc = ctypes.CDLL(None)
TGKILL = {"aarch64": 131, "x86_64": 234}.get(platform.machine())


def read(path):
    with open(path, errors="replace") as f:
        return f.read()


def why(log):
    """The app's last line of its own, or the last that names the display or the window (the app's
    thread may print after the renderer's line), without what differs from run to run."""
    lines = [l.strip() for l in log.splitlines() if l.strip() and not l.startswith(" ") and not gone.PROTOCOL_LINE.match(l)]
    if not lines:
        return "(said nothing)"
    lines = [l for l in lines if "OS windowing error" in l or "could not create the window" in l] or lines
    return re.sub(r"0x[0-9a-fA-F]+|\d+", "N", re.sub(r"(?<![\w])/[^\s:'\"]+", "PATH", lines[-1]))[:140]


def started(a_rt, variant, painter, n, lib):
    """One app of `variant`, started under the compositor of `a_rt`."""
    crashes = os.path.join(a_rt, "crashes")
    os.mkdir(crashes)
    env = dict(XDG_RUNTIME_DIR=a_rt, WAYLAND_DISPLAY="gone-0", WAYLAND_DEBUG="client", KIT_INSPECT=None,
               LD_PRELOAD=lib, STARTS_CRASH_DIR=crashes, STARTS_PLANT_MS=PLANT, STARTS_STACKS="1" if STACKS else None)
    bundle, cwd, size, args, bus = gone.BUNDLE, KIT, "640x400", (), None
    if variant == "shaped":
        args = ("--title-bar", "hidden")
    elif variant == "named":
        cwd, _, more = gone.named_app(a_rt)
        bundle, size = gone.NAMED_BUNDLE, None
        env.update(more)
    elif variant.startswith("files"):
        home = os.path.join(a_rt, "home")
        # Files keeps its database in its own folder, as the image's start names it.
        data = os.path.join(home, "apps", "com.rougeos.Files", "data")
        os.makedirs(os.path.join(home, "files", "Pictures"))
        os.makedirs(data)
        env.update(HOME=home, XDG_DATA_HOME=data, XDG_CONFIG_HOME=os.path.join(home, "config"))
        bundle, cwd, size = os.path.join(FILES, "dist", "app.mjs"), FILES, None
        # A session bus of its own, so that each start is the app's only process: as its unit starts
        # it (`files-unit`: no window) or as a person does.
        bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address",
                                f"--address=unix:path={a_rt}/bus"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        env["DBUS_SESSION_BUS_ADDRESS"] = bus.stdout.readline().strip()
        args = ("--windowless", "--from-bus") if variant == "files-unit" else ()
    a = App(bundle=bundle, size=size, n=n, painter=painter, cwd=cwd, args=args, env=env)
    return a, bus, crashes


def keep(path, name):
    os.makedirs(os.path.join(OUT, "stacks"), exist_ok=True)
    shutil.copy(path, os.path.join(OUT, "stacks", name))


def threads_of(pid):
    """A hung app's threads: name, state and where in the kernel each waits."""
    seen = collections.Counter()
    for tid in os.listdir(f"/proc/{pid}/task"):
        at = f"/proc/{pid}/task/{tid}"
        try:
            seen[f"{read(at + '/comm').strip()} {read(at + '/stat').rsplit(')', 1)[1].split()[0]} {read(at + '/wchan')}"] += 1
        except OSError:
            pass
    return tuple(sorted(f"{n} x {what}" for what, n in seen.items()))


def keep_hang(a, crashes, number):
    """Every thread's stack of a hung app (starts_gone.c, SIGRTMIN+3)."""
    for tid in os.listdir(f"/proc/{a.p.pid}/task"):
        libc.syscall(TGKILL, a.p.pid, int(tid), signal.SIGRTMIN + 3)
        time.sleep(0.05)
    path = os.path.join(crashes, f"hang-{a.p.pid}")
    if os.path.exists(path):
        keep(path, f"{number}-hang")
        keep(a.err_path, f"{number}-hang.log")
        os.remove(path)


def one_round(number, slot, variant, painter, mark, sname, lib):
    rng = random.Random(number)
    rt = tempfile.mkdtemp(prefix="kit-starts-", dir="/tmp")
    os.chmod(rt, 0o700)
    comp = log = a = bus = again = None
    result = {"variant": variant, "painter": painter, "mark": mark, "signal": sname}
    try:
        comp, log = gone.start_compositor(rt, "gone-0")
        a, bus, crashes = started(rt, variant, painter, 1000 + slot, lib)
        names = [m[0] for m in MARKS]
        needle, spread = MARKS[names.index(mark)][1:]
        deadline = time.monotonic() + 30
        while needle and needle not in read(a.err_path) and a.p.poll() is None and time.monotonic() < deadline:
            time.sleep(0.003)
        result["came"] = not needle or needle in read(a.err_path)
        time.sleep(rng.random() * spread)
        result["gone_before"] = a.p.poll() is not None
        comp.send_signal(SIGNALS[sname])
        comp.wait(10)
        log.close()
        then = read(a.err_path)
        result["reached"] = [name for name, n, _ in MARKS if not n or n in then][-1]
        result["starting"] = a.p.poll() is None and MARKS[-1][1] not in then
        # Back on the same socket: at once, a little later, or after the app has had time to end.
        gap = rng.choice((0.0, rng.random() * 0.1, rng.random() * 0.6, 3.0))
        time.sleep(gap)
        again, log = gone.start_compositor(rt, "gone-0")
        code = None
        end = time.monotonic() + END_BOUND_S
        frames_wanted = variant != "files-unit"
        while time.monotonic() < end:
            code = a.p.poll()
            if code is not None or (frames_wanted and MARKS[-1][1] in read(a.err_path) and time.monotonic() > end - END_BOUND_S + 2):
                break
            if not frames_wanted and time.monotonic() > end - END_BOUND_S + 3:
                break
            time.sleep(0.02)
        alive = code is None
        if alive:
            # Connected to the new compositor, it ends when that one goes; one that waits for the
            # old one for ever does not.
            again.kill()
            again.wait()
            try:
                code = a.p.wait(END_BOUND_S)
            except subprocess.TimeoutExpired:
                result["end"] = "hang"
                result["threads"] = threads_of(a.p.pid)
                if STACKS:
                    keep_hang(a, crashes, number)
                result["why"] = why(read(a.err_path))
                return result
        if code < 0:
            how = "signal " + signal.Signals(-code).name
        elif code >= 128:
            how = f"signal (status {code})"
        else:
            how = f"status {code}"
        result["end"] = ("alive, then " if alive else "") + how
        if code >= 0:
            result["why"] = why(read(a.err_path))
        dead = []
        for pid in [f for f in os.listdir(crashes) if f.isdigit()]:
            head = (read(os.path.join(crashes, pid)).splitlines() or [""])[0].split("|")
            comm, thread, num = head if len(head) == 3 and head[2].isdigit() else ("?", "?", str(int(signal.SIGKILL)))
            own = "app" if int(pid) == a.p.pid else "child"
            dead.append(f"{own} {comm}, thread {thread}, {signal.Signals(int(num)).name}")
            if STACKS:
                keep(os.path.join(crashes, pid), f"{number}-{pid}")
                keep(a.err_path, f"{number}-{pid}.log")
                if os.path.exists(os.path.join(crashes, f"hang-{pid}")):
                    keep(os.path.join(crashes, f"hang-{pid}"), f"{number}-{pid}.others")
        if dead:
            result["died"] = dead
        # A runtime that reports its own death and then exits with a plain status.
        said = read(a.err_path)
        marks = [w for w in ("Native stack trace", "panicked at", "FATAL ERROR", "Assertion", "terminate called") if w in said]
        if marks:
            result["said"] = tuple(marks)
            if STACKS:
                keep(a.err_path, f"{number}-said.log")
        return result
    finally:
        for p in (a.p if a else None, comp, again, bus):
            if p is not None and p.poll() is None:
                p.kill()
                p.wait()
        if a is not None:
            a.err.close()
        if log is not None:
            log.close()
        shutil.rmtree(rt, ignore_errors=True)


def table(title, rows, key):
    print(f"--- {title}")
    counts = collections.Counter(key(r) for r in rows)
    for k, n in sorted(counts.items(), key=lambda kv: str(kv[0])):
        print(f"{n:6d}  {k}")


def main():
    os.makedirs(OUT, exist_ok=True)
    lib = os.path.join(OUT, "starts_gone.so")
    subprocess.run(["cc", "-shared", "-fPIC", "-g", "-O1", "-pthread", "-o", lib, os.path.join(HERE, "starts_gone.c"), "-ldl"], check=True)
    if not os.access(COMPOSITOR, os.X_OK):
        print("FAIL starts-gone: no compositor")
        return 1
    cases = [(v, p, m[0], s) for v in VARIANTS for p in PAINTERS for m in MARKS for s in SIGNALS
             # A start with no window has no surface and no frame to wait for.
             if not (v == "files-unit" and m[0] in ("surface", "commit", "frame"))]
    random.Random(1).shuffle(cases)
    rows, numbers, end = [], itertools.count(), time.monotonic() + SECONDS
    lock = threading.Lock()

    def work(slot):
        while time.monotonic() < end:
            number = next(numbers)
            try:
                r = one_round(number, slot, *cases[number % len(cases)], lib)
            except Exception as e:  # the harness's own fault, counted apart
                r = {"variant": cases[number % len(cases)][0], "harness": f"{type(e).__name__}: {why(str(e))}"}
            with lock:
                rows.append(r)

    threads = [threading.Thread(target=work, args=(i,)) for i in range(SIDE)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    broken = [r for r in rows if "harness" in r]
    rows = [r for r in rows if "harness" not in r]
    print(f"rounds {len(rows)}, side by side {SIDE}, not judged (the script's own fault) {len(broken)}")
    table("the script's own faults", broken, lambda r: (r["variant"], r["harness"]))
    table("how each start ended", rows, lambda r: (r["variant"], r["end"]))
    table("while still starting when the compositor was gone: the furthest mark, and the end", [r for r in rows if r["starting"]], lambda r: (r["variant"], r["reached"], r["end"]))
    table("why it said it ended", [r for r in rows if "why" in r], lambda r: (r["variant"], r["end"], r["why"]))
    bad = [r for r in rows if "signal" in r["end"] or r["end"] == "hang" or r.get("died") or r.get("said")]
    table("faults: moment, painter, compositor's end, end, deaths", bad,
          lambda r: (r["variant"], r["painter"], r["mark"], r["reached"], r["signal"], r["starting"], r["end"], tuple(r.get("died", ())), r.get("said", ())))
    table("threads of the hung: name, state, wait", [r for r in rows if "threads" in r], lambda r: (r["variant"], r["threads"]))
    table("mark asked for that never came", [r for r in rows if not r["came"]], lambda r: (r["variant"], r["mark"]))
    with open(os.path.join(OUT, "rows.json"), "w") as f:
        json.dump(rows, f)
    print(f"{'FAIL' if bad else 'PASS'}: {len(bad)} faults in {len(rows)} starts, {sum(r['starting'] for r in rows)} of them while still starting")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
