"""What the bars beside what plays cost while music plays (T2911): a measure, not a check.

For each way of drawing them (test/app/level.tsx, LEVELS_PLAY) and with the music paused, this
starts the bar in the headless session at the laptop's size on the CPU, drawing in software over
recorded numbers. It reads the frames the bar presented and the processor time of the bar and of
the session's compositor (sway), over one turn of the music. Absolute times are the machine's and
the software painter's; the ratios between the ways are what it is for.

Linux, from kit/, after behaviour.sh's builds:

    eval "$(SESS_RES=2560x1600 tests/lib/session.sh start 1.75)"
    python3 ../desktop/apps/shell-menubar/test/levels_cost.py
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
PROGRAM = os.path.join(KIT, "..", "desktop", "apps", "shell")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App  # noqa: E402
from shell import shown_surface  # noqa: E402

# One turn of the recorded music, in seconds.
TURN = 26.0
ENTRY = "../shell-menubar/test/app/level.tsx"
BUNDLE = os.path.join(HERE, "app", "dist", "level.mjs")


def processor(pid):
    """The process's processor time in seconds, all its threads."""
    with open(f"/proc/{pid}/stat") as s:
        fields = s.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def family(root):
    """The process and all under it."""
    parents = {}
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/stat") as s:
                parents[int(pid)] = int(s.read().rsplit(")", 1)[1].split()[1])
        except OSError:
            pass
    found = [root]
    for pid in found:
        found += [child for child, parent in parents.items() if parent == pid]
    return found


def sway():
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/comm") as c:
                if c.read().strip() == "sway":
                    return int(pid)
        except OSError:
            pass
    raise RuntimeError("no sway")


def measure(name, way, state, n):
    app = App(bundle=BUNDLE, painter="cpu", n=n, cwd=PROGRAM, size=None, env={"LEVELS_PLAY": way, "STATE": state})
    try:
        app.wait_sockets(30)
        shown_surface(app)
        time.sleep(6.0)
        compositor = sway()
        read = lambda: (time.monotonic(), app.inspect.frames(), sum(map(processor, family(app.p.pid))), processor(compositor))
        a = read()
        time.sleep(TURN)
        b = read()
        seconds = b[0] - a[0]
        frames = lambda x: x if isinstance(x, int) else x["frames"]
        r = {"case": name, "frames_a_second": round((frames(b[1]) - frames(a[1])) / seconds, 1),
             "bar_ms_a_second": round((b[2] - a[2]) * 1000 / seconds, 1),
             "compositor_ms_a_second": round((b[3] - a[3]) * 1000 / seconds, 1)}
        print(json.dumps(r), flush=True)
    finally:
        app.stop()


def main():
    subprocess.run(["node", os.path.join(KIT, "packages", "cli", "node", "cli.mjs"), "build", "--entry", ENTRY, "--css",
                    "src/app.css", "--out", BUNDLE], cwd=PROGRAM, check=True, stdout=subprocess.DEVNULL)
    n = 40
    # Twice around, so that a slow moment of the machine shows as a difference.
    for turn in (1, 2):
        for way, state in (("today", "playing"), ("calm", "playing"), ("calmer", "playing"), ("calm", "paused")):
            n += 1
            measure(f"{way}-{state}-{turn}", way, state, n)


if __name__ == "__main__":
    main()
