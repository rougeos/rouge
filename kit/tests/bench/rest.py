#!/usr/bin/env python3
"""What the first change of the screen costs after an app has rested (T1086), and what the rest gives
back. The rest's length is chosen by it (packages/react/src/release.ts; docs/records/app-memory.md).

    python3 tests/bench/rest.py [--rests 15,30,60] [--minutes 35] [--pairs 1] [--timers] [--out FOLDER]
    python3 tests/bench/rest.py --alone tasks,files [--minutes 10] [--arm KEY=VALUE]... [--out FOLDER]

For each length, --pairs times two copies of Tasks: one collects its JavaScript memory once it has
rested that long, one never does (KIT_REST_MS). All are open at once, side by side, and nearly always
at rest: one of them at a time is woken, a little after its rest, by a press that shows another list,
then changes the screen five times more and is left alone again. Each change is timed by the app
itself (KIT_TRACE), from the press's arrival to its frame's confirmation. A wake for which the
collecting copy had not collected is told apart: its rest was held, or its heap had not grown.

Tasks has a clock of its own that moves every 20 s, so it would never rest for 30 or 60 s: its slow
timers are stopped (no-timers.cjs), but with --timers, which shows how an app as it ships rests.

--alone reads what programs hold every second while nobody is there, as they ship, timers and all: V8
collects by itself too, some time after an app has worked, so one reading soon after a rest says little.
One copy for each --arm, a setting (by default: none, and never collected). An app is used first and again
at half time, then the pointer moves over it: six lists in Tasks; in Files, whose home needs a folder named
Documents, that folder opened and left twice. The desktop's program is read one arm at a time, each in a
run of its own. NODE_OPTIONS="--require .../no-timers.cjs" stops an app's clock here too.

A bench, not a check: it fails only when it cannot measure. Linux, in tests/lib/session.sh's session
at one pixel a point (SESS_RES=3000x1500 has room for six windows)."""
import argparse, collections, json, os, re, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "lib")]
import kitapp  # noqa: E402
from kitapp import App, RESULTS, centre, pointer, window_rect  # noqa: E402
from memory import APPS, REPO, smaps, start  # noqa: E402

FOLDER = APPS["tasks"][0]
VIEWS = ["area:kit", "all", "area:os", "reports", "area:apps", "all"]  # pressed in turn; the first is after the rest
SIZE = (980, 720)
# What --alone presses to use an app: twice in a row is a double press.
USES = {
    "tasks": [f"tasks-sidebar-{view}" for view in VIEWS],
    "files": ["files-table-h-name", "files-table-Documents", "files-table-Documents", "files-toolbar-back"] * 2,
}
PAST_S = 2.0  # from the rest's end to the press: the collection has come by then
BETWEEN_S = 0.4


