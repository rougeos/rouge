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
- `first-content.bound.*`: the same with rows that take 2 s: the window is shown at the bound,
  150 ms from its first commit (between 100 and 400 ms here), with its loading state, long before
  the rows. FAIL on main, where it is shown at its first commit.
- `first-content.unasked.*`: an app that does not say: shown before its rows, with its loading
  state, as before (its time from the first render to the first frame is printed, not judged).
- `first-content.stays.*`: once shown, a later `isLoading` does not hide the window.

Linux, in the shard's sway session:

    python3 packages/components/test/first_content.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, sys, tempfile, time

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
BOUND_FROM_MS, BOUND_TO_MS = 100, 400
SLOW_READ_MS = 2000


class Run:
    """One start of the fixture in a folder of its own, recorded."""

    def __init__(self, work, label, kit, painter, env):
        self.dir = os.path.join(work, label)
        os.mkdir(self.dir)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "first-content-" + label, "private": True, "kit": kit}, f)
        self.out = os.path.join(self.dir, "out.jsonl")
        self.rec = os.path.join(self.dir, "frames.jsonl")
        self.a = App(bundle=BUNDLE, size="400x300", n=0, painter=painter, cwd=self.dir,
                     env={"FIRST_CONTENT_OUT": self.out, "KIT_SCROLL_RECORD": self.rec,
                          "KIT_SCROLL_RECORD_KEYS": "fc-loading,fc-content", "KIT_NEW_INSTANCE": "test", **env})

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

    def first_frame(self):
        try:
            for line in open(self.a.err_path, errors="replace"):
                m = re.search(r'\{"event":"first-frame"[^{}]*\}', line)
                if m:
                    return json.loads(m.group(0))
        except OSError:
            pass
        return None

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

            r = started(work, f"bound-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_SAYS": "1", "FIRST_CONTENT_READ_MS": str(SLOW_READ_MS)})
            try:
                k = [f for f in r.keys() if f["held"] != "none"]
                ff, at = r.first_frame(), r.first_render_at()
                held_ms = round(ff["ms"] - at) if ff and at else None
                gap = round((k[1]["t"] - k[0]["t"]) * 1000) if len(k) >= 2 else None
                check(f"first-content.bound.{name}", bool(k) and k[0]["held"] == "loading" and held_ms is not None
                      and BOUND_FROM_MS <= held_ms <= BOUND_TO_MS and len(k) >= 2 and k[1]["held"] == "content" and gap >= SLOW_READ_MS - BOUND_TO_MS - 300,
                      {"frames": k[:4], "first_render_to_first_frame_ms": held_ms, "loading_to_content_ms": gap})
            finally:
                r.stop()

            r = started(work, f"unasked-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_READ_MS": "300"})
            try:
                # A frame drawn before the tree's first commit holds neither (as on main).
                k = [f for f in r.keys() if f["held"] != "none"]
                ff, at = r.first_frame(), r.first_render_at()
                held_ms = round(ff["ms"] - at) if ff and at else None
                check(f"first-content.unasked.{name}", bool(k) and k[0]["held"] == "loading" and len(k) >= 2 and k[1]["held"] == "content",
                      {"frames": k[:4], "first_render_to_first_frame_ms": held_ms})
            finally:
                r.stop()

            r = started(work, f"stays-{kind}-{painter}", kit, painter, {"FIRST_CONTENT_SAYS": "1", "FIRST_CONTENT_READ_MS": "50", "FIRST_CONTENT_AGAIN_MS": "300"})
            try:
                wait_for(lambda: any(e.get("again") for e in r.lines(r.out)), 5, 0.01)
                time.sleep(0.4)
                k = r.keys()
                shown = window_rect(r.a.p.pid)
                check(f"first-content.stays.{name}", bool(shown) and len(k) >= 2 and k[-1]["held"] == "loading" and r.a.p.poll() is None,
                      {"frames": k[:5], "window": shown})
            finally:
                r.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
