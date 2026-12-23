"""A window opens at the size of its document (`<Window initialContentSize>`, T668;
docs/proposals/window-content-size.md). The fixture (app/contentSize.tsx) opens windows whose
documents have the sizes given, in an app that declares a first size of 920 by 620 and a minimum
of 500 by 320.

Every size the window's surface is committed with is read from the app's own Wayland requests
(WAYLAND_DEBUG): the first with a buffer is the first frame a person can see, and none after it
may differ. The window's place is read from our compositor and its content's size from the app
(the inspect interface's `drawn`). In our compositor, on a screen that gives a window 1440 by 820
points of room (1456 by 836 less 8 at each end), at scale 1 and 2, on both painters:

- `content-size.normal.*`: 864 by 540: the content is exactly that, the window that and what the
  frame draws around it (16 by 52).
- `content-size.small.*`: 320 by 200: the window is the app's minimum.
- `content-size.big-*.*`: a camera's picture, a panorama and a long page, in proportion: the window
  is within the room and the content keeps the picture's shape down to the minimum; and one cut on
  each side on its own. These need the room told to the app (the renderer's patch).
- `content-size.sidebar.*`, `content-size.frame.*`, `content-size.bare.*`: a sidebar beside the
  content; a frame with no `WindowContent`; no frame at all: the content is what was asked.
- `content-size.late-short.*`, `content-size.late-long.*`: the size known 60 ms after the first
  render, and 2 s after it, the window loading until then: the first opens at the document's size,
  the second at the app's first size, and stays.
- `content-size.again.*`: another size given to a window that is shown: nothing moves.
- `content-size.one-after-another.*`: windows of one process, one after another: each at its own
  document's size, and one with none at the app's first size, not the window's before it.
- `content-size.released.*`: in that case, what the app told our compositor for a window goes
  before the window does (shape.py, `outlived`).
- `content-size.windowless.*`: the same in an app that runs with no window and then opens one.
- `content-size.flag.*`: `--size` wins.
- `content-size.slow-compositor.*`: a compositor whose first answer to the window comes 2 s late,
  the rest at once: the size waits for that answer, which tells the room, and then is the
  document's. Meanwhile the thread that draws is free (it answers the inspect interface) and rests
  (its processor time over one second of the wait), instead of turning until the answer comes.
- `content-size.cost.*`: from the window's release to its first frame, with the prop and without:
  measured, not judged.

FAIL on main, where the prop does not exist. In the shard's own session (sway), the normal case
and the small one, so that nothing here is only ours.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Linux:

    python3 packages/components/test/content_size.py     # after building test/app/contentSize.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, signal, struct, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import OBJECT, REQUEST, Proxy, outlived  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "contentSize.mjs")
FIRST, MIN = (920, 620), (500, 320)
KIT_SECTION = {"id": "com.rougeos.test.ContentSize", "runsWithoutWindow": True, "size": list(FIRST), "minSize": list(MIN), "titleBar": "hidden"}
OUTPUT = (1456, 836)  # points
EDGE = 8  # what our compositor leaves at each end of the room it tells a window
# What the frame draws around its content card: the insets at its sides; the bar and the inset under it.
AROUND = (16, 52)
SETTLE_S = 0.5
ANSWERS_LATE_S = 2.0
# Of one second, what the drawing thread may use while it waits: a loop that turns uses all of it.
RESTS_WITHIN_S = 0.25
# How soon it answers while the window waits: a thread stopped in a wait of its own does not.
FREE_WITHIN_S = 0.3

# name: (the fixture's environment, the windows' sizes in order, the last content's size or None)
CASES = {
    "normal": ({"CONTENT_SIZES": "864x540"}, [(880, 592)], (864, 540)),
    "small": ({"CONTENT_SIZES": "320x200"}, [MIN], None),
    "big-camera": ({"CONTENT_SIZES": "6000x4000", "CONTENT_PROPORTIONAL": "1"}, [(1168, 820)], (1152, 768)),
    "big-panorama": ({"CONTENT_SIZES": "6000x500", "CONTENT_PROPORTIONAL": "1"}, [(1440, 320)], None),
    "big-long": ({"CONTENT_SIZES": "1200x8000", "CONTENT_PROPORTIONAL": "1"}, [(500, 820)], None),
    "big-cut": ({"CONTENT_SIZES": "800x20000"}, [(816, 820)], (800, 768)),
    "sidebar": ({"CONTENT_SIZES": "864x540", "CONTENT_LAYOUT": "sidebar"}, None, (864, 540)),
    "frame": ({"CONTENT_SIZES": "864x540", "CONTENT_LAYOUT": "frame"}, [(864, 584)], None),
    "bare": ({"CONTENT_SIZES": "864x540", "CONTENT_LAYOUT": "bare"}, [(864, 540)], None),
    "late-short": ({"CONTENT_SIZES": "864x540", "CONTENT_AFTER_MS": "60"}, [(880, 592)], (864, 540)),
    "late-long": ({"CONTENT_SIZES": "864x540", "CONTENT_AFTER_MS": "2000"}, [FIRST], None),
    "again": ({"CONTENT_SIZES": "864x540", "CONTENT_AGAIN": "1200x700"}, [(880, 592)], (864, 540)),
    "one-after-another": ({"CONTENT_SIZES": "864x540,none,320x200,700x500"}, [(880, 592), FIRST, MIN, (716, 552)], (700, 500)),
    "windowless": ({"CONTENT_SIZES": "864x540", "CONTENT_OPEN_AFTER_MS": "400"}, [(880, 592)], (864, 540)),
    "flag": ({"CONTENT_SIZES": "864x540"}, [(1000, 700)], None),
}
ARGS = {"windowless": ("--windowless",)}
SIZE_FLAG = {"flag": "1000x700"}
# How long after the first frame the last thing the fixture does has happened.
LASTS_S = {"late-long": 2.2, "again": 0.8, "one-after-another": 3 * 1.2 + 0.6}
FEW = ("normal", "small", "big-camera", "late-short", "one-after-another")


def windows(log):
    """The windows the app made, in order, from its requests: for each, the size its geometry had
    at every commit with a buffer on it."""
    out, surface_of, geometry, window, has_buffer = [], {}, {}, {}, {}
    for line in open(log, errors="replace"):
        m = REQUEST.search(line)
        if not m:
            continue
        kind, id_, what, args = m.groups()
        if kind == "xdg_wm_base" and what == "get_xdg_surface":
            made = dict(OBJECT.findall(args))
            if "xdg_surface" in made and "wl_surface" in made:
                surface_of[made["xdg_surface"]] = made["wl_surface"]
        elif kind == "xdg_surface" and what == "get_toplevel":
            s = surface_of.get(id_)
            window[s], has_buffer[s] = [], False
            geometry.pop(s, None)
            out.append(window[s])
        elif kind == "xdg_surface" and what == "set_window_geometry":
            n = [int(x) for x in re.findall(r"-?\d+", args)]
            geometry[surface_of.get(id_)] = tuple(n[2:4])
        elif kind == "wl_surface" and id_ in window:
            if what == "attach":
                has_buffer[id_] = not args.lstrip().startswith(("nil", "null", "None"))
            elif what == "commit" and has_buffer[id_]:
                window[id_].append(geometry.get(id_))
            elif what == "destroy":
                del window[id_]
    return out


class Session:
    """Our compositor, headless, at a scale."""

    def __init__(self, work, scale):
        self.name = f"content-size-{scale}"
        self.rt = os.path.join(work, self.name)
        os.mkdir(self.rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt)
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(self.rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.p = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{round(OUTPUT[0] * scale)}x{round(OUTPUT[1] * scale)}", "--scale", str(scale),
                                   "--renderer", "pixman", "--socket", self.name, "--control", "--no-shell-folders"],
                                  cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = os.path.join(self.rt, self.name + ".control")
        self.env = {"XDG_RUNTIME_DIR": self.rt, "WAYLAND_DISPLAY": self.name}

    def started(self):
        return wait_for(lambda: os.path.exists(self.ctl), 15)

    def window(self):
        shown = [w for w in ask(self.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        return tuple(round(shown[0][k]) for k in ("x", "y", "width", "height")) if len(shown) == 1 else None

    def stop(self):
        self.p.send_signal(signal.SIGTERM)
        try:
            self.p.wait(10)
        except subprocess.TimeoutExpired:
            self.p.kill()
        self.log.close()
        saved = os.path.join(KIT, "tests", "results", "content-size")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(self.log_path, os.path.join(saved, self.name + ".log"))


class LateProxy(Proxy):
    """A socket in front of the compositor's that holds back what it says to a window (the events
    of its xdg_surface and xdg_toplevel, the first configure among them) for a while from the
    moment the window names its app. Everything else goes on: an app that asks something else and
    waits for its answer gets it, so that its drawing thread is free and only its window waits."""

    WINDOW = ("xdg_surface", "xdg_toplevel")

    def __init__(self, path, target, app_id, wait_s):
        self.app_id, self.wait_s = app_id.encode(), wait_s
        self.named, self.answered = threading.Event(), threading.Event()
        self.objects = {}  # (connection, id): the interface, of those followed to the window
        self.tails = {}  # (connection, direction): the start of a message whose end is not there yet
        self.held = []
        super().__init__(path, target, hold_first=False)

    def messages(self, data, n, from_client):
        """The whole messages of a piece: the object, the opcode, the arguments, all its bytes."""
        data = self.tails.pop((n, from_client), b"") + data
        while len(data) >= 8:
            id, word = struct.unpack_from("=II", data)
            size = max(word >> 16, 8)
            if len(data) < size:
                break
            yield id, word & 0xFFFF, data[8:size], data[:size]
            data = data[size:]
        if data:
            self.tails[n, from_client] = data

    def passing(self, data, n, from_client):
        if from_client:
            for id, op, args, _ in self.messages(data, n, True):
                self.asked(n, id, op, args)
            return data
        on = []
        for id, op, args, whole in self.messages(data, n, False):
            if (id, op) == (1, 1):  # wl_display.delete_id: the id may be another object's next
                self.objects.pop((n, struct.unpack_from("=I", args)[0]), None)
            if self.named.is_set() and not self.answered.is_set() and self.objects.get((n, id)) in self.WINDOW:
                self.held.append(whole)
            else:
                on.append(whole)
        return b"".join(on)

    def asked(self, n, id, op, args):
        """A request of the app's: follows the objects from the registry to the window."""
        def made(interface, at=0):
            self.objects[n, struct.unpack_from("=I", args, at)[0]] = interface

        what = "wl_display" if id == 1 else self.objects.get((n, id))
        if (what, op) == ("wl_display", 1):
            made("wl_registry")
        elif (what, op) == ("wl_registry", 0):  # bind: name, interface, version, id
            length = struct.unpack_from("=I", args, 4)[0]
            if args[8:8 + length - 1] == b"xdg_wm_base":
                made("xdg_wm_base", 8 + (length + 3) // 4 * 4 + 4)
        elif (what, op) == ("xdg_wm_base", 2):
            made("xdg_surface")
        elif (what, op) == ("xdg_surface", 1):
            made("xdg_toplevel")
        elif (what, op) == ("xdg_toplevel", 3) and self.app_id in args and not self.named.is_set():
            self.named.set()
            threading.Timer(self.wait_s, self.answer, (n,)).start()

    def answer(self, n):
        with self.sending[False]:
            self.answered.set()
            try:
                self.clients[n].sendall(b"".join(self.held))
            except OSError:
                pass  # the app has gone


def drawing_thread_s(pid):
    """The processor time, in seconds, of the app's first thread, which runs its window."""
    with open(f"/proc/{pid}/task/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def slow_compositor(folder, painter, where, session):
    proxy = LateProxy(os.path.join(session.rt, f"late-{painter}"), os.path.join(session.rt, session.name), KIT_SECTION["id"], ANSWERS_LATE_S)
    try:
        with started(f"content-size.slow-compositor.{where}", folder, painter, {**session.env, "WAYLAND_DISPLAY": f"late-{painter}", "CONTENT_SIZES": "864x540", "WAYLAND_DEBUG": "client"}) as a:
            named = proxy.named.wait(60)
            time.sleep(0.6)
            before = drawing_thread_s(a.p.pid)
            time.sleep(1.0)
            used = drawing_thread_s(a.p.pid) - before
            # The drawing thread answers this one itself: it is free, and not stopped somewhere.
            at = time.monotonic()
            a.inspect.call("drawn", ids=["cs-content"])
            answers_s = time.monotonic() - at
            shown_early, waited = any(windows(a.err_path)), bool(proxy.held) and not proxy.answered.is_set()
            shown = wait_for(lambda: any(windows(a.err_path)) or a.p.poll() is not None, 30, 0.05) and a.p.poll() is None
            time.sleep(SETTLE_S)
            seen = [sorted(set(w), key=w.index) for w in windows(a.err_path)]
            check(f"content-size.slow-compositor.{where}", named and waited and not shown_early and bool(shown) and seen == [[(880, 592)]] and used < RESTS_WITHIN_S and answers_s < FREE_WITHIN_S,
                  {"frames": seen, "shown_before_the_answer": shown_early, "drawing_thread_s_of_1": round(used, 2), "drawing_thread_answers_in_s": round(answers_s, 3), "still_waiting_after_it": waited})
    finally:
        proxy.close()


def start(folder, painter, env, size=None, args=()):
    return App(bundle=BUNDLE, size=size, n=0, painter=painter, cwd=folder, args=args, env={"KIT_NEW_INSTANCE": "test", **env})


def said(a):
    """The last the app wrote, the libraries' own tracing of the display's protocol aside."""
    lines = [l.strip()[:300] for l in open(a.err_path, errors="replace")]
    return [l for l in lines if l and not re.search(r"\b(wl|xdg|wp|zwp|zxdg|rouge)_\w+[@#]\d+", l)][-10:]


def ended(a, within=5.0):
    """How the app ended (its status; below 0, the signal that ended it), or that it did not."""
    try:
        return {"status": a.p.wait(within)}
    except subprocess.TimeoutExpired:
        return "no: it is still running"


@contextlib.contextmanager
def started(name, folder, painter, env, size=None, args=()):
    """The app, stopped at the end. One that is gone when it is asked something (its socket refuses,
    its process is not there) is a FAIL of `name` that says how it ended, and the next case runs."""
    a = start(folder, painter, env, size, args)
    try:
        yield a
    except (OSError, ValueError) as e:  # no answer, or half of one
        check(name, False, {"error": f"{type(e).__name__}: {e}", "ended": ended(a), "stderr": said(a),
                            "frames": [sorted(set(w), key=w.index) for w in windows(a.err_path)]})
    finally:
        a.stop()


def run(folder, case, painter, where, env, session=None):
    """One case: the sizes of every frame of every window, and at the end the window's place and
    its content's size."""
    given, want, content = CASES[case]
    with started(f"content-size.{case}.{where}", folder, painter, {**env, **given, "WAYLAND_DEBUG": "client"}, SIZE_FLAG.get(case), ARGS.get(case, ())) as a:
        shown = wait_for(lambda: any(windows(a.err_path)) or a.p.poll() is not None, 60, 0.05) and a.p.poll() is None
        time.sleep(LASTS_S.get(case, 0) + SETTLE_S)
        seen = [sorted(set(w), key=w.index) for w in windows(a.err_path)]
        drawn = None
        if shown:
            a.wait_sockets()
            found = (a.inspect.call("drawn", ids=["cs-content", "cs-area"]) or {})
            box = (found.get("cs-content") or found.get("cs-area") or {}).get("bounds")
            drawn = tuple(round(x, 2) for x in box[2:]) if box else None
        placed = session.window() if session and shown else None
        # Each window with one size from its first frame to its last.
        ok = bool(shown) and bool(seen) and all(len(w) == 1 for w in seen)
        if want is not None:
            ok = ok and [w[0] for w in seen] == want
        if content is not None:
            ok = ok and drawn is not None and all(abs(d - c) < 1 for d, c in zip(drawn, content))
        if session:
            x, y, w, h = placed or (0, 0, 0, 0)
            inside = x >= EDGE and y >= EDGE and x + w <= OUTPUT[0] - EDGE and y + h <= OUTPUT[1] - EDGE
            ok = ok and inside and (w, h) == seen[-1][0]
        check(f"content-size.{case}.{where}", ok, {
            "document": given["CONTENT_SIZES"], "frames": seen, "wanted": want, "content": drawn, "content_wanted": content, "placed": placed,
            **({} if ok else {"ended": ended(a, 0), "stderr": said(a)})})
        if session and len(seen) > 1:
            asked = outlived(a.err_path)
            check(f"content-size.released.{where}", min(asked["made"].values()) >= len(seen) and not asked["kept"] and not asked["late"], {"windows": len(seen), **asked})


def release_to_first_frame(folder, painter, env, sizes):
    a = start(folder, painter, {**env, "CONTENT_SIZES": sizes, "KIT_TRACE_LAUNCH": "1"})
    try:
        def traced():
            text = open(a.err_path, errors="replace").read()
            at = dict(re.findall(r'\{"event":"trace-launch","what":"(release|first-frame)","ms":([0-9.]+)', text))
            return at if len(at) == 2 else None
        at = wait_for(lambda: traced() or a.p.poll() is not None, 60, 0.02)
        return round(float(at["first-frame"]) - float(at["release"]), 1) if isinstance(at, dict) else None
    finally:
        a.stop()


def cost(folder, painter, where, env):
    """Not judged: a window sized by its document against one that is not, one after the other."""
    with_size, without = [], []
    for _ in range(5):
        with_size.append(release_to_first_frame(folder, painter, env, "864x540"))
        without.append(release_to_first_frame(folder, painter, env, "none"))
    print(f"MEASURE content-size.cost.{where}: release to first frame, ms: with a size {with_size}, without {without}", flush=True)


def main():
    if not os.path.exists(BUNDLE):
        check("content-size.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    only = [c for c in os.environ.get("CONTENT_SIZE_CASES", "").split(",") if c]
    work = tempfile.mkdtemp(prefix="kit-content-size-", dir="/tmp")
    try:
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "content-size", "private": True, "kit": KIT_SECTION}, f)
        for case in ("normal", "small"):
            # The platform's own title bar here, so the window's size is not named: the content's is.
            if not only or case in only:
                run(work, case, "cpu", "sway", {})
        if not os.access(COMPOSITOR, os.X_OK):
            if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
                check("content-size.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
            else:
                print(f"UNJUDGED content-size.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
            return len(failures)
        # Every case on each painter and at each scale once; a few in the other two pairs.
        for scale, painters in ((1, (("cpu", CASES), ("gpu", FEW))), (2, (("gpu", CASES), ("cpu", FEW)))):
            session = Session(work, scale)
            try:
                if not session.started():
                    check(f"content-size.ours.{scale}x", False, open(session.log_path, errors="replace").read()[-1500:])
                    continue
                for painter, cases in painters:
                    for case in cases:
                        if not only or case in only:
                            run(work, case, painter, f"{painter}.{scale}x", session.env, session)
                    if cases is CASES and (not only or "slow-compositor" in only):
                        slow_compositor(work, painter, f"{painter}.{scale}x", session)
                    if cases is CASES and (not only or "cost" in only):
                        cost(work, painter, f"{painter}.{scale}x", session.env)
            finally:
                session.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
