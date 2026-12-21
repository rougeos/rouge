"""T042, temporary (removed before landing): a thread of 10,000 messages opened at its end, the
Messages test app with its long conversation made 10,000 long. For each start, prints the first
frame's time and CPU, the thread's rows mounted at the first frame and once idle, and every
frame's offset and extent over the first second."""
import os, sys, time, json
HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.join(HERE, "..")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App  # noqa: E402
from behaviour import node, walk  # noqa: E402

def rows(a):
    t = node(a, "messages-thread")
    return sum(1 for n in walk(t) if n.get("role") == "listitem") if t else -1

for run in range(3):
    a = App(bundle=os.path.join(KIT, "apps", "prototypes", "test", "app", "dist", "messages.mjs"), size="1000x600")
    try:
        f = a.wait_first_frame(60)
        a.wait_sockets()
        a.inspect.call("lists", record=True)
        first_rows = rows(a)
        time.sleep(1.0)
        a.inspect.idle(10)
        frames = a.inspect.call("lists", record=False)["frames"]
        th = [(round(l["offset"]), round(l["max"])) for fr in frames for l in fr.get("lists") or [] if l.get("id") == "messages-thread"]
        print("LONGTHREAD", json.dumps({"run": run, "first_frame_ms": f.get("ms"), "since_launch_ms": f.get("sinceLaunchMs"),
              "cpu_ms": f.get("processCpuMs"), "rows_soon_after_first": first_rows, "rows_idle": rows(a),
              "frames_after": len(th), "places": sorted(set(th))[:8]}), flush=True)
    finally:
        a.stop()
