#!/usr/bin/env python3
"""Switching entries in the canvas: from the press on an entry to the frame that shows it.

Drives a running canvas (`kit-canvas dev`, started with KIT_TRACE=1 and KIT_INSPECT) through
our inspect interface: presses each entry in turn, for a number of rounds (the first round is
each entry's first visit, the later ones repeat visits), and reports per switch:

- the JavaScript stages, from the reconciler's trace (KIT_TRACE): the press handler, React's
  render, the commit (batch encoding and the hand-off to the drawing thread);
- the time from the press reaching JavaScript to the frame that shows the new entry on screen
  (the backend's "presented" notification), in ms and in frames of the display's period;
- with RUNE_FRAME_LOG (a native module built with the `frame-profile` feature), every frame
  drawn in the switch, by stage, wall and CPU time, and each frame over the budget.

    python3 tests/bench/switch.py RUNDIR [--rounds N] [--only SUBSTR] [--hz 60]
    python3 tests/bench/switch.py RUNDIR --check FRAMES      # conformance: exit 1 if a switch is late
        [--budget ENTRY=FRAMES ...]                         # an entry judged against a budget of its own
        [--reference MS]                                    # a slower machine than MS says is allowed for

With `--reference`, the machine's speed is taken before every press, in the time the canvas rests
anyway: our fixed React render (tests/lib/speed.mjs), which none of the code under test changes.
A switch's frames are divided by how many times slower than MS the renders around it ran (never
multiplied: a faster machine is held to the same figures), and the budgets and the median are of
those, so that a slow machine slows both and a slow switch only one (T2600, docs/ci.md).

RUNDIR holds inspect.sock, canvas.log (the canvas's output) and, optionally, frames.jsonl.
The load average is recorded with each switch: a figure above the machine's core count means
wall times include waiting for a core.
"""
import argparse, json, os, socket, statistics, subprocess, sys, time

MONO = getattr(time, "CLOCK_UPTIME_RAW", time.CLOCK_MONOTONIC)


def loadavg():
    try:
        return round(os.getloadavg()[0], 2)
    except OSError:
        return None


class Canvas:
    def __init__(self, run):
        self.sock = os.path.join(run, "inspect.sock")
        self.log = os.path.join(run, "canvas.log")
        self.frames = os.path.join(run, "frames.jsonl")

    def call(self, req, timeout=30):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(timeout)
        s.connect(self.sock)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while b"\n" not in buf:
            c = s.recv(1 << 22)
            if not c:
                break
            buf += c
        s.close()
        r = json.loads(buf.split(b"\n", 1)[0])
        if "error" in r:
            raise RuntimeError(r["error"])
        return r["ok"]

    def entries(self, only):
        def walk(n, out):
            out.append(n)
            for c in n.get("children", []):
                walk(c, out)
            return out
        for _ in range(600):  # the entries load after the first frame (60 s at most)
            ids = [n["id"] for n in walk(self.call({"op": "tree"}), []) if str(n.get("id", "")).startswith("entry:")]
            if ids:
                return [i for i in ids if not only or only in i]
            time.sleep(0.1)
        return []

    def idle(self, s=2.0):
        try:
            self.call({"op": "idle", "timeout": s})
        except Exception:
            pass  # an entry that animates for ever never rests: this wait may run out, and is not counted

    def press(self, id):
        for _ in range(50):
            try:
                return self.call({"op": "act", "id": id, "action": "press"})
            except RuntimeError as e:
                if "stale tree" not in str(e):
                    raise
                time.sleep(0.02)

    def size(self, path):
        return os.path.getsize(path) if os.path.exists(path) else 0

    def traces(self, pos):
        with open(self.log, "rb") as f:
            f.seek(pos)
            data = f.read()
        out = []
        for line in data.decode(errors="replace").splitlines():
            i = line.find('{"event":"trace"')
            if i >= 0:
                try:
                    out.append(json.loads(line[i:]))
                except Exception:
                    pass
        return out

    def frames_from(self, pos):
        out = []
        if not os.path.exists(self.frames):
            return out
        with open(self.frames, "rb") as f:
            f.seek(pos)
            for line in f:
                try:
                    out.append(json.loads(line))
                except Exception:
                    pass
        return out


def ms(ns):
    return (ns or 0) / 1e6


# The renders around a switch whose median is the machine's speed for it: the one before it and
# NEAR at each side.
NEAR = 4


