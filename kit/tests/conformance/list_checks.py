"""The conformance groups of lists and the app's thread (run.py): lists, busy, no-async-load, one-pass, list-place."""
import os, subprocess, sys, time

from kitapp import App, CLI, NODE, ROOT, RUN, find, centre, pointer, threads  # noqa: E402
from verdicts import check


def t_lists():
    """Lists (D70, docs/lists.md): no presented frame shows an empty row slot, under wheel steps,
    touchpad flings and jumps far down the list, for the React list (rows from JavaScript, waited
    for) and the template list (rows built by the core). Frame times during the same scrolls are
    recorded alongside, so a slowdown that waiting causes is seen and tracked."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bench"))
    import lists  # noqa: E402

    class Args:
        size = "800x600"
        mode = "sync"
        painter = "cpu"
        single = False
    for tab in ("big", "template"):
        Args.tab = tab
        worst = {"blank_frames": 0, "frames": 0, "scripts": {}}
        for script in ("wheel", "fling-5000", "jump"):
            r = lists.run_one(Args, script)
            worst["blank_frames"] += r["blank_frames"]
            worst["frames"] += r["frames"]
            worst["scripts"][script] = {k: r[k] for k in ("frames", "blank_frames", "most_empty_rows", "frame_ms", "over_budget", "waits", "load")}
        check(f"lists.{tab}.no-empty-rows", worst["frames"] > 20 and worst["blank_frames"] == 0, worst)
        times = {s: v["frame_ms"] for s, v in worst["scripts"].items()}
        check(f"lists.{tab}.frame-times", all(times.values()), {s: (t, worst["scripts"][s]["over_budget"]) for s, t in times.items()})


def t_busy():
    """The busy state (docs/threads.md): a handler that blocks for 3 s (tests/bench/threads).
    The app's not answering is noticed within the limit, through an inspect request answered off
    the interface thread, and ends when the handler returns, with its new state shown. With the
    app on the interface thread (KIT_THREAD=interface), no frame is drawn while it is stuck: the
    window keeps its last frame and shows nothing the app has not produced. With the app in a
    worker (the default), a jump in the React list during the handler waits for rows past the
    limit, and the window is then drawn busy (dimmed, a loader, no input) until the app answers.
    Then the watchdog's parking (busy_while_parked) and an idle app's wake-ups (idle_wakeups)."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "threads.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx",
                    "--out", bundle, "--css", "tests/bench/threads/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    model = os.environ.get("KIT_THREAD") or "worker"
    a = App(bundle=bundle, size="900x700", n=6)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        ins = a.inspect
        limit = ins.call("busy")["limit_ms"]
        before = find(a.tree(), "count").get("label")
        ins.call("lists", record=True)
        x, y = centre(a, "slow-3000")
        pointer("move", int(x), int(y))
        t0 = time.time() * 1000
        pointer("click")
        if model == "worker":
            time.sleep(0.2)
            ins.call("scroll", id="rlist", y=150000)  # rows the app cannot give for 3 s
        noticed, shown, t = None, False, time.time()
        while time.time() - t < 8:
            b = ins.call("busy")
            if b["busy"] and noticed is None:
                noticed = round(time.time() * 1000 - t0)
            shown |= bool(b["shown"])
            if noticed is not None and not b["busy"]:
                break
            time.sleep(0.05)
        ins.idle(5)
        rec = ins.call("lists", record=False)
        b = ins.call("busy")
        after = find(a.tree(), "count").get("label")
        stall = b["stalls"][-1] if b["stalls"] else None
        during = [round(f["at"] - t0) for f in rec["frames"] if t0 + 150 < f["at"] < t0 + 2850]
        seen = {"model": model, "limit_ms": limit, "noticed_after_ms": noticed, "stall": stall, "count": [before, after], "frames_while_stuck": during[:20]}
        check("busy.noticed", noticed is not None and noticed <= limit + 600 + (200 if model == "worker" else 0), seen)
        check("busy.answered", stall is not None and stall["ms"] >= 1800 and not b["busy"] and after != before, seen)
        if model == "worker":
            check("busy.drawn-busy", shown and not b["shown"], seen)
        else:
            check("busy.no-frame-while-stuck", not during, seen)
    finally:
        a.stop()
    busy_while_parked(bundle)
    idle_wakeups()