class Copy:
    """One Tasks window: what it is for, and what its log has said since it was last read."""

    def __init__(self, n, rest_s, collects, has_timers):
        self.rest_s, self.collects, self.read = rest_s, collects, 0
        self.wakes = []
        self.said = collections.deque()
        env = {"KIT_TRACE": "1", "KIT_REST_MS": str(rest_s * 1000 if collects else 0),
               "TASKS_DIR": os.path.join(REPO, "tasks"), "TASK_TOOL": os.path.join(REPO, "tools", "task")}
        if not has_timers:
            env["NODE_OPTIONS"] = f"--require {HERE}/no-timers.cjs"
        self.app = App(bundle=f"{FOLDER}/dist/app.mjs", cwd=FOLDER, size=f"{SIZE[0]}x{SIZE[1]}", n=n, painter="shipped", env=env)
        self.app.wait_first_frame(60)
        self.app.wait_sockets(30)
        columns = 3
        at = (n % columns * (SIZE[0] + 10), n // columns * (SIZE[1] + 10))
        subprocess.run(["swaymsg", f"[pid={self.app.p.pid}]", "move", "absolute", "position", str(at[0]), str(at[1])], check=True, capture_output=True, timeout=10)
        time.sleep(2)
        for view in VIEWS:
            self.press(view)
        self.left = time.time()

    def lines(self):
        """The log's whole lines since the last read, those that are JSON."""
        with open(self.app.err_path, errors="replace") as f:
            f.seek(self.read)
            text = f.read()
        whole = text[:text.rfind("\n") + 1]
        self.read += len(whole.encode())
        # Two threads write there, so a line may hold several, one after another.
        at = -1
        while (at := whole.find('{"event":"trace', at + 1)) >= 0:
            try:
                yield json.JSONDecoder().raw_decode(whole, at)[0]
            except ValueError:
                pass

    def press(self, view):
        """One change of the screen: its line, once its frame is confirmed."""
        self.said.extend(self.lines())
        self.app.inspect.act(f"tasks-sidebar-{view}")
        end = time.time() + 10
        while time.time() < end:
            for line in self.lines():
                if line.get("event") == "trace":
                    time.sleep(BETWEEN_S)
                    return line
                self.said.append(line)
            time.sleep(0.002)
        raise SystemExit(f"no frame for {view} (the app's status: {self.app.p.poll()})\n" + open(self.app.err_path, errors="replace").read()[-3000:])

    def due(self):
        return self.left + self.rest_s + PAST_S

    def own_mb(self):
        return sum(m["Private_Dirty"] for m in smaps(self.app.p.pid)) / 1024

    def wake(self):
        self.said.extend(self.lines())
        judged = [x for x in self.said if x.get("event") == "trace-rest"]
        ended = collections.Counter(x["by"] for x in judged if x["why"] == "worked")
        judged = [x for x in judged if x["why"] != "worked"]
        self.said.clear()
        own = self.own_mb()
        rested = time.time() - self.left
        changes = [self.press(v) for v in VIEWS]
        self.left = time.time()
        self.wakes.append({
            "rested_s": round(rested, 1), "own_mb": round(own, 1), "judged": judged, "ended": ended,
            "collected": any(x["why"] == "collected" for x in judged),
            "changes": [{k: round(c[k], 2) for k in ("totalMs", "handlerMs", "renderMs", "commitMs", "encodeMs")} for c in changes],
        })


class Alone:
    """A program as it ships but for one setting, and what it held at each second."""

    def __init__(self, n, name, arm, work):
        self.name, self.arm, self.own, self.uses = name, arm, [], []
        os.makedirs(work)
        self.app = start(name, "shipped", work, None, {"KIT_TRACE": "1", **dict([arm.split("=", 1)] if arm else [])}, [], 0, n)
        if APPS[name][3]:
            subprocess.run(["swaymsg", f"[pid={self.app.p.pid}]", "move", "absolute", "position", str(n % 3 * 1000), str(n // 3 * 710)], check=True, capture_output=True, timeout=10)
        time.sleep(1)

    def use(self):
        # With the pointer: the backend knows a person by the input at a window, which an inspect request is
        # not, and a table's row takes no other press.
        ids = USES.get(self.name, [])
        for id, before in zip(ids, [None, *ids]):
            if id != before:
                time.sleep(BETWEEN_S)
                pointer("move", *map(round, centre(self.app, id)))
            pointer("click")
        time.sleep(BETWEEN_S)
        if at := window_rect(self.app.p.pid):
            for step in (0, 10):
                pointer("move", at["x"] + at["width"] // 2 + step, at["y"] + at["height"] // 2)
        self.uses.append(time.time())

    def read(self):
        self.own.append((time.time(), sum(m["Private_Dirty"] for m in smaps(self.app.p.pid)) / 1024))

    def rests(self):
        lines = re.findall(r'\{"event":"trace-rest"[^{}]*\}', open(self.app.err_path, errors="replace").read())
        return [x for x in map(json.loads, lines) if x["why"] == "collected"]

    def tell(self):
        print(f"  {self.name}, {self.arm or 'as it ships'}")
        for used, until in zip(self.uses, [*self.uses[1:], time.time()]):
            own = [(at - used, mb) for at, mb in self.own if used <= at < until]
            marks = [0, 14, 30, 60, *range(120, int(until - used) + 1, 60)]
            medians = [(a, b, [mb for at, mb in own if a <= at < b]) for a, b in zip(marks, marks[1:])]
            fell = [f"{b[0]:.0f} s: {b[1] - a[1]:.1f}" for a, b in zip(own, own[1:]) if b[1] - a[1] <= -5]
            got = [x for x in self.rests() if used <= x["at"] / 1000 < until]
            late = [mb for at, mb in own if at >= 30]
            print("    own MB at the median: " + ", ".join(f"{a} to {b} s {statistics.median(mbs):.1f}" for a, b, mbs in medians if mbs))
            print(f"    from 30 s on: lowest {min(late):.1f}, highest {max(late):.1f} | fell by 5 MB and more at: {', '.join(fell) or 'never'}")
            print("    collected at rest at: " + (", ".join(f"{x['at'] / 1000 - used:.0f} s ({x['from'] / 1048576:.1f} to {x['left'] / 1048576:.1f} MB of heap)" for x in got) or "never"))


def alone(names, arms, minutes, out):
    for name in names:
        folder, entry, css, _ = APPS[name]
        subprocess.run([kitapp.NODE, kitapp.CLI, "build", "--entry", entry, "--css", css, "--out", "dist/app.mjs"], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    os.sync()
    work = tempfile.mkdtemp(prefix="kit-rest-", dir="/tmp")
    copies = []
    try:
        for n, (name, arm) in enumerate((name, arm) for name in names for arm in arms):
            copies.append(Alone(n, name, arm, os.path.join(work, str(n))))
        for _ in range(2):
            for c in copies:
                c.use()
            end = time.time() + minutes * 30
            while (at := time.time()) < end:
                for c in copies:
                    c.read()
                time.sleep(max(0, at + 1 - time.time()))
        print(f"{os.uname().machine}, {os.cpu_count()} processors; left alone for {minutes / 2:g} minutes, twice")
        for c in copies:
            c.tell()
        with open(os.path.join(out, f"alone-{'-'.join(names)}-{os.getpid()}.json"), "w") as f:
            json.dump([{"app": c.name, "arm": c.arm, "uses": c.uses, "own_mb": c.own, "collected": c.rests()} for c in copies], f)
    finally:
        for c in copies:
            c.app.stop()


def spread(xs):
    xs = sorted(xs)
    return f"{statistics.median(xs):6.1f} ({xs[int(len(xs) * .1)]:.1f} to {xs[int(len(xs) * .9)]:.1f})" if xs else "      -"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rests", default="15,30,60", help="the lengths to try, in seconds")
    ap.add_argument("--minutes", type=float, default=35)
    ap.add_argument("--pairs", type=int, default=1)
    ap.add_argument("--timers", action="store_true", help="leave the app its own slow timers")
    ap.add_argument("--alone", help="the programs to leave alone, by memory.py's names")
    ap.add_argument("--arm", action="append", help="with --alone: a copy with this setting, KEY=VALUE, or none for ''")
    ap.add_argument("--out", default=os.environ.get("KIT_JOB_FILES") or RESULTS)
    args = ap.parse_args()
    if args.alone:
        return alone(args.alone.split(","), args.arm or ["", "KIT_REST_MS=0"], args.minutes, args.out)
    _, entry, css, _ = APPS["tasks"]
    subprocess.run([kitapp.NODE, kitapp.CLI, "build", "--entry", entry, "--css", css, "--out", "dist/app.mjs"], cwd=FOLDER, check=True, stdout=subprocess.DEVNULL, timeout=120)
    os.sync()
    arms = [(float(s), collects) for _ in range(args.pairs) for s in args.rests.split(",") for collects in (True, False)]
    copies = []
    try:
        for n, (rest_s, collects) in enumerate(arms):
            copies.append(Copy(n, rest_s, collects, args.timers))
        end = time.time() + args.minutes * 60
        while (soonest := min(copies, key=Copy.due)).due() < end:
            time.sleep(max(0, soonest.due() - time.time()))
            soonest.wake()
    finally:
        for c in copies:
            c.app.stop()
    with open(os.path.join(args.out, "rest.json"), "w") as f:
        json.dump([{"rest_s": c.rest_s, "collects": c.collects, "wakes": c.wakes} for c in copies], f)

    print(f"{os.uname().machine}, {os.cpu_count()} processors; ms from the press to its frame: median (tenth to ninetieth)")
    for rest_s in sorted({c.rest_s for c in copies}):
        groups = {
            "collected": [w for c in copies if c.rest_s == rest_s and c.collects for w in c.wakes if w["collected"]],
            "not collected, though it would": [w for c in copies if c.rest_s == rest_s and c.collects for w in c.wakes if not w["collected"]],
            "never": [w for c in copies if c.rest_s == rest_s and not c.collects for w in c.wakes],
        }
        print(f"\nafter {rest_s:g} s of rest")
        for name, wakes in groups.items():
            if not wakes:
                continue
            total = lambda i: [w["changes"][i]["totalMs"] for w in wakes]
            js = [sum(w["changes"][0][k] for k in ("handlerMs", "renderMs", "commitMs", "encodeMs")) for w in wakes]
            print(f"  {name:32} {len(wakes):3} wakes | first change {spread(total(0))}, its JavaScript {spread(js)}"
                  f" | second {spread(total(1))} | the four after {spread([x for i in range(2, len(VIEWS)) for x in total(i)])} | own MB {spread([w['own_mb'] for w in wakes])}")
        judged = [j for w in groups["collected"] + groups["not collected, though it would"] for j in w["judged"]]
        ended = sum((w["ended"] for c in copies if c.rest_s == rest_s and c.collects for w in c.wakes), collections.Counter())
        print("  judged:", dict(collections.Counter(j["why"] for j in judged)), "| a rest of a second or more ended by:", dict(ended))
        ran = [1000 * j["ranMs"] / j["ofMs"] for j in judged if j.get("ofMs")]
        if ran:
            print(f"  the app's thread ran, in ms a second of rest: {spread(ran)}, most {max(ran):.2f}")
        took = [j["from"] - j["left"] for j in judged if j["why"] == "collected"]
        if took:
            print(f"  given back at a collection, MB of heap pages: {spread([t / 1048576 for t in took])}")


if __name__ == "__main__":
    main()
