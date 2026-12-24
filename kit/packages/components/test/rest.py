#!/usr/bin/env python3
"""An app at rest gives its empty JavaScript memory back (T1086; docs/app-structure.md, "Its memory
at rest"), in test/app/rest.tsx with the session's own keyboard and pointer. The rest is REST_MS here
(`KIT_REST_MS`), and the app says each time it judges one (`KIT_TRACE`, `trace-rest`).

- **still**: an app nobody touches is collected once, with the keyboard in a field whose caret
  blinks, and not again: not while it stays still, nor after work that leaves almost nothing.
- **typing**, **moving**, **scrolling**, **dragging**: never while the person types, moves the pointer,
  scrolls or holds and drags, one after another in one run; once after it. The pointer over the page
  and the scroll do not reach the app's thread: there the backend's answer holds it.
- **motion**: never while a ring turns that the renderer draws alone; once after it.
- **commits**: never while the app draws a new number several times a second; once after it.
- **computes**: never while a timer computes without drawing; once after it.
- **windows** (test/app/restWindows.tsx): of two windows, the pointer that moves over the second, and keys
  pressed there, hold the rest of both; once after them. **windows.own-closed**: with the first
  closed, the app's own, a ring that turns in the second holds it; once after it.

A collection in the middle of something is a FAIL whenever it comes. Input that this machine sent
with a gap as long as the rest proves nothing: UNJUDGED.

Linux, in the shard's session:

    python3 packages/components/test/rest.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures, not_judged  # noqa: E402
from driving import click, wait_for  # noqa: E402
from kitapp import App, centre, pointer, window_rect  # noqa: E402

BUNDLES = os.path.join(HERE, "app", "dist")
REST_MS = 1000
# How long each thing is done, and how long after it the collection may take to come: a limit for
# giving up, not a measure.
DOING_S = 3 * REST_MS / 1000
GIVE_UP_S = 20
K = 37  # the letter's key


class Rests:
    """The app, and what it said of its rests."""

    def __init__(self, n, does="", bundle="rest"):
        self.app = App(bundle=os.path.join(BUNDLES, f"{bundle}.mjs"), size="640x480", n=n, cwd=KIT, env={"KIT_REST_MS": str(REST_MS), "KIT_TRACE": "1", "REST_DOES": does})
        self.app.wait_first_frame()
        self.app.wait_sockets()

    def said(self, since=0.0, why=None):
        lines = []
        for line in open(self.app.err_path, errors="replace"):
            m = re.search(r'\{"event":"trace-rest"[^{}]*\}', line)
            if m:
                lines.append(json.loads(m.group(0)))
        return [x for x in lines if x["at"] >= since and (x["why"] == why if why else x["why"] != "worked")]

    def collected(self, since=0.0):
        """The collection that comes from `since` on, waited for."""
        end = time.time() + GIVE_UP_S
        while time.time() < end:
            got = self.said(since, "collected")
            if got:
                return got
            time.sleep(0.05)
        return []

    def once(self, name, since):
        """One comes now that nothing goes on, and no second in three rests more."""
        first = self.collected(since)
        time.sleep(3 * REST_MS / 1000)
        got = self.said(since, "collected")
        check(name, len(first) == 1 and len(got) == 1, {"collected": got, "said": self.said(since)[-6:]})


def now():
    return time.time() * 1000


def do(steps):
    """Does `steps` in turn for DOING_S. The longest time from one to the next, in ms."""
    longest, last, end = 0.0, now(), time.time() + DOING_S
    i = 0
    while time.time() < end:
        steps[i % len(steps)]()
        i += 1
        time.sleep(0.05)
        longest, last = max(longest, now() - last), now()
    return longest


def still():
    r = Rests(0)
    try:
        click(r.app, "field")
        r.once("rest.still", now())
        # The button's press changes nothing here but the app's own state.
        since = now()
        r.app.inspect.act("stop")
        time.sleep(3 * REST_MS / 1000)
        said = r.said(since)
        check("rest.still.little-work", bool(said) and all(x["why"] == "small" for x in said), said)
    finally:
        r.app.stop()


def person():
    r = Rests(0)
    try:
        click(r.app, "field")
        x, y = centre(r.app, "scrolled")
        cx, cy = centre(r.app, "card")
        # A place of the page with nothing in it.
        w = window_rect(r.app.p.pid)
        ex, ey = int(w["x"] + w["width"] / 2), int(w["y"] + w["height"] - 20)
        since = now()
        gaps, starts = {}, {}

        def phase(name, steps):
            starts[name] = now()
            gaps[name] = round(do(steps))

        phase("typing", [lambda: pointer("key", K, "down"), lambda: pointer("key", K, "up")])
        pointer("key", K, "up")  # one still held repeats, and is typing
        phase("moving", [lambda: pointer("move", ex, ey), lambda: pointer("move", ex + 10, ey + 4)])
        pointer("move", int(x), int(y))
        phase("scrolling", [lambda: pointer("scroll", 40), lambda: pointer("scroll", -40)])
        pointer("move", int(cx), int(cy))
        pointer("down")
        phase("dragging", [lambda: pointer("move", int(cx) + 30, int(cy)), lambda: pointer("move", int(cx) + 34, int(cy) + 4)])
        pointer("up")
        ended = now()
        during = [c for c in r.said(since, "collected") if c["at"] < ended]
        names = list(starts)
        for i, name in enumerate(names):
            until = starts[names[i + 1]] if i + 1 < len(names) else ended
            got = [c for c in during if starts[name] <= c["at"] < until]
            held = [c for c in r.said(starts[name], "windows") if c["at"] < until]
            seen = {"collected": got, "longest_gap_ms": gaps[name], "held_by_the_windows": len(held)}
            if gaps[name] >= REST_MS:
                not_judged(f"rest.{name}", "the input came too slowly", seen)
                continue
            # The app's thread hears nothing of these two: without the backend's answer it would rest.
            needs_answer = name in ("moving", "scrolling")
            check(f"rest.{name}", not got and (bool(held) or not needs_answer), seen)
        r.once("rest.person.after", ended)
    finally:
        r.app.stop()


def windows():
    r = Rests(0, bundle="restWindows")
    pid = r.app.p.pid
    try:
        for i, title in enumerate(("First", "Second")):
            wait_for(lambda: window_rect(pid, title))
            subprocess.run(["swaymsg", f'[pid={pid} title="^{title}$"]', "move", "absolute", "position", str(20 + 440 * i), "60"], check=True, capture_output=True, timeout=5)
        time.sleep(0.3)
        w = window_rect(pid, "Second")
        x, y = int(w["x"] + w["width"] / 2), int(w["y"] + w["height"] - 40)
        # It has the keyboard, and nothing in it the focus.
        pointer("move", x, y)
        pointer("click")
        for name, steps in (
            ("moving", [lambda: pointer("move", x, y), lambda: pointer("move", x + 10, y + 4)]),
            ("keys", [lambda: pointer("key", K, "down"), lambda: pointer("key", K, "up")]),
        ):
            since = now()
            gap = do(steps)
            until = now()
            pointer("key", K, "up")
            got = [c for c in r.said(since, "collected") if c["at"] < until]
            held = [c for c in r.said(since, "windows") if c["at"] < until]
            seen = {"collected": got, "longest_gap_ms": round(gap), "held_by_the_windows": len(held)}
            if gap >= REST_MS:
                not_judged(f"rest.windows.{name}", "the input came too slowly", seen)
            else:
                # A key is sent to the app whether or not anything there listens, as in typing.
                check(f"rest.windows.{name}", not got and (bool(held) or name == "keys"), seen)
        r.once("rest.windows.after", until)
    finally:
        r.app.stop()

    r = Rests(0, "moves", bundle="restWindows")
    pid = r.app.p.pid
    try:
        wait_for(lambda: window_rect(pid, "First") and window_rect(pid, "Second"))
        r.app.inspect.act("close", surface="first")
        gone = wait_for(lambda: window_rect(pid, "First") is None)
        since = now()
        time.sleep(DOING_S)
        said = r.said(since)
        seen = {x["why"] for x in said}
        check("rest.windows.own-closed", gone and "windows" in seen and seen <= {"windows", "busy"}, {"gone": gone, "said": said})
        since = now()
        r.app.inspect.act("stop", surface="second")
        r.once("rest.windows.own-closed.after", since)
    finally:
        r.app.stop()


def goes_on(does, why):
    """While `does` goes on: judged, held for `why` (nothing to judge while the app draws), never
    collected. Once it stops: one collection. A rest as short as this one may be held first by the
    last of the app's own start (`busy`)."""
    r = Rests(0, does)
    try:
        time.sleep(4 * REST_MS / 1000)
        said = r.said()
        seen = {x["why"] for x in said}
        ok = why in seen and seen <= {why, "busy"} if why else not seen - {"busy"}
        check(f"rest.{does}", ok, said)
        since = now()
        r.app.inspect.act("stop")
        r.once(f"rest.{does}.after", since)
    finally:
        r.app.stop()


def main():
    still()
    person()
    goes_on("moves", "windows")
    goes_on("commits", None)
    goes_on("computes", "busy")
    windows()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
