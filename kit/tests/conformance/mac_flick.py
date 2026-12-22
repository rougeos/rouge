"""A flick on macOS, through the system, glides as far as our physics says (T457).

The window is crates/backend-rune/examples/mac_flick.rs: a list with our scrolling as every app's
window has it on macOS. The gesture is posted through the system's event tap
(mac/post_scroll.swift), as a trackpad sends it: the fingers' phases, then, a few milliseconds
after they lift, the system's momentum (its begin, its continues, its end). We drop that momentum
and glide on our own physics (kit/docs/scrolling.md, "The system's momentum on macOS"), so the
list must move on after the lift by our glide's distance, v0 T / 4 with T = 0.063 v0^(1/3) and
v0 the fingers' speed, not by the system's momentum and not stop where the fingers left it.

The headless checks (mac_list.py, through examples/scroll_trace.rs) feed the renderer's runtime
directly and drop the momentum themselves, so they never pass through the renderer's macOS host,
which is where the glide was lost after the port to upstream's head (the host chose the system's
momentum over our glide). This check does.

    python3 tests/conformance/mac_flick.py MAC_FLICK_BINARY [GESTURE.json]

Prints PASS or FAIL `scroll.mac-flick.glides`, with the figures; exit status 1 on a FAIL. With a
GESTURE.json (post_scroll's format) it prints the list's travel after each lift instead (a replay
of recorded strokes), and judges nothing.
"""
import json
import os
import subprocess
import sys
import tempfile
import time

K = 0.063
HERE = os.path.dirname(os.path.abspath(__file__))
SPEED = 5000.0  # the fingers' speed in the scripted flick (points per second)


def flick():
    """May-begin, began, six movements of 40 points 8 ms apart, the lift; then the system's
    momentum 5 ms later, from about the lift's speed, decaying, 600 points in all."""
    ev = [{"t": 0.0, "dy": 0, "phase": 128, "momentum": 0}, {"t": 0.010, "dy": 0, "phase": 1, "momentum": 0}]
    ev += [{"t": 0.010 + 0.008 * (i + 1), "dy": -40, "phase": 2, "momentum": 0} for i in range(6)]
    lift = 0.010 + 0.008 * 6 + 0.002
    ev.append({"t": lift, "dy": 0, "phase": 4, "momentum": 0})
    d, t, m = 40.0, lift + 0.005, []
    while d >= 1:
        m.append({"t": round(t, 4), "dy": -round(d), "phase": 0, "momentum": 2})
        d *= 0.93
        t += 0.016
    m[0]["momentum"] = 1
    m.append({"t": round(t, 4), "dy": 0, "phase": 0, "momentum": 3})
    return {"events": ev + m}


def run(binary, gesture, seconds):
    tmp = tempfile.mkdtemp(prefix="mac-flick-")
    poster = os.path.join(tmp, "post_scroll")
    subprocess.run(["swiftc", "-O", os.path.join(HERE, "mac", "post_scroll.swift"), "-o", poster], check=True)
    path = os.path.join(tmp, "gesture.json")
    with open(path, "w") as f:
        json.dump(gesture, f)
    app = subprocess.Popen([binary, str(seconds)], stdout=subprocess.PIPE, text=True)
    first = app.stdout.readline()
    pid = json.loads(first)["ready"]
    time.sleep(0.5)
    posted = subprocess.run([poster, path, str(pid)], capture_output=True, text=True, timeout=seconds)
    frames = [json.loads(l) for l in app.stdout if l.strip()]
    app.wait(10)
    if posted.returncode != 0:
        raise SystemExit(f"post_scroll failed ({posted.returncode}): {posted.stderr.strip()}")
    return json.loads(posted.stdout), frames


def main():
    binary = sys.argv[1]
    if len(sys.argv) > 2:
        with open(sys.argv[2]) as f:
            gesture = json.load(f)
        span = gesture["events"][-1]["t"] + 3.0
        posted, frames = run(binary, gesture, span + 2.0)
        print(json.dumps({"posted": posted, "frames": len(frames), "samples": [[f["t"] - posted["first"], f["y"]] for f in frames]}))
        return 0
    gesture = flick()
    fingers = [e for e in gesture["events"] if e["momentum"] == 0]
    system = -sum(e["dy"] for e in gesture["events"] if e["momentum"])
    moved = -sum(e["dy"] for e in fingers)
    posted, frames = run(binary, gesture, 8.0)
    start = frames[0]["y"] if frames else 0.0
    end = frames[-1]["y"] if frames else 0.0
    glide = end - start - moved
    T = K * SPEED ** (1 / 3)
    want = SPEED * T / 4
    ok = len(frames) > 2 and 0.6 * want <= glide <= 1.5 * want
    line = {"glide": round(glide, 1), "want": round(want, 1), "fingers": moved, "system_momentum": system,
            "frames": len(frames), "posted": posted["posted"], "from": start, "to": end}
    print(f"{'PASS' if ok else 'FAIL'} scroll.mac-flick.glides: after the lift the list goes on by our glide "
          f"(0.6 to 1.5 times v0 T / 4), not by the system's momentum nor nothing: {json.dumps(line)}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
