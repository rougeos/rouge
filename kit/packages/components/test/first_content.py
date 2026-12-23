"""A window's first presentation waits for its first content (T590; docs/proposals/
first-content.md). The fixture (app/firstContent.tsx) reads its rows some time after its first
render, as a folder's entries are read, and shows a scroller that says it is loading until then.
Which of the two scrollers each drawn frame holds is read from the scroll recorder
(KIT_SCROLL_RECORD, its `keys` lines, written by the frame that changes them). Checked, on both
painters, for an app that runs without a window and for one that does not:

- `first-content.holds.*`: an app that says it is loading (`<Window isLoading>`) and whose rows
  come 100 ms after its first render: the first frame drawn already holds the rows. FAIL on main,
  where the first frame shows the loading state, or nothing (the CPU painter draws a frame
  before the first commit). 100 ms and not 50: the GPU painter's first frame came about 70 ms
  after the first render on the remote machine, so a read of 50 ms was over before it on main.
- `first-content.bound.*`: the same with rows that take 2 s: the window is let go at the bound,
  150 ms from its first commit (between 100 and 400 ms here), and shown at once (SHOWN_WITHIN_MS)
  with its loading state, before the rows. FAIL on main, where it is shown at its first commit.
  Both times are the app's own (KIT_TRACE_LAUNCH's `first-commit`, `release` and `first-frame`).
  The time from the first render to the first frame is printed, not judged: on the GPU painter it
  holds the graphics driver's start as well, which took three times as long in 3 of 54 arm64 runs.
- `first-content.unasked.*`: an app that does not say: shown before its rows, with its loading
  state, as before (its time from the first render to the first frame is printed, not judged).
- `first-content.stays.*`: once shown, a later `isLoading` does not hide the window.
- `first-content.no-empty-frame.*`: every window holds its first present until the app's first
  commit: the first frame drawn holds the app's tree, never nothing. FAIL on main on the CPU
  painter, which draws a frame of nothing first (12 starts of 12, T590's measurement).
- `first-content.first-commit-held.*`: an app whose first render comes 3 s late (its JavaScript
  busy): nothing is presented until its first commit, whose frame is the first presented, and at
  1 s the journal says the window is still held, naming the app (the owner's answer:
  docs/proposals/first-content.md). FAIL on main, where a frame of nothing is
  presented at once.
- `first-content.offscreen-not-held.*`: an off-screen picture (`renderPicture`) asked before the
  window's first render, while the window is held, comes back in well under 1 s
  (`PICTURE_WITHIN_MS`), and the window's first drawn frame then holds content. Off-screen paths
  never see the hold.
- `first-content.launch-during-hold.*`, `first-content.quit-during-hold.*`: an Activate sent while
  the window is held (the app's JavaScript busy for its first 1.5 s) is answered before any frame
  is presented and reaches the app once it runs; the session's end then (SIGTERM, as the session
  stops the app's unit) ends the process with no frame presented. FAIL on main, where a frame is
  presented at once.
- `first-content.content-after-quit.*`: the same end, told QUIT_BEFORE_MS before an app that is busy
  for 3 s is free, and that takes CLOSING_MS to close: its window is made and held by then, and its
  first content is committed after the end was asked for and before the app has closed. No frame is
  presented (T884). Without the framework's part the window shows for that moment. The app must have
  rendered and been told `closing`, or the case did not come about: an end asked for before the
  window is made (a slow start of the graphics) ends the process at once. It is then tried once
  more with 5 s, and fails if it does not come about again.

Linux, in the shard's sway session:

    python3 packages/components/test/first_content.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, window_rect  # noqa: E402
from painter import wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "firstContent.mjs")
KEPT = {"id": "com.rougeos.test.FirstContent", "runsWithoutWindow": True}
PLAIN = {"id": "com.rougeos.test.FirstContentPlain"}
# The bound the framework holds a window for (docs/proposals/first-content.md), and the room
# around it that a loaded machine needs.
BOUND_MS = 150
# At 1 s from the window's making with no first commit, the journal says the window is still held
# (docs/proposals/first-content.md).
STILL_HELD = "its window is still held: no first commit"
BLOCK_MS = 3000
# An off-screen picture of a small tree, asked while the window is held: its own thread and
# runtime, a first one included (fonts, the CPU painter made).
PICTURE_WITHIN_MS = 500
HELD_BLOCK_MS = 1500
CLOSING_MS = 150  # under the framework's bound for closing, 200 ms
QUIT_BLOCKS_MS = (3000, 5000)
QUIT_BEFORE_MS = 1000  # under the framework's wait for an app's thread that has not connected, 2 s
BOUND_FROM_MS, BOUND_TO_MS = 100, 400
# From a window's release to its first frame: 33 ms at most in 81 hosted runs, on either painter.
SHOWN_WITHIN_MS = 100
SLOW_READ_MS = 2000
# When the rows come in `unasked`, and the second read begins in `stays`: after the first frame,
# or there is nothing to judge. The CPU painter's comes 3 ms after the first render; the GPU
# painter's after 100 to 210 ms, and up to 630 on a hosted runner that was slow.
LATER_MS = {"cpu": 300, "gpu": 1500}


class Run:
    """One start of the fixture in a folder of its own, recorded."""

    def __init__(self, work, label, kit, painter, env, own_name=False):
        self.dir = os.path.join(work, label)
        os.mkdir(self.dir)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "first-content-" + label, "private": True, "kit": kit}, f)
        self.out = os.path.join(self.dir, "out.jsonl")
        self.rec = os.path.join(self.dir, "frames.jsonl")
        self.a = App(bundle=BUNDLE, size="400x300", n=0, painter=painter, cwd=self.dir,
                     env={"FIRST_CONTENT_OUT": self.out, "KIT_SCROLL_RECORD": self.rec,
                          "KIT_SCROLL_RECORD_KEYS": "fc-loading,fc-content", "KIT_NEW_INSTANCE": None if own_name else "test", **env})
        self.id = kit["id"]

    def lines(self, path):
        try:
            return [json.loads(l) for l in open(path, errors="replace") if l.strip()]
        except (OSError, ValueError):
            return []

    def keys(self):
        """What each drawn frame that changed it held: "loading", "content" or "none"."""
        out = []
        for e in self.lines(self.rec):
            if e.get("k") != "keys":
                continue
            found = e.get("found", {})
            held = "content" if found.get("fc-content") else "loading" if found.get("fc-loading") else "none"
            out.append({"t": e.get("t"), "held": held})
        return out

    def presented(self):
        """When each drawn frame reached the screen, in ms on the recorder's clock (from the
        backend's start)."""
        return [e["t"] * 1000 for e in self.lines(self.rec) if e.get("k") == "pr" and e.get("t") is not None]

    def call(self, member, *args):
        p = subprocess.run(["gdbus", "call", "--session", "--dest", self.id, "--object-path", "/" + self.id.replace(".", "/"), "--method",
                            f"org.freedesktop.Application.{member}", *args], capture_output=True, text=True, timeout=20)
        return p.returncode, (p.stdout + p.stderr).strip()

    def owns_name(self):
        p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                            "--method", "org.freedesktop.DBus.NameHasOwner", self.id], capture_output=True, text=True, timeout=10)
        return "true" in p.stdout

    def events(self, name):
        return [e for e in self.lines(self.out) if e.get("event") == name]

    def first_frame(self):
        try:
            for line in open(self.a.err_path, errors="replace"):
                m = re.search(r'\{"event":"first-frame"[^{}]*\}', line)
                if m:
                    return json.loads(m.group(0))
        except OSError:
            pass
        return None

    def traced(self):
        """The `trace-launch` lines of a window's first content (KIT_TRACE_LAUNCH), by name."""
        seen = {}
        try:
            for line in open(self.a.err_path, errors="replace"):
                m = re.search(r'\{"event":"trace-launch","what":"(first-commit|release|first-frame)"[^{}]*\}', line)
                if m:
                    seen.setdefault(m.group(1), json.loads(m.group(0)))
        except OSError:
            pass
        return seen

    def first_render_at(self):
        renders = [e for e in self.lines(self.out) if e.get("event") == "render"]
        return renders[0]["at"] if renders else None

    def stop(self):
        self.a.stop()


