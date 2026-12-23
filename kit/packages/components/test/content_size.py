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
- `content-size.windowless.*`: the same in an app that runs with no window and then opens one.
- `content-size.flag.*`: `--size` wins.
- `content-size.slow-compositor.*`: a compositor that answers the window's first requests 2 s late:
  the size waits for its answer, which tells the room, and then is the document's; and the app's
  thread that draws rests meanwhile (its processor time over one second of the wait), instead of
  turning until the answer comes.
- `content-size.cost.*`: from the window's release to its first frame, with the prop and without:
  measured, not judged.

FAIL on main, where the prop does not exist. In the shard's own session (sway), the normal case
and the small one, so that nothing here is only ours.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Linux:

    python3 packages/components/test/content_size.py     # after building test/app/contentSize.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import Proxy  # noqa: E402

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

# A request as either of the libraries' own tracing writes it: `wl_surface#23.commit()`, `wl_surface@23.commit()`.
REQUEST = re.compile(r"->\s+(\w+)[@#](\d+)\.(\w+)\s*\(([^\n]*)\)")
OBJECT = re.compile(r"(\w+)[@#](\d+)")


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
        self.p = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{OUTPUT[0] * scale}x{OUTPUT[1] * scale}", "--scale", str(scale),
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
    """A socket in front of the compositor's that holds its answers for a while from the moment a
    window names its app (`set_app_id`, just before the commit its first configure answers)."""

    def __init__(self, path, target, app_id, wait_s):
        self.app_id, self.wait_s = app_id.encode(), wait_s
        self.named = threading.Event()
        self.until = 0.0
        super().__init__(path, target, hold_first=False)

    def passing(self, data, from_client):
        if from_client and self.app_id in data and not self.named.is_set():
            self.until = time.monotonic() + self.wait_s
            self.named.set()
        elif not from_client:
            time.sleep(max(0.0, self.until - time.monotonic()))


def drawing_thread_s(pid):
    """The processor time, in seconds, of the app's first thread, which runs its window."""
    with open(f"/proc/{pid}/task/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def slow_compositor(folder, painter, where, session):
    proxy = LateProxy(os.path.join(session.rt, f"late-{painter}"), os.path.join(session.rt, session.name), KIT_SECTION["id"], ANSWERS_LATE_S)
    a = start(folder, painter, {**session.env, "WAYLAND_DISPLAY": f"late-{painter}", "CONTENT_SIZES": "864x540", "WAYLAND_DEBUG": "client"})
    try:
        named = proxy.named.wait(60)
        time.sleep(0.8)
        before, shown_early = drawing_thread_s(a.p.pid), any(windows(a.err_path))
        time.sleep(1.0)
        used = drawing_thread_s(a.p.pid) - before
        waiting = time.monotonic() < proxy.until
        shown = wait_for(lambda: any(windows(a.err_path)) or a.p.poll() is not None, 30, 0.05) and a.p.poll() is None
        time.sleep(SETTLE_S)
        seen = [sorted(set(w), key=w.index) for w in windows(a.err_path)]
        check(f"content-size.slow-compositor.{where}", named and waiting and not shown_early and bool(shown) and seen == [[(880, 592)]] and used < RESTS_WITHIN_S,
              {"frames": seen, "shown_before_the_answer": shown_early, "drawing_thread_s_of_1": round(used, 2), "still_waiting_after_it": waiting})
    finally:
        a.stop()
        proxy.close()


def start(folder, painter, env, size=None, args=()):
    return App(bundle=BUNDLE, size=size, n=0, painter=painter, cwd=folder, args=args, env={"KIT_NEW_INSTANCE": "test", **env})


def run(folder, case, painter, where, env, session=None):
    """One case: the sizes of every frame of every window, and at the end the window's place and
    its content's size."""
    given, want, content = CASES[case]
    a = start(folder, painter, {**env, **given, "WAYLAND_DEBUG": "client"}, SIZE_FLAG.get(case), ARGS.get(case, ()))
    try:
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
            **({} if ok else {"stderr": [l.strip()[:200] for l in open(a.err_path, errors="replace") if "wl_" not in l and "xdg_" not in l and "wp_" not in l][-6:]})})
    finally:
        a.stop()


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
