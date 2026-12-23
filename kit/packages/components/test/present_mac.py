#!/usr/bin/env python3
"""One more frame on request, every time, on macOS (T843; docs/backend.md, `present`).

The inspect request `present` draws a frame even with nothing changed and answers once it is on
screen; pictures are taken after it. On the workflow's macOS runner it once got no frame in 10 s.
The fixture (app/firstContent.tsx) stands still once its rows have come, and is asked again and
again, `TIMES` times in each of these ways:

- `at-once`: with nothing between two requests;
- `at-rest`: after the window has been idle `REST_S`, so that whatever a drawn frame leaves
  running (a display's ticks, a timer) has ended;
- `after-change`: after the window's appearance was switched, so that there is something to draw;
- `after-idle`: after the `idle` request, as a check's own steps go.

Each way is a check, `os.mac.present.<painter>.<way>`: every request was answered, so a frame was
drawn for each. A request that was not says in its error what the window's frames came to since.
"discarded" and "sent" are answers too: the workflow's runner gives no frame a time on screen. The
painters: `shipped`, what the renderer chooses, and `cpu`, its software painter forced.

- `os.mac.present.<painter>.still`: before the first request, the window, with nothing to draw,
  draws nothing for `STILL_S`. A request to be told of a frame that is never answered (the app's own
  `first-frame` is one) keeps it drawing.
- `os.mac.present.cpu.confirmed`: the software painter's window gave its answers itself; none was
  given for it at the limit (crates/backend-rune/src/present.rs, `UNCONFIRMED`). For `shipped` this
  is only reported: it is the machine's display that confirms.

macOS only, with a display. No input is posted.

    KIT_ADDON=… python3 packages/components/test/present_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import collections, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, report  # noqa: E402
from kitapp import App, InspectError, find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "firstContent.mjs")
TIMES = 12
# Longer than a drawn frame keeps the display's ticks running, and than any timer of a still window.
REST_S = 0.7
STILL_S = 3
# More than the time a frame may go unconfirmed before it is answered as sent (3 s), and time to
# draw it. A request with no answer by then had no frame, or a very late one.
WAIT_S = 10
UNCONFIRMED = "kit: the display system did not confirm"
# After this many without an answer in a row, the rest of a way would only repeat it.
GIVE_UP = 3


def nothing(a, i):
    pass


def rest(a, i):
    time.sleep(REST_S)


def change(a, i):
    a.inspect.call("appearance", dark=i % 2 == 0)


def idle(a, i):
    a.inspect.idle(5)


WAYS = {"at-once": nothing, "at-rest": rest, "after-change": change, "after-idle": idle}


def ask(a, before):
    """The answers, the errors and the times of up to `TIMES` requests, `before` each. What comes
    before may fail too: a window that never stops drawing is never idle."""
    said, errors, took, missed = collections.Counter(), [], [], 0
    for i in range(TIMES):
        try:
            before(a, i)
            t = time.time()
            r = a.inspect.present(timeout=WAIT_S)
            said["discarded" if r.get("discarded") else r.get("shown")] += 1
            took.append((time.time() - t) * 1000)
            missed = 0
        except InspectError as e:
            errors.append(f"{i}: {e}")
            missed += 1
            if missed == GIVE_UP:
                break
    return {"answers": dict(said), "unanswered": errors,
            "ms": [round(min(took), 1), round(max(took), 1)] if took else None}


def judge(painter):
    a = App(bundle=BUNDLE, size="400x300", painter=painter)
    try:
        a.wait_sockets()
        # The window's content, by the tree: the app's own `first-frame` line comes by the same
        # way as the answers judged here.
        end = time.time() + 20
        while time.time() < end and not (a.tree() and find(a.tree(), "fc-content")):
            if a.p.poll() is not None:
                break
            time.sleep(0.05)
        if a.p.poll() is not None or not find(a.tree(), "fc-content"):
            not_judged(f"os.mac.present.{painter}", "the app never showed its rows", {"log": open(a.err_path, errors="replace").read()[-1500:]})
            return False
        # What the first content set off has ended by then.
        time.sleep(1)
        at = a.inspect.frames()
        time.sleep(STILL_S)
        drawn = a.inspect.frames() - at
        check(f"os.mac.present.{painter}.still", drawn == 0, {"frames": drawn, "seconds": STILL_S})
        for way, before in WAYS.items():
            seen = ask(a, before)
            check(f"os.mac.present.{painter}.{way}", sum(seen["answers"].values()) == TIMES, seen)
        late = [line.strip() for line in open(a.err_path, errors="replace") if line.startswith(UNCONFIRMED)]
        if painter == "cpu":
            check("os.mac.present.cpu.confirmed", not late, {"log": late})
        else:
            report(f"os.mac.present.{painter}.confirmed", {"log": late})
    finally:
        a.stop()
        said = [line.strip()[:300] for line in open(a.err_path, errors="replace") if line.startswith("rune:") or '"first-frame"' in line]
        report(f"os.mac.present.{painter}.log", said)
    return True


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.present: SKIPPED, macOS only", flush=True)
        return 0
    judged = [judge(p) for p in ("shipped", "cpu")]
    if failures:
        return 1
    return 0 if all(judged) else 2


if __name__ == "__main__":
    sys.exit(main())