class Gauge:
    def __init__(self):
        here = os.path.dirname(os.path.abspath(__file__))
        self.p = subprocess.Popen([os.environ.get("KIT_NODE", "node"), os.path.join(here, "..", "lib", "speed.mjs"), "--serve"],
                                  cwd=os.path.join(here, "..", ".."), stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        if self.p.stdout.readline().strip() != "ready":
            raise RuntimeError("the speed gauge did not start")

    def sample(self):
        self.p.stdin.write("\n")
        self.p.stdin.flush()
        return json.loads(self.p.stdout.readline())["reactMs"]

    def stop(self):
        self.p.stdin.close()
        self.p.wait(10)


def scale(recs, reference):
    """Gives each switch `slower` (the machine's speed beside it over the reference, at least 1)
    and `scaledFrames`, its frames divided by that."""
    ms = [r.get("gaugeMs") for r in recs]
    for i, r in enumerate(recs):
        near = [m for m in ms[max(0, i - NEAR):i + NEAR + 1] if m]
        r["slower"] = round(max(1.0, statistics.median(near) / reference), 2) if reference and near else 1.0
        if "toPresentedFrames" in r:
            r["scaledFrames"] = round(r["toPresentedFrames"] / r["slower"], 2)


STAGES = ("prebuild", "acquire", "build", "view", "commit", "layout", "text", "paint", "apply", "upload", "encode", "submit", "present", "total")


def switch(c, eid, rnd, period, gauge=None):
    c.idle()
    settled = time.monotonic() + 0.15
    took = gauge.sample() if gauge else None
    time.sleep(max(0.0, settled - time.monotonic()))
    logpos, fpos = c.size(c.log), c.size(c.frames)
    m0 = time.clock_gettime_ns(MONO)
    t0 = time.time() * 1000
    c.press(eid)
    tr = None
    for _ in range(500):
        # This press's trace (one left waiting by an earlier press that changed nothing is older).
        ts = [t for t in c.traces(logpos) if t.get("at", 0) >= t0 - 50]
        if ts:
            tr = ts[-1]
            break
        time.sleep(0.01)
    c.idle()
    time.sleep(0.1)
    rec = {"round": rnd, "entry": eid, "load": loadavg(), "pressedAt": round(t0, 1)}
    if took:
        rec["gaugeMs"] = took
    if tr:
        rec["js"] = {k: round(tr[k], 2) for k in ("handlerMs", "renderMs", "commitMs", "encodeMs", "applyMs", "viewMs", "nativeApplyMs", "built") if k in tr}
        rec["ops"], rec["bytes"] = tr.get("ops"), tr.get("bytes")
        rec["toPresentedMs"] = round(tr["totalMs"], 1)
        rec["toPresentedFrames"] = round(tr["totalMs"] / period, 2)
    frs = c.frames_from(fpos)
    if frs and tr:
        # Frames up to the one presented with the switch, and the motion it started for 0.2 s.
        end = m0 + int(((tr or {}).get("totalMs", 1000) + 300) * 1e6)
        frs = [f for f in frs if f.get("t", 0) <= end] or frs[:1]
        rec["frames"] = len(frs)
        rec["sum"] = {k: round(sum(ms(f.get(k)) for f in frs), 2) for k in STAGES}
        rec["cpu"] = round(sum(ms(f.get("cpu")) for f in frs), 2)
        rec["maxFrameMs"] = round(max(ms(f.get("total")) for f in frs), 2)
        rec["over"] = [{**{k: round(ms(f.get(k)), 2) for k in STAGES + ("cpu",) if f.get(k)},
                        "nodes": f.get("nodes"), "shaped": f.get("shaped"), "why": f.get("why"), "at": round((f["t"] - m0) / 1e6, 1)}
                       for f in frs if ms(f.get("total")) > period]
    return rec


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--rounds", type=int, default=2)
    ap.add_argument("--only")
    ap.add_argument("--hz", type=float, default=60.0)
    ap.add_argument("--check", type=float, help="fail when a switch takes more than this many frames")
    ap.add_argument("--budget", action="append", default=[], metavar="ENTRY=FRAMES",
                    help="with --check: the entry named ENTRY (after the '#' of its id) has this budget instead")
    ap.add_argument("--reference", type=float, help="the gauge's render on the reference machine, in ms")
    a = ap.parse_args()
    period = 1000.0 / a.hz
    c = Canvas(a.run)
    ids = c.entries(a.only)
    # Start on the last entry, so the first press is a real switch (the canvas opens on the first).
    c.press(ids[-1])
    time.sleep(1.0)
    print(json.dumps({"event": "start", "entries": len(ids), "load": loadavg()}), flush=True)
    recs = []
    gauge = Gauge() if a.reference else None
    for rnd in range(a.rounds):
        for eid in ids:
            r = switch(c, eid, rnd, period, gauge)
            recs.append(r)
            print(json.dumps({"event": "switch", **r}), flush=True)
    if gauge:
        gauge.stop()
    scale(recs, a.reference)
    got = [r["toPresentedFrames"] for r in recs if "toPresentedFrames" in r]
    scaled = [r["scaledFrames"] for r in recs if "scaledFrames" in r]
    missing = [r["entry"] for r in recs if "toPresentedFrames" not in r]
    summary = {"event": "summary", "switches": len(recs), "missing": missing,
               "median_frames": statistics.median(got) if got else None, "worst_frames": max(got) if got else None,
               "load": loadavg()}
    if a.reference and scaled:
        summary.update(scaled_median_frames=round(statistics.median(scaled), 3), scaled_worst_frames=max(scaled),
                       slower=[min(r["slower"] for r in recs), max(r["slower"] for r in recs)])
    if a.check is not None:
        own = {k: float(v) for k, v in (b.split("=", 1) for b in a.budget)}
        limit = lambda entry: own.get(entry.rsplit("#", 1)[-1], a.check)
        late = [{"entry": r["entry"], "round": r["round"], "frames": r.get("toPresentedFrames"), "scaled": r.get("scaledFrames"), "slower": r["slower"]}
                for r in recs if r.get("scaledFrames", 1e9) > limit(r["entry"])]
        summary["budget_frames"], summary["late"] = a.check, late
        if own:
            summary["own_budgets"] = [{"entry": r["entry"], "round": r["round"], "frames": r.get("toPresentedFrames"), "scaled": r.get("scaledFrames"), "budget": limit(r["entry"])}
                                      for r in recs if r["entry"].rsplit("#", 1)[-1] in own]
    print(json.dumps(summary), flush=True)
    if a.check is not None and (summary["late"] or missing):
        sys.exit(1)


if __name__ == "__main__":
    main()
