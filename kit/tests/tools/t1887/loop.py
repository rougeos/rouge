"""T1887: starts Tasks and the demo together, again and again, on our compositor headless, and
counts what each start came to. First proves that a signal gives a stack with our names."""
import argparse, ctypes, json, os, random, shutil, signal, subprocess, sys, tempfile, time

p = argparse.ArgumentParser()
p.add_argument("--work"); p.add_argument("--compositor"); p.add_argument("--lane"); p.add_argument("--minutes", type=float)
a = p.parse_args()
W = a.work
KIT = os.getcwd()
libc = ctypes.CDLL(None, use_errno=True)
APPS = {"tasks": "com.rougeos.Tasks", "demo": "com.rougeos.Demo"}


def read(path):
    try:
        return open(path, errors="replace").read()
    except OSError:
        return ""


class Session:
    """A D-Bus session with the accessibility bus, and the compositor."""

    def __init__(self):
        self.rt = tempfile.mkdtemp(prefix="rt-", dir=W)
        os.chmod(self.rt, 0o700)
        bus = f"unix:path={self.rt}/bus"
        self.env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, DBUS_SESSION_BUS_ADDRESS=bus)
        self.env.pop("WAYLAND_DISPLAY", None)
        self.procs = [subprocess.Popen(["dbus-daemon", "--session", "--nofork", f"--address={bus}"], env=self.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)]
        self.wait(lambda: os.path.exists(f"{self.rt}/bus"), "the bus")
        self.procs.append(subprocess.Popen(["/usr/libexec/at-spi-bus-launcher", "--launch-immediately"], env=self.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        env = dict(self.env)
        if "T1887_COMPOSITOR_LIBS" in env:
            env["LD_LIBRARY_PATH"] = env["T1887_COMPOSITOR_LIBS"]
        self.log = open(f"{self.rt}/compositor.log", "w")
        self.procs.append(subprocess.Popen([a.compositor, "--headless", "--size", "1280x800", "--scale", "1", "--renderer", "pixman",
                                            "--socket", "t1887", "--no-shell-folders", "--wallpaper", "none"],
                                           env=env, stdout=self.log, stderr=subprocess.STDOUT))
        self.wait(lambda: os.path.exists(f"{self.rt}/t1887"), "the compositor")

    def wait(self, pred, what):
        end = time.monotonic() + 20
        while not pred():
            if time.monotonic() > end:
                print(read(f"{self.rt}/compositor.log")[-3000:])
                sys.exit(f"t1887: no {what}")
            time.sleep(0.02)

    def alive(self):
        return self.procs[-1].poll() is None

    def close(self):
        for q in reversed(self.procs):
            q.terminate()
            try:
                q.wait(5)
            except subprocess.TimeoutExpired:
                q.kill()
        shutil.rmtree(self.rt, ignore_errors=True)


def app_env(s, home, name):
    own = f"{home}/apps/{APPS[name]}"
    for d in ("data", "cache", "tmp"):
        os.makedirs(f"{own}/{d}", exist_ok=True)
    fonts = f"{KIT}/fonts/files"
    env = dict(s.env, HOME=home, WAYLAND_DISPLAY="t1887", KIT_ADDON=f"{W}/kit_node_host.node", MALLOC_ARENA_MAX="2",
               XDG_DATA_HOME=f"{own}/data", XDG_CACHE_HOME=f"{own}/cache", TMPDIR=f"{own}/tmp",
               KIT_FONT_INTERFACE=f"{fonts}/InterVariable.ttf:{fonts}/InterVariable-Italic.ttf",
               KIT_FONT_CODE=f"{fonts}/FiraCode-VF.ttf",
               KIT_FONT_SCRIPTS=f"Thai={fonts}/RougeSystemThai.ttf:Hang={fonts}/RougeSystemKorean.ttf",
               LANG="en_US.UTF-8", LD_PRELOAD=f"{W}/onsegv.so", T1887_DUMPER=f"{W}/dump.sh",
               T1887_GDB_ROOT=f"{W}/gdb", T1887_CRASHES=f"{W}/crashes")
    if name == "tasks":
        env["TASKS_DIR"] = f"{W}/dev/tasks-sample"
    else:
        env["DEMO_DB"] = f"{s.rt}/rouge-dev-demo.db"
    if a.lane == "perturb":
        env.update(MALLOC_PERTURB_="165", GLIBC_TUNABLES="glibc.malloc.check=3", LD_PRELOAD=f"libc_malloc_debug.so.0:{W}/onsegv.so")
    if a.lane == "no-git":
        env["PATH"] = f"{W}/nothing"
    return env


def forget_files():
    """The files a start reads, dropped from the page cache, as after a boot (no root needed; a
    page another process has mapped stays)."""
    paths = ["/opt/node/bin/node", f"{W}/kit_node_host.node", f"{W}/kit-react.mjs"]
    for d in ("/usr/lib64", f"{W}/apps", f"{KIT}/fonts/files", "/usr/share/fonts"):
        for root, _, files in os.walk(d):
            paths += [os.path.join(root, f) for f in files]
    for path in paths:
        try:
            fd = os.open(path, os.O_RDONLY)
        except OSError:
            continue
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        os.close(fd)


class App:
    def __init__(self, s, home, name, label=None):
        self.name = label or name
        self.out = f"{s.rt}/{self.name}.log"
        self.t0 = time.monotonic()
        env = app_env(s, home, name)
        if label:
            env.update(KIT_NEW_INSTANCE="test", DEMO_DB=f"{s.rt}/{label}.db")
        # V8 moves and collects objects far more often: a handle kept wrongly shows sooner.
        flags = ["--stress-compaction", "--stress-scavenge=50"] if a.lane == "stress-gc" else []
        with open(self.out, "w") as f:
            self.p = subprocess.Popen(["/opt/node/bin/node", *flags, f"{W}/kit-react.mjs", "start", "--app", f"{W}/apps/{name}"],
                                      cwd=f"{W}/apps/{name}", env=env, stdout=f, stderr=subprocess.STDOUT)

    def drew(self):
        return '"event":"first-frame"' in read(self.out)

    def stop(self):
        if self.p.poll() is None:
            self.p.terminate()
        try:
            self.p.wait(200)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()


def threads(pid):
    out = {}
    try:
        for t in os.listdir(f"/proc/{pid}/task"):
            out[int(t)] = read(f"/proc/{pid}/task/{t}/comm").strip()
    except OSError:
        pass
    return out


def proof(s):
    """A SIGSEGV we send, to the app's own thread, early and after its first frame."""
    for when in ("early", "drawn"):
        home = tempfile.mkdtemp(prefix="home-", dir=W)
        app = App(s, home, "tasks")
        end = time.monotonic() + 40
        tid = None
        while time.monotonic() < end and app.p.poll() is None:
            tid = next((t for t, n in threads(app.p.pid).items() if n == "WorkerThread"), None)
            ready = tid and ("showing" in read(app.out) if when == "early" else app.drew())
            if ready:
                break
            time.sleep(0.002)
        if not tid or app.p.poll() is not None:
            print(read(app.out)[-4000:])
            sys.exit(f"t1887: proof {when}: no WorkerThread to signal")
        libc.tgkill(app.p.pid, tid, signal.SIGSEGV)
        app.p.wait(200)
        dump = read(f"{W}/crashes/crash-{app.p.pid}.txt")
        names = sum(dump.count(x) for x in ("kit_node_host::", "kit_backend_rune::", "rune::"))
        print(f"proof {when}: status {app.p.returncode}, dump {len(dump)} bytes, {names} frames named from our module")
        if app.p.returncode != -signal.SIGSEGV or names == 0 or "=== libraries" not in dump or "WorkerThread" not in dump:
            print(read(app.out)[-3000:]); print(dump[:4000])
            sys.exit("t1887: proof failed")
        os.rename(f"{W}/crashes/crash-{app.p.pid}.txt", f"{W}/crashes/proof-{when}.txt")
        shutil.rmtree(home, ignore_errors=True)


def busy():
    n = {"two-busy": 2, "four-busy": 4}.get(a.lane, 0)
    if a.lane in ("two-busy", "cold"):
        os.sched_setaffinity(0, {0, 1})  # everything started from here on shares two processors
    return [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(n)]


def main():
    s = Session()
    proof(s)
    s.close()
    load = busy()
    extras = ["extra1", "extra2", "extra3"] if a.lane == "crowd" else []
    counts = {n: {"starts": 0, "drew": 0, "crashes": 0, "other_end": 0, "no_frame": 0} for n in [*APPS, *extras]}
    iterations = fresh = 0
    s, home = None, None
    end = time.monotonic() + a.minutes * 60
    crashes = 0
    while time.monotonic() < end and crashes < 12:
        if s is None or iterations % 25 == 0 or not s.alive():
            if s:
                s.close()
            s = Session()
        if home is None or iterations % 3 == 0:
            if home:
                shutil.rmtree(home, ignore_errors=True)
            home = tempfile.mkdtemp(prefix="home-", dir=W)
            fresh += 1
        iterations += 1
        if a.lane == "cold":
            forget_files()
        # As the shell's pieces, which start just before the first windows on the image.
        others = [App(s, home, "demo", label) for label in extras]
        time.sleep(random.uniform(0, 0.6) if others else 0)
        tasks = App(s, home, "tasks")
        time.sleep(random.choice([0, 0.005, 0.02, 0.05, 0.1, 0.3]))
        apps = [tasks, App(s, home, "demo"), *others]
        limit = time.monotonic() + 30
        while time.monotonic() < limit and not all(x.drew() or x.p.poll() is not None for x in apps):
            time.sleep(0.02)
        time.sleep(random.uniform(0.2, 0.8))
        for x in apps:
            c = counts[x.name]
            c["starts"] += 1
            own = x.p.poll()
            drew = x.drew()
            c["drew"] += drew
            if own is None and not drew:
                c["no_frame"] += 1
                if c["no_frame"] <= 2:
                    print(f"start {iterations}: {x.name} drew nothing in 30 s:\n{read(x.out)[-2000:]}")
            x.stop()
            code = x.p.returncode
            text = read(x.out)
            if "t1887: signal" in text:
                c["crashes"] += 1
                crashes += 1
                print(f"start {iterations}: {x.name} CRASHED, status {code}\n{text[-3000:]}")
                with open(f"{W}/crashes/crash-{x.p.pid}.log", "w") as f:
                    f.write(f"start {iterations} {x.name} fresh-home-every-3\n{text}\n--- compositor\n{read(s.rt + '/compositor.log')[-20000:]}")
                print(read(f"{W}/crashes/crash-{x.p.pid}.txt")[:12000])
            elif own is not None:
                c["other_end"] += 1
                if c["other_end"] <= 3:
                    print(f"start {iterations}: {x.name} ended by itself, status {own}\n{text[-2000:]}")
        if iterations == 1:
            print("first tasks output:\n" + read(tasks.out)[-1500:])
    for q in load:
        q.kill()
    s.close()
    summary = f"lane {a.lane}: {iterations} pairs of starts, {fresh} fresh homes, " + json.dumps(counts)
    print(summary)
    open(f"{W}/summary.txt", "w").write(summary + "\n")
    if not counts["tasks"]["drew"]:
        sys.exit("t1887: nothing was counted: Tasks never drew")
    print(f"PASS: {crashes} crashes counted")


main()
