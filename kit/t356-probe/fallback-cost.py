"""T356 probe, never merged: what loading a fallback font before drawing costs.

Each start is a fresh canvas on apps/canvas (its T356 entries), so no fallback is cached in the
process. Two kinds of start:
  - switches: from "T356 Latin" to "T356 Hebrew" (a: the first fallback of the process), then to
    "T356 Arabic" (b: a later one, for another script);
  - scroll: "T356 list" shown on its Latin rows, then a touchpad fling that brings its Arabic rows
    (from row 60) into view (c).
For each, the frames drawn are recorded (the inspect interface's `lists`): a frame's time is its
update (input, view, layout, paint) plus its encoding. Reported per switch: the first frame's time
and the longest frame's; for the fling, the longest frame and the longest gap between frames.

Configurations: the option off or on (KIT_T356_BEFORE_DRAWING), unloaded or held to two cores with
a busy loop on each, cold (the Hebrew and Arabic font files evicted from the page cache before the
start, posix_fadvise DONTNEED) or warm. Run inside a session:
  python3 t356-probe/fallback-cost.py N"""
import glob, json, os, statistics, subprocess, sys, time

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from kitapp import RUN, pointer  # noqa: E402
import first_frame  # noqa: E402

N = int(sys.argv[1]) if len(sys.argv) > 1 else 30
SHOWN = False
FONTS = sorted(set(f for pat in ("*Hebrew*", "*Arabic*", "*Naskh*") for f in glob.glob(f"/usr/share/fonts/**/{pat}", recursive=True)))


def evict():
    for f in FONTS:
        try:
            fd = os.open(f, os.O_RDONLY)
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
            os.close(fd)
        except OSError:
            pass


def read_ms():
    t = time.perf_counter()
    for f in FONTS:
        with open(f, "rb") as h:
            while h.read(1 << 20):
                pass
    return round((time.perf_counter() - t) * 1000, 1)


def frame_ms(f):
    return round((f.get("update") or 0) + (f.get("encode") or 0), 2)


def entry_ids(c):
    return {e["title"]: e["id"] for e in c.entries()}


def switch(c, eid):
    c.call("lists", record=True)
    c.call("act", id=f"entry:{eid}", action="press")
    c.call("idle", timeout=10)
    time.sleep(0.4)
    c.call("idle", timeout=10)
    rec = c.call("lists", record=False)
    fs = rec.get("frames") or []
    if not fs:
        return None
    return {"max": max(frame_ms(f) for f in fs), "frames": len(fs)}


def start(env_on, pin):
    os.environ.pop("KIT_T356_BEFORE_DRAWING", None)
    if env_on:
        os.environ["KIT_T356_BEFORE_DRAWING"] = "1"
    return first_frame.Canvas(os.path.join(RUN, "t356-cost"), [os.path.join(KIT, "apps", "canvas")])


def pin_tree(c):
    # The node process and the canvas it starts: every thread of every process in its group.
    for pid in subprocess.run(["pgrep", "-g", str(c.p.pid)], capture_output=True, text=True).stdout.split():
        subprocess.run(["taskset", "-a", "-p", "-c", "0-1", pid], capture_output=True)


def run_switches(on, pin, cold):
    if cold:
        evict()
    c = start(on, pin)
    try:
        ids = entry_ids(c)
        if pin:
            pin_tree(c)
        pointer("move", 0, 0)
        c.call("act", id=f"entry:{ids['T356 Latin']}", action="press")
        c.call("idle", timeout=10)
        time.sleep(0.5)
        return {"a": switch(c, ids["T356 Hebrew"]), "b": switch(c, ids["T356 Arabic"])}
    finally:
        c.stop()


def run_scroll(on, pin, cold):
    if cold:
        evict()
    c = start(on, pin)
    try:
        ids = entry_ids(c)
        if pin:
            pin_tree(c)
        c.call("act", id=f"entry:{ids['T356 list']}", action="press")
        c.call("idle", timeout=10)
        time.sleep(0.6)
        w = first_frame.window()
        found = [n for n in first_frame.walk(c.call("tree")) if "t356-list" in str(n.get("id") or "")]
        if not found:
            raise RuntimeError("no node t356-list in the tree")
        b = found[0]["bounds"]
        global SHOWN
        if not SHOWN:
            SHOWN = True
            print(f"  the list: {found[0].get('id')} bounds {b}, window {w}", flush=True)
        pointer("move", int(w["x"] + b[0] + b[2] / 2), int(w["y"] + b[1] + b[3] / 2))
        time.sleep(0.2)
        c.call("lists", record=True)
        pointer("swipe", 40, 6, 8)
        time.sleep(2.5)
        c.call("idle", timeout=10)
        rec = c.call("lists", record=False)
        fs = rec.get("frames") or []
        last = max((x.get("last") or 0 for f in fs for x in f.get("lists") or [] if x.get("id") == "t356-list"), default=0)
        ats = [f["at"] for f in fs]
        gap = max((b - a for a, b in zip(ats, ats[1:])), default=None)
        return {"max": max((frame_ms(f) for f in fs), default=None), "gap": gap and round(gap, 1), "frames": len(fs), "last_row": last}
    finally:
        c.stop()


def summary(xs):
    xs = [x for x in xs if x is not None]
    if not xs:
        return "none"
    return f"median {statistics.median(xs):.1f} worst {max(xs):.1f} (n {len(xs)})"


def main():
    print("fonts evicted for cold starts:", len(FONTS), [os.path.basename(f) for f in FONTS], flush=True)
    evict()
    cold_read = read_ms()
    warm_read = read_ms()
    print(f"reading them: {cold_read} ms after eviction, {warm_read} ms warm", flush=True)
    busy = []
    results = {}
    for pin in (False, True):
        if pin:
            busy = [subprocess.Popen(["taskset", "-c", str(core), "sh", "-c", "while :; do :; done"]) for core in (0, 1)]
        try:
            for cold in (True, False):
                for on in (False, True):
                    key = f"{'on ' if on else 'off'} {'2 busy cores' if pin else 'unloaded    '} {'cold' if cold else 'warm'}"
                    sw, sc = [], []
                    for i in range(N):
                        try:
                            sw.append(run_switches(on, pin, cold))
                        except Exception as x:  # noqa: BLE001
                            print(f"  {key} switches {i}: {x}", flush=True)
                        try:
                            sc.append(run_scroll(on, pin, cold))
                        except Exception as x:  # noqa: BLE001
                            print(f"  {key} scroll {i}: {x}", flush=True)
                    results[key] = {"switches": sw, "scroll": sc}
                    a = [s["a"] for s in sw if s and s["a"]]
                    b = [s["b"] for s in sw if s and s["b"]]
                    print(f"RESULT {key}", flush=True)
                    print(f"  a longest frame {summary([x['max'] for x in a])}; frames {summary([x['frames'] for x in a])}", flush=True)
                    print(f"  b longest frame {summary([x['max'] for x in b])}; frames {summary([x['frames'] for x in b])}", flush=True)
                    print(f"  c longest frame {summary([x['max'] for x in sc])}; longest gap {summary([x['gap'] for x in sc])}; last row reached {summary([x['last_row'] for x in sc])}", flush=True)
        finally:
            for p in busy:
                p.kill()
    print("JSON", json.dumps(results), flush=True)


if __name__ == "__main__":
    main()
