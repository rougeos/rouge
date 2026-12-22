#!/usr/bin/env python3
"""One click, one consistent next frame (T396), in a real window: test/app/oneRender.tsx, two
controllers reading the same ordered list of items and a third their count, over live queries.

Every frame the window draws records the rows of both lists and the count, each named by its
text (the backend's frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`).
So the first frame drawn after a click is read as drawn, not polled for. The checks:

- `live-query.one-frame`: a click that inserts two items in one transaction is drawn whole in one
  frame: every frame recorded across it shows either the state before the click or the state
  with both items in both lists and the count up by two, never a mix, and the first frame that
  differs from before is the whole new state, drawn at full opacity.
- `live-query.one-render`: after that click each reader renders once, with both items; the commit
  published once, and the two identical lists ran one query between them, at mount and for the
  commit (`LiveDb.stats`: 4 query runs in all, 2 of them at mount).
- `live-query.rollback`: a transaction that inserts two items and fails draws nothing new,
  renders no reader and publishes nothing.
- `live-query.unrelated`: a write to a table no reader names draws nothing new, renders no reader
  and runs no query.

    python3 one_render.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402

ROW = re.compile(r"^lr-(first|second)-(\d+)$")
failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def record(a, act, settle=0.6):
    """The frames drawn while `act` runs and the window settles: a list of {id: node}."""
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    # One more frame, drawn even with nothing changed: the last frame is the settled one.
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [f["nodes"] for f in run.get("drawn") or []]


def state(frame):
    """What a frame shows: each list's names in order, and the count."""
    rows = {"first": [], "second": []}
    for k, v in frame.items():
        m = ROW.match(k)
        if m:
            rows[m.group(1)].append((int(m.group(2)), v.get("label")))
    count = frame.get("lr-count", {}).get("label")
    return (tuple(n for _, n in sorted(rows["first"])), tuple(n for _, n in sorted(rows["second"])), count)


def faded(frame):
    return [k for k, v in frame.items() if v.get("opacity", 1) < 0.99 or v.get("exiting")]


class Log:
    """The app's stderr from where the last `take` stopped: its render and stats lines."""

    def __init__(self, a):
        self.path = a.err_path
        self.at = 0

    def take(self):
        with open(self.path, errors="replace") as f:
            f.seek(self.at)
            text = f.read()
            self.at = f.tell()
        renders = re.findall(r"^lr-render (.*)$", text, re.M)
        stats = [json.loads(s) for s in re.findall(r"^lr-stats (\{.*\})$", text, re.M)]
        return renders, stats[-1] if stats else None


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "oneRender.mjs"), size="720x480",
            env={"KIT_WATCH_DRAWN": "lr-first-*,lr-second-*,lr-count"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        log = Log(a)
        mounted, _ = log.take()
        before = state(record(a, lambda: None, 0.1)[-1])

        frames = record(a, lambda: a.action("lr-add", "press"))
        after = ((*before[0], "item 1", "item 2"), (*before[1], "item 1", "item 2"), str(int(before[2] or 0) + 2))
        states = [state(f) for f in frames]
        changed = [i for i, s in enumerate(states) if s != before]
        first = changed[0] if changed else None
        check("live-query.one-frame",
              first is not None and all(s in (before, after) for s in states) and states[first] == after
              and not faded(frames[first]),
              {"before": before, "after": after, "frames": [list(s) for s in states][:12],
               "faded in the first new frame": faded(frames[first]) if first is not None else None})
        print(f"MEASURE live-query.one-frame: {len(frames)} frames recorded, the first new one is frame {first}", flush=True)

        renders, stats = log.take()
        check("live-query.one-render",
              sorted(renders) == ["count 2", "first item 1,item 2", "second item 1,item 2"]
              and stats is not None and stats["publishes"] == 1 and stats["queryRuns"] == 4,
              {"renders at mount": mounted, "renders after the click": renders, "stats": stats})

        frames = record(a, lambda: a.action("lr-rollback", "press"))
        renders, rolled = log.take()
        check("live-query.rollback",
              all(state(f) == after for f in frames) and not renders
              and rolled is not None and rolled["publishes"] == stats["publishes"] and rolled["queryRuns"] == stats["queryRuns"],
              {"frames": [list(state(f)) for f in frames][:12], "renders": renders, "stats": rolled})

        frames = record(a, lambda: a.action("lr-other", "press"))
        renders, other = log.take()
        check("live-query.unrelated",
              all(state(f) == after for f in frames) and not renders
              and other is not None and other["publishes"] == stats["publishes"] + 1 and other["queryRuns"] == stats["queryRuns"],
              {"frames": [list(state(f)) for f in frames][:12], "renders": renders, "stats": other})
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
