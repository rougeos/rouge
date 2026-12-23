#!/usr/bin/env python3
"""The first frame of a window that makes its picture at the size it is shown (`useViewSize` in a
`<Window isLoading>`, T865). The app (app/firstSize.tsx) follows the size of its box and makes a
picture of that size, which takes 20 ms; it is loading until then. For a window at the app's first
size (`fill`), at its document's (`document`) and at what the screen has room for (`big`; `late`: the
same, the document's size read 40 ms after the first render and the box there from then on), or at the
size the person left it, over its document's (`kept`, T565):

- `first-size.first.*`: the first frame drawn holds the picture, not the loading state. FAIL where
  the app is told its size only once the window is drawn, or where the window is shown before its
  wait has ended. A window waits 150 ms for an app that is loading, and then shows its loading state,
  as it should: a start on a machine too busy for that (the app was told its size in time and was
  slower, or the window's own thread came late to its release too) is not judged and is made again.
  UNJUDGED when it is so `STARTS` times (T1111); a FAIL (`first-size.judged`) when no case was judged.
- `.told.*`: the app was told one size, its box's as shown: never the one the window had before it
  took its document's.
- `.made.*`: one picture was made, at the display's scale: on our compositor, at 1.5 and 2, which
  says the scale before the first frame. In the session's own compositor (sway) and on macOS the
  pictures and their scales are printed, not judged: where the scale comes later, a second is made.
- `.window.*` (our compositor): every frame of the window has one size.

Our compositor's binary as for the painter's check (painter.py); without one an UNJUDGED line,
except on arm64 in the workflow, where a missing one is a FAIL. The workflow's macOS job runs the
first three (with KIT_ADDON). Exit status: the number of failures."""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged  # noqa: E402
from kitapp import App, find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "firstSize.mjs")
KIT_SECTION = {"id": "com.rougeos.test.FirstSize", "size": [920, 620], "minSize": [500, 320], "titleBar": "hidden"}
DOCUMENTS = {"fill": "", "document": "864x540", "big": "6000x4000", "late": "6000x4000", "kept": "864x540"}
KEPT = {"kept": "800x500"}
KNOWN_MS = {"late": "40"}
NEAR = 0.05
STARTS = 3
# The window's wait, 150 ms (first_content.rs), less the time between the two lines of the log.
WAIT_MS = 145
# From the release to the size it tells: a few ms, and more than this on a thread that is kept waiting.
LATE_MS = 50
judged = []


def lines(path, holding=""):
    try:
        return [json.loads(l) for l in open(path, errors="replace").read().splitlines() if l.strip() and holding in l]
    except (OSError, ValueError):  # not written yet, or half a line
        return []


def held(path):
    """What each drawn frame that changed it held."""
    out = []
    for e in lines(path):
        if e.get("k") == "keys":
            found = e.get("found", {})
            out.append("picture" if found.get("fs-picture") else "loading" if found.get("fs-loading") else "none")
    return out


def was_due(frames, trace):
    """Whether the loading state shown was due: the window waited its whole time, and the app was told
    its size within it, or the window's thread, which tells it, was as late for the release."""
    at = {}
    for line in trace:
        at.setdefault(line["what"], line)
    if frames[:1] != ["loading"] or not {"first-commit", "size-told", "release"} <= set(at):
        return False
    told, release = at["size-told"], at["release"]
    return release["ms"] - at["first-commit"]["ms"] >= WAIT_MS and (told["hold"] == "loading" or told["ms"] - release["ms"] >= LATE_MS)


def near(a, b):
    return bool(a) and bool(b) and all(abs(x - y) <= NEAR for x, y in zip(a, b))