def busy_while_parked(bundle):
    """The watchdog parks while there is nothing to watch (T416, crates/backend-rune/src/busy.rs):
    a stall that begins while it is parked is noticed within the same bound as above, for each
    model that wakes it: a script on the interface thread (`js_enter`) and events a worker has
    not answered (`sent`). Nothing else reports this stall (no list waits for rows), so a missed
    wake fails here. A 300 ms limit and the 500 ms handler keep it short."""
    for model in ("interface", "worker"):
        a = App(bundle=bundle, size="900x700", n=7, env={"KIT_THREAD": model, "KIT_BUSY_MS": "300"})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            ins = a.inspect
            x, y = centre(a, "slow-500")
            pointer("move", int(x), int(y))
            t = time.time()
            while time.time() - t < 3 and not ins.call("busy")["watcher"]["parked"]:
                time.sleep(0.02)
            before = ins.call("busy")
            t0 = time.time() * 1000
            pointer("click")
            noticed = None
            while time.time() * 1000 - t0 < 3000:
                b = ins.call("busy")
                if b["busy"]:
                    noticed = round(time.time() * 1000 - t0)
                    break
                time.sleep(0.02)
            ins.idle(5)
            after = ins.call("busy")
            limit = before["limit_ms"]
            seen = {"model": model, "limit_ms": limit, "parked_before": before["watcher"], "noticed_after_ms": noticed,
                    "watcher_after": after["watcher"], "stalls": after["stalls"][-1:]}
            check(f"busy.noticed-while-parked.{model}", before["watcher"]["parked"] and noticed is not None
                  and noticed <= limit + 600 + (200 if model == "worker" else 0) and not after["busy"], seen)
        finally:
            a.stop()


def idle_wakeups():
    """An app at rest wakes the processor almost never (T416; D119): the demo and a piece of the
    shell (the development strip), each counted over all its threads' context switches for 5 s
    after 3 s at rest, as tests/bench/bench.py's idle figure is. 2.6 to 4 a second was the
    reference (specs/02-desktop-environment.md, 10.24); about 0 since the watchdog parks, and 38
    to 40 before. The bound, 8 a second, leaves room for a machine's noise and fails a thread
    that polls at 20 ms or faster."""
    strip = os.path.join(ROOT, "apps", "dev-strip")
    subprocess.run([NODE, CLI, "build", "--entry", "src/main.tsx", "--out", os.path.join(RUN, "dev-strip.mjs"), "--css", "src/app.css"],
                   cwd=strip, check=True, capture_output=True, timeout=120)
    apps = {"demo": App(tab="basics", n=8), "dev-strip": App(bundle=os.path.join(RUN, "dev-strip.mjs"), cwd=strip, n=9)}
    try:
        for a in apps.values():
            a.wait_first_frame()
            a.wait_sockets()
        time.sleep(3)
        t0, c0 = {k: threads(a.p.pid) for k, a in apps.items()}, time.time()
        time.sleep(5)
        t1, dt = {k: threads(a.p.pid) for k, a in apps.items()}, time.time() - c0
        for k, a in apps.items():
            by = {}
            for tid, (name, _, cs) in t1[k].items():
                d = cs - t0[k].get(tid, (name, 0, cs))[2]
                if d:
                    by[name] = round(by.get(name, 0) + d / dt, 1)
            rate = round(sum(by.values()), 1)
            check(f"busy.idle-wakeups.{k}", rate <= 8, {"wakeups_per_s": rate, "by_thread": by, "watcher": a.inspect.call("busy")["watcher"]})
    finally:
        for a in apps.values():
            a.stop()


