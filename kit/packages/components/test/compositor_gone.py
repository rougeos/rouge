"""An app of ours whose compositor goes away under it ends cleanly (T623): a status of its own (1),
the renderer's line in its log that says why, no signal and no core.

Our compositor, headless; in it the components' app window (test/app/appWindow.tsx), opened with
`--title-bar hidden` (the window's shape and its material told on the window's own connection,
shape.rs and material.rs: our objects on the renderer's display, which each round checks are
there), with the compositor's title bar (none of our objects), and `named`: two shaped windows, the
app's own and a further one, of an app with an id and a data folder, so that the desktop knows each by
a name (window_names.rs; app/windowNames.tsx; each round checks that the session was answered and both
names told).
Once its first frame is drawn, the compositor is ended, by SIGTERM and by SIGKILL, ROUNDS times
each, on each painter (gpu, cpu). Each round counts how the app ended: its exit status, or the
signal that ended it, or still running after END_BOUND_S.

Two cases end the compositor while the app is starting (T1583), a quarter of ROUNDS each. `early`:
before the compositor's first answer (it is stopped while the app connects, then killed), with the
app's JavaScript thread at work (app/busyThreads.cjs). `starting`: an app that runs without a
window, whose compositor is ended as it makes its first surface, before any frame.

    python3 packages/components/test/compositor_gone.py     # after building test/app/appWindow.tsx
                                                             # and test/app/windowNames.tsx

COMPOSITOR_GONE_ROUNDS sets the rounds (20, or fewer on a branch: tests/lib/rounds.py); COMPOSITOR_GONE_VARIANTS the windows
(shaped,plain,named,early,starting); COMPOSITOR_GONE_PAINTERS the painters (gpu,cpu). The compositor's binary as for
the painter's check (painter.py): KIT_COMPOSITOR, or target/compositor/rouge-compositor; without
one an UNJUDGED line, except on arm64 in the workflow, where a missing one is a FAIL.

Each case prints PASS or FAIL with its counts; the exit status is the number of failures."""
import collections, json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from rounds import Rounds  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "appWindow.mjs")
ROUNDS = int(os.environ.get("COMPOSITOR_GONE_ROUNDS", "20"))
VARIANTS = os.environ.get("COMPOSITOR_GONE_VARIANTS", "shaped,plain,named,early,starting").split(",")
PAINTERS = os.environ.get("COMPOSITOR_GONE_PAINTERS", "gpu,cpu").split(",")
SIGNALS = {"term": signal.SIGTERM, "kill": signal.SIGKILL}
# How long an app has to end once its compositor is gone.
END_BOUND_S = 5.0
# What the app says as it ends for that: the renderer's line as its loop ends on the lost
# connection ("run: OS windowing error: Wayland display read error: ..."), before it exits 1.
SAID = "OS windowing error"
NAMED_BUNDLE = os.path.join(HERE, "app", "dist", "windowNames.mjs")
# The `named` app's id, and the start of a line of the protocol (WAYLAND_DEBUG) in its log.
APP = "com.rougeos.test.CompositorGone"
BUSY = os.path.join(HERE, "app", "busyThreads.cjs")
# The cases that end the compositor while the app starts.
AT_START = ("early", "starting")
PROTOCOL_LINE = re.compile(r"\[ *\d+[.:]\d+")


