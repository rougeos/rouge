"""A flick on macOS, through the system, glides as far as our physics says (T457).

The window is crates/backend-rune/examples/mac_flick.rs: a list with our scrolling as every app's
window has it on macOS. The gesture is posted through the system's event tap
(mac/post_scroll.swift), as a trackpad sends it: the fingers' phases, then, a few milliseconds
after they lift, the system's momentum (its begin, its continues, its end). We drop that momentum
and glide on our own physics (kit/docs/scrolling.md, "The system's momentum on macOS"), so the
list must move on after the lift by our glide's distance, v0 T / 4 with T = 0.063 v0^(1/3) and
v0 the launch the physics takes from the fingers' movements, not by the system's momentum and not
stop where the fingers left it. v0 is computed here from the events as the window took them, with
their own times (the scroll recorder), because the system merges and re-times posted events: the
same script gave launches of 3,800 to 6,100 pt/s, and the glide matched the formula for each
within 4 pt. It passes within 5% (or 10 pt), with every momentum event dropped.

The flick is judged twice: as the session has it, and with reduced motion asked for through the
hook the renderer reads for the system's Reduce Motion (`scroll.mac-flick.glides-reduced-motion`,
the window's MAC_FLICK_REDUCED_MOTION). Both must glide by the same formula: the glide is the
person's own gesture, not an animation we start (the owner, 2026-12-22; T469). Before the flick a
slow probe stroke must arrive and be drawn. Where the window does not draw
throughout (hidden, frames skipped), another window is over it, the fingers' movement does not
all arrive, or another program moves the pointer or presses a button meanwhile (on a shared
machine, another session's checks post input too), the attempt is unjudged and made again, up to
three times; then UNJUDGED, which is not a pass.

The headless checks (mac_list.py, through examples/scroll_trace.rs) feed the renderer's runtime
directly and drop the momentum themselves, so they never pass through the renderer's macOS host,
which is where the glide was lost after the port to upstream's head (the host chose the system's
momentum over our glide). This check does.

    python3 tests/conformance/mac_flick.py MAC_FLICK_BINARY [GESTURE.json]

Prints PASS, FAIL or UNJUDGED `scroll.mac-flick.glides` and `scroll.mac-flick.glides-reduced-motion`,
with the figures; exit status 1 on a FAIL, 2 on an UNJUDGED and no FAIL (not a pass: the fork's gate then runs it in the macOS test VM). With a
GESTURE.json (post_scroll's format) it prints the list's travel after each lift instead (a replay
of recorded strokes), and judges nothing.
"""
import json
import os
import subprocess
import sys
import tempfile
import threading
import time

K = 0.063
W, MIN_GAP, RESET, MAX = 0.2, 0.002, 0.2, 20000.0  # the default launch (GlideLaunch::Native)
MIN_LAUNCH = 2000.0  # below this the stroke's times did not reach the window (attempt, below)
HERE = os.path.dirname(os.path.abspath(__file__))


def flick():
    """May-begin, began, three movements of 80 points 16 ms apart (one a frame: closer ones are
    merged by the system, which makes the speed it reports uneven), the lift; then the system's
    momentum 5 ms later, decaying, 559 points in all."""
    ev = [{"t": 0.0, "dy": 0, "phase": 128, "momentum": 0}, {"t": 0.010, "dy": 0, "phase": 1, "momentum": 0}]
    ev += [{"t": 0.010 + 0.016 * (i + 1), "dy": -80, "phase": 2, "momentum": 0} for i in range(3)]
    lift = 0.010 + 0.016 * 3 + 0.002
    ev.append({"t": lift, "dy": 0, "phase": 4, "momentum": 0})
    d, t, m = 40.0, lift + 0.005, []
    while d >= 1:
        m.append({"t": round(t, 4), "dy": -round(d), "phase": 0, "momentum": 2})
        d *= 0.93
        t += 0.016
    m[0]["momentum"] = 1
    m.append({"t": round(t, 4), "dy": 0, "phase": 0, "momentum": 3})
    return {"events": ev + m}


def probe():
    """A slow stroke of 40 points that rests 0.3 s before the lift, so that it starts no glide:
    sent first, to know that the system delivers posted events to the window and that it draws
    them, before the flick is judged."""
    ev = [{"t": 0.0, "dy": 0, "phase": 1, "momentum": 0}]
    ev += [{"t": 0.016 * (i + 1), "dy": -8, "phase": 2, "momentum": 0} for i in range(5)]
    ev.append({"t": 0.016 * 5 + 0.3, "dy": 0, "phase": 4, "momentum": 0})
    return {"events": ev}