def t_no_async_load():
    """No asynchronous list loading (D76, docs/lists.md): neither list, the React list or the
    template list, draws a blank row that is filled in later: when it is mounted, when the data
    changes, on a jump far down, and during a fling while the app's JavaScript is busy for 500 ms
    (tests/bench/threads). For the last, the longest time between two frames while the list moves
    is recorded: the React list waits for its rows, so it stalls instead of drawing blanks."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bench"))
    import lists  # noqa: E402
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "threads.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx",
                    "--out", bundle, "--css", "tests/bench/threads/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    a = App(bundle=bundle, size="900x700", n=8)

    def press(name):
        x, y = centre(a, name)
        pointer("move", int(x), int(y))
        pointer("click")

    def recorded(step):
        a.inspect.call("lists", record=True)
        step()
        a.inspect.idle(5)
        return a.inspect.call("lists", record=False)

    def blanks(rec):
        out = {}
        for lid in ("rlist", "tlist"):
            fs = [f for f in rec["frames"] if any(x.get("id") == lid for x in f["lists"])]
            out[lid] = {"frames": len(fs), "blank_frames": sum(1 for f in fs if any(x["empty"] for x in f["lists"] if x.get("id") == lid))}
        return out

    def stall(rec, lid, t0):
        """The longest gap between drawn frames from the fling until the list stops moving."""
        fs = [f for f in rec["frames"] if f["at"] >= t0]
        moving = [i for i in range(1, len(fs)) if [x.get("offset") for x in fs[i]["lists"] if x.get("id") == lid] != [x.get("offset") for x in fs[i - 1]["lists"] if x.get("id") == lid]]
        if not moving:
            return None
        span = fs[: moving[-1] + 1]
        return round(max(b["at"] - p["at"] for p, b in zip(span, span[1:])), 1) if len(span) > 1 else None

    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        seen = {}
        press("lists")  # unmount both lists
        time.sleep(0.6)
        seen["mount"] = blanks(recorded(lambda: (press("lists"), time.sleep(1.0))))
        seen["data"] = blanks(recorded(lambda: (press("data"), time.sleep(1.0))))

        def jump():
            for y in (150000, 3000, 240000):
                a.inspect.call("scroll", id="rlist", y=y)
                a.inspect.call("scroll", id="tlist", y=y)
                time.sleep(0.6)
        seen["jump"] = blanks(recorded(jump))
        for lid in ("rlist", "tlist"):
            box = {}

            def busy_fling():
                press("slow-500")
                time.sleep(0.05)
                x, y = centre(a, lid)
                pointer("move", int(x), int(y))
                box["t0"] = time.time() * 1000
                pointer("swipe", 480, 6, 8)
                time.sleep(2.5)
            rec = recorded(busy_fling)
            r = blanks(rec)[lid]
            r["longest_stall_ms"] = stall(rec, lid, box["t0"])
            r["waits"] = lists.stats_ms([w["ms"] for w in rec["waits"]])
            seen[f"busy-fling-{lid}"] = r
        total = sum(v["blank_frames"] for k, v in seen.items() if k.startswith("busy")) + sum(
            v[l]["blank_frames"] for k, v in seen.items() if not k.startswith("busy") for l in ("rlist", "tlist"))
        counted = sum(v["frames"] for k, v in seen.items() if k.startswith("busy")) + sum(
            v[l]["frames"] for k, v in seen.items() if not k.startswith("busy") for l in ("rlist", "tlist"))
        seen["model"] = os.environ.get("KIT_THREAD") or "worker"
        check("no-async-load.no-blank-row", counted > 50 and total == 0, seen)
        check("no-async-load.mounted-with-rows", seen["mount"]["rlist"]["frames"] > 0 and seen["mount"]["tlist"]["frames"] > 0, seen["mount"])
    finally:
        a.stop()


def t_one_pass():
    """One update in one pass (D76, docs/threads.md): a React update reaches the screen whole.
    The fixture (tests/bench/onepass) steps 300 times; each step changes 500 boxes, replaces half
    of a list and sets a marker from a layout effect (a second commit in the same task), while a
    spinner keeps the renderer drawing at full rate. Every frame drawn meanwhile is recorded with
    the props of some of those elements as the tree held them for that frame (the inspect request
    `lists` with KIT_WATCH_NODES): no frame may show part of a step."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "onepass.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/onepass/main.tsx",
                    "--out", bundle, "--css", "tests/bench/onepass/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    boxes = ["b-0", "b-1", "b-250", "b-499"]
    watch = boxes + ["marker", "ilast", "i-0", "i-74"]
    a = App(bundle=bundle, size="900x700", n=7, env={"KIT_WATCH_NODES": ",".join(watch)})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        ins = a.inspect
        ins.call("lists", record=True)
        x, y = centre(a, "run")
        pointer("move", int(x), int(y))
        pointer("click")
        t = time.time()
        while time.time() - t < 30:
            time.sleep(0.25)
            d = find(a.tree(), "done")
            if d and str(d.get("label", "")).startswith("done") and d.get("label") != "done 0":
                break
        time.sleep(0.3)
        rec = ins.call("lists", record=False)
        num = lambda raw, p: next((int(v[1:]) for v in (raw or {}).values() if isinstance(v, str) and v[:1] == p and v[1:].isdigit()), None)
        frames, partial, steps = 0, [], set()
        for f in rec["frames"]:
            w = f.get("watched") or {}
            if not all(k in w for k in boxes + ["marker", "ilast"]):
                continue
            frames += 1
            ps = [num(w[k], "p") for k in boxes + ["ilast"]]
            m = num(w["marker"], "m")
            s = ps[0]
            steps.add(s)
            odd = s is not None and s % 2 == 1
            whole = len(set(ps)) == 1 and m == s and (("i-74" in w) == odd) and (("i-0" in w) == (not odd))
            if not whole:
                partial.append({"seq": f.get("seq"), "p": ps, "m": m, "i0": "i-0" in w, "i74": "i-74" in w})
        seen = {"frames": frames, "steps_drawn": len(steps), "partial_frames": len(partial), "first_partial": partial[:5],
                "frame_gap_ms": None}
        ats = [f["at"] for f in rec["frames"]]
        if len(ats) > 2:
            gaps = sorted(b - a_ for a_, b in zip(ats, ats[1:]))
            seen["frame_gap_ms"] = {"median": round(gaps[len(gaps) // 2], 1), "max": round(gaps[-1], 1)}
        check("one-pass.exercised", frames >= 100 and len(steps) >= 50, seen)
        check("one-pass.no-partial-frame", frames > 0 and not partial, seen)
    finally:
        a.stop()


PLACE_APP = """import { render, native, TemplateList, type HostNode } from "@rouge-kit/react";
import { useLayoutEffect, useRef, useState } from "react";

const make = (n: number, gen: number) => Array.from({ length: n }, (_, i) => ({ k: `${gen}-${i}`, t: `Row ${i} of set ${gen}` }));
const ROWS = make(1000, 0);

function Lists() {
  return (
    <view className="flex-row gap-2 h-[300px]">
      <TemplateList testID="pl-end" items={ROWS} keyField="k" rowHeight={28} initialScroll="end" className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
      <TemplateList testID="pl-row" items={ROWS} keyField="k" rowHeight={28} initialScroll={{ row: "0-600" }} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function Shown() {
  const [gen, setGen] = useState(1);
  const items = useRef(new Map<number, ReturnType<typeof make>>());
  const rows = items.current.get(gen) ?? items.current.set(gen, make(1000, gen)).get(gen)!;
  const list = useRef<HostNode>(null);
  useLayoutEffect(() => { if (gen > 1 && list.current) native.show(list.current, "start"); }, [gen]);
  return (
    <view className="flex-col gap-2">
      <view testID="pl-next" role="button" aria-label="next" className="h-8 w-24 bg-gray-300" onPress={() => setGen((g) => g + 1)} />
      <view testID="pl-gen" aria-label={`g${gen}`} className="h-1 w-1" />
      <TemplateList testID="pl-show" listRef={list} items={rows} keyField="k" rowHeight={28} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function Follow() {
  const [n, setN] = useState(200);
  const rows = useRef(new Map<number, ReturnType<typeof make>>());
  const items = rows.current.get(n) ?? rows.current.set(n, make(n, 9)).get(n)!;
  return (
    <view className="flex-col gap-2">
      <view testID="pl-add" role="button" aria-label="add" className="h-8 w-24 bg-gray-300" onPress={() => setN((x) => x + 3)} />
      <view testID="pl-fcount" aria-label={`n${n}`} className="h-1 w-1" />
      <TemplateList testID="pl-follow" shouldFollowEnd items={items} keyField="k" rowHeight={28} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function App() {
  const [open, setOpen] = useState(false);
  return (
    <view className="flex-row gap-4 p-4 w-full h-full bg-white">
      <Follow />
      <Shown />
      <view className="flex-col gap-2">
        <view testID="pl-open" role="button" aria-label="open" className="h-8 w-24 bg-gray-300" onPress={() => setOpen(true)} />
        {open ? <Lists /> : null}
      </view>
    </view>
  );
}

render(<App />);
"""


def t_list_place():
    """A list built at a place, and moved with its content, draws no frame elsewhere first (D70).
    `lists.place-first-frame`: two template lists of 1000 rows mount on a press, one with
    `initialScroll="end"`, one at the row keyed 0-600; in the first recorded frame that draws them,
    the first already shows its last row and the second row 600. `lists.show-same-frame`: a list
    scrolled down gets new records and `native.show(list, "start")` from a layout effect; every
    frame drawing the new records (a watched marker) shows the list at its top."""
    import shutil, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="list-place-", dir=os.path.join(kit, "build"))
    open(os.path.join(scratch, "main.tsx"), "w").write(PLACE_APP)
    bundle = os.path.join(RUN, "listplace.mjs")
    try:
        subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", os.path.relpath(os.path.join(scratch, "main.tsx"), kit),
                        "--out", bundle, "--css", "tests/bench/onepass/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    a = App(bundle=bundle, size="1100x500", n=8, env={"KIT_WATCH_NODES": "pl-gen,pl-fcount"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.8)
        ins = a.inspect
        by = lambda f, k: next((l for l in f.get("lists") or [] if l.get("id") == k), None)

        # Built at its place.
        ins.call("lists", record=True)
        x, y = centre(a, "pl-open")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(1.0)
        rec = ins.call("lists", record=False)
        firsts = {}
        for f in rec["frames"]:
            for k in ("pl-end", "pl-row"):
                l = by(f, k)
                if l and k not in firsts:
                    firsts[k] = {"first": l["first"], "last": l["last"], "offset": l["offset"]}
        end, row = firsts.get("pl-end"), firsts.get("pl-row")
        check("lists.place-first-frame",
              bool(end and row) and end["last"] >= 1000 and end["offset"] > 0 and row["first"] <= 600 < row["last"],
              {"first_frame": firsts, "frames": len(rec["frames"])})

        # Moved with its content.
        ins.call("scroll", id="pl-show", y=8000)
        time.sleep(0.6)
        ins.call("lists", record=True)
        x, y = centre(a, "pl-next")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(1.0)
        rec = ins.call("lists", record=False)
        before, after, wrong = 0, 0, []
        for f in rec["frames"]:
            g = ((f.get("watched") or {}).get("pl-gen") or {}).get("label")
            l = by(f, "pl-show")
            if not l or not g:
                continue
            if g == "g1":
                before += 1
            else:
                after += 1
                if l["first"] != 0 or l["offset"] != 0:
                    wrong.append({"gen": g, "first": l["first"], "offset": l["offset"], "seq": f.get("seq")})
        check("lists.show-same-frame", after > 0 and not wrong,
              {"frames_before": before, "frames_after": after, "wrong": wrong[:5]})

        # Following the end: opened at its end; rows added while at the end are drawn in view in
        # their first frame; scrolled up, adding rows leaves the view where it is.
        def add_frames():
            ins.call("lists", record=True)
            x, y = centre(a, "pl-add")
            pointer("move", int(x), int(y))
            pointer("click")
            time.sleep(0.8)
            out = []
            for f in ins.call("lists", record=False)["frames"]:
                lab = ((f.get("watched") or {}).get("pl-fcount") or {}).get("label") or ""
                l = by(f, "pl-follow")
                if l and lab.startswith("n"):
                    out.append((int(lab[1:]), l["last"], l["offset"]))
            return out
        ins.call("lists", record=True)
        time.sleep(0.2)
        opened = by((ins.call("lists", record=False)["frames"] or [{}])[-1], "pl-follow") or by(ins.call("lists"), "pl-follow")
        at_end = add_frames()
        new = [f for f in at_end if f[0] == 203]
        behind = [f for f in new if f[1] < 203]
        ins.call("scroll", id="pl-follow", y=0)
        time.sleep(0.6)
        up = add_frames()
        moved = [f for f in up if f[2] != 0]
        check("lists.follow-end", bool(new) and not behind and bool(up) and not moved,
              {"opened": opened, "frames_with_new_rows": len(new), "behind": behind[:3], "scrolled_up_frames": len(up), "moved": moved[:3]})
    finally:
        a.stop()