def started(work, label, kit, painter, env, until_content=True):
    r = Run(work, label, kit, painter, env)
    wait_for(lambda: r.first_frame() or r.a.p.poll() is not None, 30, 0.01)
    if until_content:
        wait_for(lambda: any(k["held"] == "content" for k in r.keys()), 10, 0.01)
    else:
        wait_for(lambda: r.keys(), 10, 0.01)
    return r


def main():
    if not os.path.exists(BUNDLE):
        check("first-content.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-first-content-", dir="/tmp")
    for painter in ("cpu", "gpu"):
        for kind, kit in (("kept", KEPT), ("plain", PLAIN)):
            name = f"{kind}.{painter}"

            r = started(work, f"holds-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_SAYS": "1", "FIRST_CONTENT_READ_MS": "100"})
            try:
                k = r.keys()
                check(f"first-content.holds.{name}", bool(k) and k[0]["held"] == "content",
                      {"frames": k[:4], "first_frame": r.first_frame(), "stderr": None if k else open(r.a.err_path, errors="replace").read()[-600:]})
            finally:
                r.stop()

            r = started(work, f"bound-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_SAYS": "1", "FIRST_CONTENT_READ_MS": str(SLOW_READ_MS), "KIT_TRACE_LAUNCH": "1"})
            try:
                k = [f for f in r.keys() if f["held"] != "none"]
                ff, at, t = r.first_frame(), r.first_render_at(), r.traced()
                traced = all(n in t for n in ("first-commit", "release", "first-frame"))
                held_ms = round(t["release"]["ms"] - t["first-commit"]["ms"], 1) if traced else None
                shown_ms = round(t["first-frame"]["ms"] - t["release"]["ms"], 1) if traced else None
                check(f"first-content.bound.{name}", traced and BOUND_FROM_MS <= held_ms <= BOUND_TO_MS and 0 <= shown_ms <= SHOWN_WITHIN_MS
                      and [f["held"] for f in k[:2]] == ["loading", "content"],
                      {"frames": k[:4], "first_commit_to_release_ms": held_ms, "release_to_first_frame_ms": shown_ms,
                       "first_render_to_first_frame_ms": round(ff["ms"] - at) if ff and at else None})
            finally:
                r.stop()

            r = started(work, f"unasked-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_READ_MS": str(LATER_MS[painter])})
            try:
                every = r.keys()
                check(f"first-content.no-empty-frame.{name}", bool(every) and every[0]["held"] != "none", {"frames": every[:3]})
                # A frame drawn before the tree's first commit holds neither (as on main).
                k = [f for f in r.keys() if f["held"] != "none"]
                ff, at = r.first_frame(), r.first_render_at()
                held_ms = round(ff["ms"] - at) if ff and at else None
                check(f"first-content.unasked.{name}", bool(k) and k[0]["held"] == "loading" and len(k) >= 2 and k[1]["held"] == "content",
                      {"frames": k[:4], "first_render_to_first_frame_ms": held_ms})
            finally:
                r.stop()

            r = started(work, f"stays-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_SAYS": "1", "FIRST_CONTENT_READ_MS": "50", "FIRST_CONTENT_AGAIN_MS": str(LATER_MS[painter])})
            try:
                wait_for(lambda: any(e.get("again") for e in r.lines(r.out)), 5, 0.01)
                time.sleep(0.4)
                k = r.keys()
                shown = window_rect(r.a.p.pid)
                check(f"first-content.stays.{name}", bool(shown) and len(k) >= 2 and k[-1]["held"] == "loading" and r.a.p.poll() is None,
                      {"frames": k[:5], "window": shown})
            finally:
                r.stop()

            # Hold 1, however long: the first render 3 s late, the window held until it.
            r = Run(work, f"late-{kind}-{painter}", {**kit, "id": kit["id"] + "Late"}, painter, {"FIRST_CONTENT_BLOCK_MS": str(BLOCK_MS)})
            try:
                wait_for(lambda: any(k["held"] != "none" for k in r.keys()) or r.a.p.poll() is not None, BLOCK_MS / 1000 + 10, 0.02)
                time.sleep(0.3)
                shown, k = r.presented(), r.keys()
                said = [l for l in open(r.a.err_path, errors="replace") if STILL_HELD in l]
                check(f"first-content.first-commit-held.{name}", bool(shown) and bool(k) and k[0]["held"] != "none" and len(said) == 1 and kit["id"] + "Late" in said[0],
                      {"first_presented_ms": round(shown[0]) if shown else None, "frames": k[:3], "journal": [l.strip()[-160:] for l in said[:2]]})
            finally:
                r.stop()

            # Launches and a quit while the window is held (the JavaScript busy for its first 1.5 s;
            # its name is served by its own thread meanwhile).
            r = Run(work, f"held-launch-{kind}-{painter}", {**kit, "id": kit["id"] + "Held"}, painter, {"FIRST_CONTENT_BLOCK_MS": str(HELD_BLOCK_MS)}, own_name=True)
            try:
                owned = wait_for(lambda: r.owns_name() or r.a.p.poll() is not None, 10, 0.02) and r.a.p.poll() is None
                code, said = r.call("Activate", "{}") if owned else (None, "the app did not own its name")
                shown_at_answer = r.presented()
                got = wait_for(lambda: r.events("launch"), HELD_BLOCK_MS / 1000 + 10, 0.02)
                check(f"first-content.launch-during-hold.{name}", bool(owned) and code == 0 and shown_at_answer == [] and bool(got),
                      {"answer": [code, said[-160:]], "presented_at_answer_ms": [round(t) for t in shown_at_answer[:2]], "launches": r.events("launch")[:3]})
            finally:
                r.stop()
            r = Run(work, f"held-quit-{kind}-{painter}", {**kit, "id": kit["id"] + "Quit"}, painter, {"FIRST_CONTENT_BLOCK_MS": str(HELD_BLOCK_MS)}, own_name=True)
            try:
                owned = wait_for(lambda: r.owns_name() or r.a.p.poll() is not None, 10, 0.02) and r.a.p.poll() is None
                t = time.monotonic()
                if owned:
                    r.a.p.terminate()
                ended = wait_for(lambda: r.a.p.poll() is not None, HELD_BLOCK_MS / 1000 + 5, 0.02)
                ms = round((time.monotonic() - t) * 1000)
                check(f"first-content.quit-during-hold.{name}", bool(owned) and bool(ended) and r.presented() == [],
                      {"owned": bool(owned), "status": r.a.p.poll(), "end_ms": ms, "presented_ms": [round(t) for t in r.presented()[:2]]})
            finally:
                r.stop()
            # The quit asked for first, the first content after it, the app's end after both.
            for n, block in enumerate(QUIT_BLOCKS_MS):
                r = Run(work, f"late-content-{n}-{kind}-{painter}", {**kit, "id": f"{kit['id']}LateContent{n}"}, painter,
                        {"FIRST_CONTENT_BLOCK_MS": str(block), "FIRST_CONTENT_CLOSING_MS": str(CLOSING_MS)})
                try:
                    busy = wait_for(lambda: r.events("block"), 10, 0.02)
                    if busy:
                        time.sleep(max(0, busy[0]["at"] / 1000 + (block - QUIT_BEFORE_MS) / 1000 - time.time()))
                    early = r.first_render_at() is not None
                    r.a.p.terminate()
                    ended = wait_for(lambda: r.a.p.poll() is not None, block / 1000 + 5, 0.02)
                    rendered, told, shown = r.first_render_at() is not None, r.events("closing"), r.presented()
                    came_about = bool(busy) and not early and rendered and bool(told)
                    saw = {"busy_ms": block, "rendered_before_the_quit": early, "rendered": rendered, "closing": [e.get("reason") for e in told],
                           "status": r.a.p.poll(), "presented_ms": [round(t) for t in shown[:3]]}
                finally:
                    r.stop()
                if came_about or shown:
                    break
            check(f"first-content.content-after-quit.{name}", came_about and bool(ended) and shown == [], saw)
            # An off-screen picture while the window is held.
            r = Run(work, f"picture-{kind}-{painter}", {**kit, "id": kit["id"] + "Picture"}, painter, {"FIRST_CONTENT_PICTURE": "1"})
            try:
                pic = wait_for(lambda: r.events("picture"), 10, 0.02)
                wait_for(lambda: any(k["held"] != "none" for k in r.keys()) or r.a.p.poll() is not None, 10, 0.02)
                p, k = (pic or [{}])[0], r.keys()
                check(f"first-content.offscreen-not-held.{name}", bool(pic) and "error" not in p and p.get("ms", 10**6) < PICTURE_WITHIN_MS
                      and bool(k) and k[0]["held"] != "none", {"picture": p, "frames": k[:3]})
            finally:
                r.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
