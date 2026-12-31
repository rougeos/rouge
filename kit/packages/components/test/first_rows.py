#!/usr/bin/env python3
"""Which presented frame first showed which rows (KIT_FIRST_ROWS, docs/backend.md; T1441). The app
(app/firstRows.tsx) has its rows right at once, after none, after an earlier listing, or there but drawn
with no opacity. Under our compositor, for each painter, in a cold start and in a window opened again by
an Activate in the process that stayed:

- `first-rows.<open>.<painter>.<how>`: the first frame drawn was confirmed by the display, and its record
  says what the app did: the four ways are told apart.
- `.later`: a presented frame then shows the rows, in their order.
- `.clock`: the times are on the caller's clock: the start or the Activate, then the frame's encoding,
  then its presentation, then now.
- `.clipped` (right at once): rows the list built past the window's edge are not counted as seen.

And `first-rows.off.<painter>`: with the variable the window asks the display about every frame it draws,
without it only about those the framework asks about anyway.

Needs our compositor's binary, as the painter's check (painter.py): UNJUDGED without it, except where the
run must have one. Exit status: the number of failures."""
import json, os, re, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from content_size import Session  # noqa: E402
from kitapp import App  # noqa: E402
from lifetime import activate  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "firstRows.mjs")
ID = "com.rougeos.test.FirstRows"
KIT_SECTION = {"id": ID, "size": [600, 400], "runsWithoutWindow": True}
# The record's bound (first_rows.rs).
FRAMES = 60
# Frames drawn for `off` after the app's own: how many a start takes is the machine's affair, and on a
# slow one they are no more than the framework asks about anyway.
MORE = 6
# A request for a presentation's word, in the client's log of the protocol.
ASKED = re.compile(r"wp_presentation[@#]\d+\.feedback\(")


def lines(path):
    try:
        text = open(path).read()
    except OSError:  # not written yet
        return []
    # The last line may be half written.
    return [json.loads(l) for l in text.split("\n")[:-1]]


def rows_of(frame):
    return [r for l in frame["lists"] for r in l["rows"]]


def seen(frame):
    return [r["key"] for r in rows_of(frame) if r["seen"]]


def what(frame):
    """What a frame's record says the person had in front of them."""
    if not rows_of(frame):
        return "empty"
    names = seen(frame)
    if not names:
        return "hidden"
    for prefix, said in (("new", "right"), ("old", "old")):
        if names == [f"{prefix}-{i:03d}" for i in range(len(names))]:
            return said
    return "mixed"


def judge(name, mode, path, opening, start):
    of_it = lambda: sorted((l for l in lines(path) if l["open"] == opening), key=lambda l: l["frame"])
    shown = lambda: [l for l in of_it() if l["presentedAt"] is not None]
    wait_for(lambda: any(what(f) == "right" for f in shown()), 20, 0.02)
    now = time.time() * 1000
    frames, confirmed = of_it(), shown()
    said = [[f["frame"], f["presentedAt"] and round(f["presentedAt"] - start, 1), what(f), seen(f)[:1]] for f in frames[:6]]
    first = frames[0] if frames else None
    check(name, bool(first) and first["presentedAt"] is not None and what(first) == mode, {"frames": said, "of": len(frames)})
    check(f"{name}.later", any(what(f) == "right" for f in confirmed) and len(frames) <= FRAMES, {"frames": said, "of": len(frames)})
    clock = first and confirmed and [round(t - start, 1) for t in (first["encodedAt"], confirmed[0]["presentedAt"], now)]
    check(f"{name}.clock", bool(clock) and 0 < clock[0] <= clock[1] + 1 and clock[1] < clock[2], {"ms from the start (encoded, presented, now)": clock})
    if mode == "right" and first:
        rows = rows_of(first)
        past = [r["i"] for r in rows if not r["seen"]]
        # 400 points of window hold far fewer than the rows a list builds around them.
        check(f"{name}.clipped", bool(past) and 0 < len(seen(first)) < 20 and min(past) >= len(seen(first)), {"seen": len(seen(first)), "built and past the edge": past[:5]})


def start_app(folder, painter, session, mode, env):
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "first-rows", "private": True, "kit": KIT_SECTION}, f)
    started = time.time() * 1000
    a = App(bundle=BUNDLE, size=None, painter=painter, cwd=folder,
            # The session's KIT_NEW_INSTANCE keeps an app off the bus, and this one is activated there.
            env={"FIRST_ROWS_MODE": mode, "KIT_LAUNCHED_AT": str(started), "KIT_NEW_INSTANCE": None, **session.env, **env})
    return a, started


def run(work, painter, session, mode):
    folder = os.path.join(work, f"{painter}-{mode}")
    os.mkdir(folder)
    record = os.path.join(folder, "rows.jsonl")
    a, started = start_app(folder, painter, session, mode, {"KIT_FIRST_ROWS": record})
    try:
        a.wait_sockets(30)
        judge(f"first-rows.cold.{painter}.{mode}", mode, record, 1, started)
        a.inspect.act("close")
        if not wait_for(lambda: session.window() is None, 10, 0.02):
            raise RuntimeError("the window did not close")
        activated = time.time() * 1000
        status = activate(ID)
        if status:
            raise RuntimeError(f"Activate ended with {status}")
        judge(f"first-rows.warm.{painter}.{mode}", mode, record, 2, activated)
    except Exception as e:
        check(f"first-rows.{painter}.{mode}", False, {"error": repr(e)[:800], "status": a.p.poll(), "log": open(a.err_path, errors="replace").read()[-1200:]})
    finally:
        a.stop()


def off(work, painter, session):
    """The requests for a presentation's word, with the variable and without: without it, only those the
    framework makes for its own ends (the app's first-frame line, the window's shape)."""
    asked, drawn = {}, 0
    for is_on in (True, False):
        folder = os.path.join(work, f"{painter}-off-{is_on}")
        os.mkdir(folder)
        record = os.path.join(folder, "rows.jsonl")
        a, _ = start_app(folder, painter, session, "old", {"KIT_FIRST_ROWS": record if is_on else None, "WAYLAND_DEBUG": "client"})
        try:
            a.wait_sockets(30)
            # Past the app's one change.
            wait_for(lambda: '"rows-new-000"' in json.dumps(a.tree()), 20, 0.02)
            a.inspect.idle(5)
            for i in range(MORE):
                a.inspect.act("again")
                wait_for(lambda: f"Again {i + 1}" in json.dumps(a.tree()), 5, 0.02)
                a.inspect.idle(5)
            asked["with" if is_on else "without"] = len(ASKED.findall(open(a.err_path, errors="replace").read()))
            drawn = len(lines(record)) if is_on else drawn
        finally:
            a.stop()
    check(f"first-rows.off.{painter}", MORE < drawn <= asked["with"] and asked["without"] < drawn, {**asked, "frames recorded": drawn})


def main():
    if not os.path.exists(BUNDLE):
        check("first-rows.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("first-rows.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED first-rows: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    with tempfile.TemporaryDirectory(prefix="kit-first-rows-", dir="/tmp") as work:
        session = Session(work, 1)
        try:
            if not session.started():
                check("first-rows.compositor", False, open(session.log_path, errors="replace").read()[-1500:])
                return len(failures)
            # The processor's painter, and the graphics card's over whatever driver there is.
            for painter in ("cpu", "gpu"):
                for mode in ("right", "empty", "old", "hidden"):
                    run(work, painter, session, mode)
                off(work, painter, session)
        finally:
            session.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