def launch(moves):
    """Our glide's starting speed for a stroke (docs/scrolling.md, "As a native Mac list"): the
    0.2-weighted average of each movement's speed, its distance over the time since the movement
    before (by the events' own times), movements under 2 ms apart counted with the next, a pause
    over 0.2 s starting over, at most 20,000 pt/s. `moves`: [(t, points)], the began first."""
    v, last, acc = None, moves[0][0], 0.0
    for t, d in moves[1:]:
        acc += abs(d)
        dt = t - last
        if dt < MIN_GAP:
            continue
        speed = acc / dt
        v = speed if v is None or dt > RESET else W * speed + (1 - W) * v
        last, acc = t, 0.0
    return min(v or 0.0, MAX)


def received(record):
    """The last stroke the window took (the scroll recorder's lines, crates/backend-rune/src/
    scroll_record.rs): its movements from its began, by the events' own times, and how many of
    the system's momentum events it took and how many it dropped as such."""
    ev = []
    with open(record) as f:
        for line in f:
            try:
                ev.append(json.loads(line))
            except ValueError:
                pass
    sc = [e for e in ev if "ns_phase" in e]
    began = [e for e in sc if e["ns_phase"] == 1 and not e["ns_momentum"]][-1]
    moves = [(began["hw"], 0.0)] + [(e["hw"], e["dy"]) for e in sc if e["ns_phase"] == 4 and e["hw"] > began["hw"]]
    momentum = [e for e in sc if e["ns_momentum"] and e["hw"] > began["hw"]]
    return moves, len(momentum), sum(1 for e in momentum if e["os_momentum"])


class Window:
    """examples/mac_flick.rs, its lines read as they come, its scroll events recorded."""

    def __init__(self, binary, seconds, record=None, reduced=False):
        env = dict(os.environ)
        if record:
            env["KIT_SCROLL_RECORD"] = record
        if reduced:
            env["MAC_FLICK_REDUCED_MOTION"] = "1"
        self.p = subprocess.Popen([binary, str(seconds)], stdout=subprocess.PIPE, text=True, env=env)
        self.lines = []
        self.pid = json.loads(self.p.stdout.readline())["ready"]
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.p.stdout:
            if line.strip():
                self.lines.append(json.loads(line))

    def frames(self, since=0.0):
        return [l for l in list(self.lines) if "y" in l and l["t"] >= since]

    def y(self):
        f = self.frames()
        return f[-1]["y"] if f else None

    def wait_y(self, want, timeout):
        """Until the list rests at `want` (within a point) or `timeout` seconds pass."""
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            y = self.y()
            if y is not None and abs(y - want) <= 1.0:
                return True
            time.sleep(0.02)
        return False

    def troubles(self, since, until):
        """Why the window may not have drawn between two times: hidden, or frames skipped."""
        out = []
        for l in list(self.lines):
            if since <= l["t"] <= until:
                if l.get("shown") is False:
                    out.append("hidden")
                elif l.get("undrawn"):
                    out.append(l["undrawn"])
        return sorted(set(out))

    def close(self):
        self.p.terminate()
        self.p.wait(10)


def poster():
    tmp = tempfile.mkdtemp(prefix="mac-flick-")
    exe = os.path.join(tmp, "post_scroll")
    subprocess.run(["swiftc", "-O", os.path.join(HERE, "mac", "post_scroll.swift"), "-o", exe], check=True)
    return tmp, exe


def post(exe, tmp, gesture, pid):
    path = os.path.join(tmp, "gesture.json")
    with open(path, "w") as f:
        json.dump(gesture, f)
    span = gesture["events"][-1]["t"] + 10
    r = subprocess.run([exe, path, str(pid)], capture_output=True, text=True, timeout=span)
    if r.returncode != 0:
        raise RuntimeError(f"post_scroll failed ({r.returncode}): {r.stderr.strip()}")
    out = json.loads(r.stdout)
    print(json.dumps({"posted_ms": out["gaps"]}), file=sys.stderr)
    covered = [t for t in out.get("top", []) if int(t.split(" ", 1)[0]) != pid]
    if covered:
        raise Covered(f"another window was over ours where the events went: {covered[0].split(' ', 1)[1]}")
    if out.get("foreign"):
        raise Covered(f"another program used the pointer meanwhile ({', '.join(out['foreign'])})")
    return out


class Covered(Exception):
    pass