def start_compositor(rt, name):
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
        env.pop(k, None)
    log = open(os.path.join(rt, "compositor.log"), "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1000x700", "--scale", "1", "--renderer", "pixman", "--socket", name,
         "--control", "--no-shell-folders"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    if not wait_for(lambda: os.path.exists(os.path.join(rt, name + ".control")), 15):
        comp.kill()
        comp.wait()
        raise RuntimeError("the compositor did not start: " + open(os.path.join(rt, "compositor.log"), errors="replace").read()[-2000:])
    return comp, log


def has_objects(a):
    """Whether the app has told the compositor its window's shape and its material."""
    r = a.inspect.call("window")
    return bool(r.get("shape")) and bool(r.get("material"))


def named_app(rt):
    """The folder a `named` app is started in, its data folder, and what its environment adds."""
    where, data = os.path.join(rt, "app"), os.path.join(rt, "apps", APP, "data")
    os.mkdir(where)
    os.makedirs(data)
    with open(os.path.join(where, "package.json"), "w") as f:
        json.dump({"name": "compositor-gone", "private": True, "kit": {"id": APP, "titleBar": "hidden", "size": [420, 300]}}, f)
    windows = [{"key": "a", "id": "doc-a"}, {"key": "b", "id": "doc-b"}]
    return where, data, {"XDG_DATA_HOME": data, "WAYLAND_DEBUG": "client", "NAMES_SOCK": os.path.join(rt, "names.sock"),
                         "NAMES_START": json.dumps(windows)}


def kept_app(rt):
    """The folder of an app that runs without a window: it stays when its window cannot be made."""
    where = os.path.join(rt, "app")
    os.mkdir(where)
    with open(os.path.join(where, "package.json"), "w") as f:
        json.dump({"name": "compositor-gone", "private": True,
                   "kit": {"id": APP, "size": [420, 300], "runsWithoutWindow": True}}, f)
    return where


def has_name(a, data):
    """Whether the desktop has answered the app's session (its id is kept) and been told both windows' names."""
    kept = os.path.join(data, ".window-session")
    return os.path.exists(kept) and open(a.err_path, errors="replace").read().count("restore_toplevel(") >= 2


def one_round(n, variant, painter, sig):
    """How the app ended: ("status", N), ("signal", NAME) or ("running", None), or ("no objects",
    None) or ("no name", None) when a shaped or a named window had none to end with; with its log's last lines and the seconds it
    took."""
    rt = tempfile.mkdtemp(prefix="kit-gone-", dir="/tmp")
    os.chmod(rt, 0o700)
    name = "gone-0"
    comp, log = start_compositor(rt, name)
    a = None
    try:
        args = ("--title-bar", "hidden") if variant == "shaped" else ()
        # A named window has no `--size`: that start's window would be a new one, with no name.
        bundle, cwd, size, data, more = BUNDLE, KIT, "640x400", None, {}
        if variant == "named":
            bundle, (cwd, data, more), size = NAMED_BUNDLE, named_app(rt), None
        if variant == "early":
            comp.send_signal(signal.SIGSTOP)
            more = {"NODE_OPTIONS": f"--require {BUSY}", "WAYLAND_DEBUG": "client"}
        elif variant == "starting":
            cwd, size, more = kept_app(rt), None, {"KIT_NEW_INSTANCE": "test", "WAYLAND_DEBUG": "client"}
        a = App(bundle=bundle, size=size, n=900 + n % 50, painter=painter, cwd=cwd, args=args,
                env=dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=name, **more))
        if variant in AT_START:
            needed = (".get_registry(", "busy threads started") if variant == "early" else (".create_surface(",)
            if not wait_for(lambda: all(n in open(a.err_path, errors="replace").read() for n in needed), 30, 0.003):
                return ("never came", " and ".join(needed)), [], 0.0
        else:
            a.wait_first_frame(30)
        if variant in ("shaped", "named"):
            a.wait_sockets()
            if not wait_for(lambda: has_objects(a), 10):
                return ("no objects", None), [str(a.inspect.call("window"))], 0.0
        if variant == "named" and not wait_for(lambda: has_name(a, data), 10):
            return ("no name", None), [f"session kept: {os.path.exists(os.path.join(data, '.window-session'))}"], 0.0
        if variant not in AT_START:
            time.sleep(0.2)
        t = time.monotonic()
        comp.send_signal(sig)
        comp.wait(10)
        try:
            code = a.p.wait(END_BOUND_S)
            took = time.monotonic() - t
            how = ("signal", signal.Signals(-code).name) if code < 0 else ("status", code)
        except subprocess.TimeoutExpired:
            took, how = END_BOUND_S, ("running", None)
            a.p.kill()
            a.p.wait()
        a.err.close()
        tail = [l.strip() for l in open(a.err_path, errors="replace").read().splitlines()
                if l.strip() and not PROTOCOL_LINE.match(l)][-3:]
        return how, tail, took
    finally:
        if comp.poll() is None:
            comp.kill()
            comp.wait()
        log.close()
        if a is not None and a.p.poll() is None:
            a.p.kill()
            a.p.wait()
        shutil.rmtree(rt, ignore_errors=True)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("compositor-gone", False, f"no compositor at {where}, and this run requires one")
            return 1
        print(f"UNJUDGED compositor-gone: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    n = 0
    for painter in PAINTERS:
        for variant in VARIANTS:
            for sname, sig in SIGNALS.items():
                if variant == "early" and sig != signal.SIGKILL:
                    continue  # a stopped compositor woken for SIGTERM may answer first
                counts, worst, said, slowest = collections.Counter(), None, 0, 0.0
                part = 4 if variant in AT_START else 1
                rounds = Rounds(max(1, ROUNDS // part), 10 // part)
                for _ in range(rounds.n):
                    n += 1
                    how, tail, took = one_round(n, variant, painter, sig)
                    label = f"{how[0]} {how[1]}" if how[1] is not None else how[0]
                    counts[label] += 1
                    slowest = max(slowest, took)
                    if how != ("status", 1):
                        worst = worst or {"how": label, "log": tail}
                    elif any(SAID in l for l in tail):
                        said += 1
                clean = counts["status 1"]
                check(f"compositor-gone.{painter}.{variant}.{sname}",
                      clean == rounds.n and said == rounds.n,
                      {"rounds": rounds.said, "ended": dict(counts), "said why": said, "slowest s": round(slowest, 2),
                       **({"first fault": worst} if worst else {})})
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