def run(work, case, painter, where, env, scale, windows=None, before=()):
    """One start, and another where it cannot be judged (`before`: the times of those). `scale`: the
    display's, or None where it is not judged."""
    name = f"{case}.{where}"
    folder = os.path.join(work, f"{name}.{len(before)}")
    os.mkdir(folder)
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "first-size", "private": True, "kit": KIT_SECTION}, f)
    out, rec = os.path.join(folder, "out.jsonl"), os.path.join(folder, "frames.jsonl")
    a = App(bundle=BUNDLE, size=None, painter=painter, cwd=folder,
            env={"FIRST_SIZE_OUT": out, "FIRST_SIZE_DOCUMENT": DOCUMENTS[case], "FIRST_SIZE_KNOWN_MS": KNOWN_MS.get(case, "0"), "FIRST_SIZE_KEPT": KEPT.get(case, ""), "KIT_SCROLL_RECORD": rec,
                 "KIT_SCROLL_RECORD_KEYS": "fs-loading,fs-picture", "KIT_NEW_INSTANCE": "test", "KIT_TRACE_LAUNCH": "1",
                 **({"WAYLAND_DEBUG": "client"} if windows else {}), **env})
    try:
        end = time.time() + 40
        while "picture" not in held(rec) and a.p.poll() is None and time.time() < end:
            time.sleep(0.02)
        a.wait_sockets()
        a.inspect.idle(5)
        frames, said = held(rec), lines(out)
        node = find(a.tree(), "fs-box")
        box = node["bounds"][2:] if node else None
        told = [l["size"] for l in said if l["what"] == "render" and l["size"]]
        pictures = [l for l in said if l["what"] == "picture"]
        trace = [l for l in lines(a.err_path, '"trace-launch"') if l["what"] in ("first-commit", "size-told", "release", "first-frame")]
        if was_due(frames, trace):
            late = {l["what"]: l["ms"] for l in reversed(trace)}
            late["from its first render to its picture"] = pictures[0]["at"] - said[0]["at"]
            before = [*before, late]
            if len(before) < STARTS:
                a.stop()
                return run(work, case, painter, where, env, scale, windows, before)
            not_judged(f"first-size.first.{name}", f"in {STARTS} starts the machine was too busy for the time the window waits", {"ms": before})
        else:
            judged.append(name)
            check(f"first-size.first.{name}", frames[:1] == ["picture"], {"frames": frames, "app": said, "trace": trace, **({"not judged before": before} if before else {})})
        check(f"first-size.told.{name}", bool(told) and all(near(t, box) for t in told), {"told": told, "box": box})
        made = [[l["size"], l["scale"]] for l in pictures]
        if scale is None:
            print(f"MEASURE first-size.made.{name}: pictures (size, scale) {made}", flush=True)
        else:
            check(f"first-size.made.{name}", len(made) == 1 and near(made[0][0], box) and made[0][1] == scale, {"pictures": made, "box": box, "scale": scale})
        if windows:
            sizes = [sorted(set(w), key=w.index) for w in windows(a.err_path)]
            check(f"first-size.window.{name}", len(sizes) == 1 and len(sizes[0]) == 1, {"frames": sizes})
    except Exception as e:
        check(f"first-size.{name}", False, {"error": repr(e)[:800], "status": a.p.poll(), "log": open(a.err_path, errors="replace").read()[-1200:]})
    finally:
        a.stop()


def on_ours(work):
    from content_size import Session, windows
    from compositor import COMPOSITOR

    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("first-size.ours", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED first-size.ours: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)", flush=True)
        return
    for scale in (1.5, 2):
        session = Session(work, scale)
        try:
            if not session.started():
                check(f"first-size.ours.{scale}x", False, open(session.log_path, errors="replace").read()[-1500:])
                continue
            for case in DOCUMENTS:
                for painter in ("cpu", "shipped"):
                    run(work, case, painter, f"ours.{painter}.{scale}x", session.env, scale, windows)
        finally:
            session.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("first-size.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    with tempfile.TemporaryDirectory(prefix="kit-first-size-", dir="/tmp") as work:
        if sys.platform == "darwin":
            for case in DOCUMENTS:
                run(work, case, "shipped", "mac", {}, None)
        else:
            for case in ("fill", "document"):
                run(work, case, "cpu", "sway", {}, None)
            on_ours(work)
    if not judged:
        check("first-size.judged", False, "no window's first frame could be judged: a busy machine is not late every time")
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