def attempt(binary, tmp, exe, reduced=False):
    """One window, a probe, then the flick. Returns ("judged", figures) or ("unjudged", why)."""
    record = os.path.join(tmp, "record.jsonl")
    w = Window(binary, 12.0, record, reduced)
    try:
        time.sleep(0.3)
        start = w.y() or 0.0
        try:
            post(exe, tmp, probe(), w.pid)
        except Covered as e:
            return "unjudged", f"probe: {e}"
        if not w.wait_y(start + 40, 3.0):
            return "unjudged", f"the probe stroke was not delivered or not drawn (the list at {w.y()}, wanted {start + 40})"
        time.sleep(0.3)
        gesture = flick()
        moved = -sum(e["dy"] for e in gesture["events"] if e["momentum"] == 0)
        system = -sum(e["dy"] for e in gesture["events"] if e["momentum"])
        y0 = w.y()
        try:
            posted = post(exe, tmp, gesture, w.pid)
        except Covered as e:
            return "unjudged", f"flick: {e}"
        time.sleep(1.0)  # with post_scroll's 1.5 s watch after the last event, past the glide
        lift = posted["first"] + 0.06
        troubles = w.troubles(posted["first"], lift + 1.5)
        y1 = w.y()
        glide = y1 - y0 - moved
        moves, momentum, dropped = received(record)
        v0 = launch(moves)
        print(json.dumps({"received_moves": moves, "launch": v0}), file=sys.stderr)
        figures = {"glide": round(glide, 1), "want": round(v0 * K * v0 ** (1 / 3) / 4, 1), "v0": round(v0),
                   "fingers": moved, "system_momentum": system, "momentum_events": momentum, "dropped": dropped,
                   "from": y0, "to": y1, "frames_after_lift": len(w.frames(lift)), "posted": posted["posted"]}
        if troubles:
            return "unjudged", f"the window did not draw throughout ({', '.join(troubles)}): {json.dumps(figures)}"
        if max(f["y"] for f in w.frames(posted["first"])) < y0 + moved - 1:
            return "unjudged", f"the fingers' movement was not all delivered: {json.dumps(figures)}"
        if v0 < MIN_LAUNCH:
            # The fingers' 240 pt in 48 ms is a launch of about 5,000 pt/s; a launch far below it
            # means the window took the movements with times that do not hold the stroke's speed
            # (all at once, after a stall), so the physics rightly makes no glide and a pass
            # would prove nothing.
            gaps = [round((b[0] - a[0]) * 1000, 1) for a, b in zip(moves, moves[1:])]
            return "unjudged", (f"the window took the fingers' movements with times that hold no speed "
                                f"(launch {round(v0)} pt/s; ms between them {gaps}): {json.dumps(figures)}")
        return "judged", figures
    finally:
        w.close()
        keep = os.environ.get("MAC_FLICK_KEEP")
        if keep:
            # Each attempt's scroll events as the window took them and its frames, for a run's logs.
            n = len([f for f in os.listdir(keep) if f.startswith("mac-flick-record-")]) + 1
            if os.path.exists(record):
                os.replace(record, os.path.join(keep, f"mac-flick-record-{n}.jsonl"))
            with open(os.path.join(keep, f"mac-flick-window-{n}.jsonl"), "w") as f:
                for l in list(w.lines):
                    f.write(json.dumps(l) + "\n")


def reduce_motion():
    """The session's Reduce Motion (System Settings, Accessibility, Display), as the renderer
    reads it (NSWorkspace's accessibilityDisplayShouldReduceMotion is this setting)."""
    r = subprocess.run(["defaults", "read", "com.apple.universalaccess", "reduceMotion"], capture_output=True, text=True)
    return r.stdout.strip() == "1"


def judge(binary, tmp, exe, name, reduced):
    """Up to three attempts; prints the check's line and returns 0, 1 (FAIL) or 2 (UNJUDGED)."""
    why = []
    for _ in range(3):
        kind, res = attempt(binary, tmp, exe, reduced)
        if kind == "unjudged":
            why.append(res)
            continue
        want = res["want"]
        ok = want > 0 and abs(res["glide"] - want) <= max(0.05 * want, 10) and res["dropped"] == res["momentum_events"] > 0
        res["session_reduce_motion"] = reduce_motion()
        res["reduced_motion_asked"] = reduced
        if why:
            res["unjudged_before"] = why
        print(f"{'PASS' if ok else 'FAIL'} {name}: after the lift the list goes on by our glide, "
              f"v0 T / 4 within 5% for the speed the window measured, and the system's momentum is dropped: {json.dumps(res)}",
              flush=True)
        return 0 if ok else 1
    print(f"UNJUDGED {name}: three attempts, none could be judged: {json.dumps(why)}", flush=True)
    return 2


def main():
    binary = sys.argv[1]
    tmp, exe = poster()
    if len(sys.argv) > 2:
        with open(sys.argv[2]) as f:
            gesture = json.load(f)
        w = Window(binary, gesture["events"][-1]["t"] + 6.0)
        try:
            time.sleep(0.8)
            posted = post(exe, tmp, gesture, w.pid)
            time.sleep(3.0)
            print(json.dumps({"posted": posted, "samples": [[f["t"] - posted["first"], f["y"]] for f in w.frames()],
                              "troubles": w.troubles(posted["first"], posted["last"] + 3)}))
        finally:
            w.close()
        return 0
    codes = [judge(binary, tmp, exe, "scroll.mac-flick.glides", False),
             judge(binary, tmp, exe, "scroll.mac-flick.glides-reduced-motion", True)]
    return 1 if 1 in codes else (2 if 2 in codes else 0)


if __name__ == "__main__":
    sys.exit(main())
