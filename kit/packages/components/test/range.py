#!/usr/bin/env python3
"""What a virtual list tells its app about the rows it shows (T471; protocol.md, `range`).

The app (test/app/range.tsx, built by its part) has one list of 600 rows, a TemplateList whose
rows are taller than its estimate or a VirtualList, and a growing field under it with the focus,
as Messages' thread and field. For each list:

- **end**: the range told when the list reaches its end ends at the row count and its first row
  is not past its last (before, the template list's was [627, 600], as Messages' [601, 600]).
- **at-rest**: while the app commits elsewhere (a counter every 50 ms), the list, at its end and
  in its middle, sends no `range`. Before T471 it sent the same range at every build of its
  element: one a commit, about 18 a second here.
- **typing**: at its end, keys typed in the field (a commit and a run of the view each) send no
  `range`; Return, which adds a row at the end, sends at most two, none past its last row. This
  is the state in which Messages sent `[601, 600]` at each run of its view (T471's log).
- **idle**: after that, nothing committing: no `range`, and next to no CPU over a few seconds.

Range events are read from the lists probe (inspect `lists` with `record`), which notes each one
the backend sends. Linux, in the shard's session:

    python3 packages/components/test/range.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from behaviour import key, typed  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "range.mjs")
COUNT = 600
SECONDS = 3.0
TICK = os.sysconf("SC_CLK_TCK")
# The app's CPU at rest, over SECONDS: measured 0.0 to 0.1% on the remote machine (T471).
IDLE_CPU_PCT = 2.0


def cpu(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) / TICK


def start(kind, tick):
    a = App(bundle=BUNDLE, size="600x500", n=0, painter="cpu", cwd=KIT, env={"RANGE_LIST": kind, "TICK_MS": str(tick)})
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def ranges_over(a, seconds, during=None):
    """The ranges the list sent while recording, and the app's CPU in that time (percent)."""
    a.inspect.call("lists", record=True)
    c, t = cpu(a.p.pid), time.monotonic()
    if during:
        during()
    time.sleep(seconds)
    r = a.inspect.call("lists", record=False)
    pct = 100 * (cpu(a.p.pid) - c) / (time.monotonic() - t)
    return [[x["first"], x["last"]] for x in r.get("ranges", [])], round(pct, 1)


def main():
    if not os.path.exists(BUNDLE):
        check("range.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for kind in ("template", "virtual"):
        a = start(kind, 50)
        try:
            # The middle first: the template list follows its end, so it opens there, and the range
            # it tells on reaching its end is then a change.
            for where, y in (("middle", 6000), ("end", 1e7)):
                got, _ = ranges_over(a, 1.5, lambda: a.inspect.call("scroll", id="range-list", y=y))
                if where == "end":
                    last = got[-1] if got else None
                    check(f"range.{kind}.end", last is not None and last[1] == COUNT and last[0] <= last[1],
                          {"told": got[-3:], "count": COUNT})
                rest, _ = ranges_over(a, SECONDS)
                check(f"range.{kind}.{where}.at-rest", rest == [], {"while-committing-every-ms": 50, "told": len(rest), "first": rest[:3]})
        finally:
            a.stop()
        a = start(kind, 0)
        try:
            a.inspect.call("scroll", id="range-list", y=1e7)
            time.sleep(1.0)
            got, _ = ranges_over(a, 0.5, lambda: typed("one more thing"))
            check(f"range.{kind}.typing", got == [], {"keys": 14, "told": len(got), "first": got[:3]})
            got, _ = ranges_over(a, 1.0, lambda: key("Return"))
            check(f"range.{kind}.typing.sent", len(got) <= 2 and all(f <= l <= COUNT + 1 for f, l in got), {"told": got})
            rest, pct = ranges_over(a, SECONDS)
            check(f"range.{kind}.idle", rest == [] and pct <= IDLE_CPU_PCT, {"told": len(rest), "cpu-pct": pct, "at-most": IDLE_CPU_PCT})
        finally:
            a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
