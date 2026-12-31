"""What the bars beside what plays cost while music plays (T2911): a measure, not a check.

For each way of drawing them (test/app/level.tsx, LEVELS_PLAY) and with the music paused, this
starts our compositor headless at the laptop's size on the CPU painter, and the bar as a piece of
it, drawing in software over recorded numbers. It reads the frames the bar presented, the frames
and pixels the compositor drew, and the processor time of both, over one turn of the music.

Linux, from kit/, with the native module and the compositor built:

    python3 ../desktop/apps/shell-menubar/test/levels_cost.py
"""
import json, os, shutil, signal, subprocess, sys, tempfile, time

import frame_cost as f

sys.path.insert(0, os.path.join(f.KIT, "tests", "lib"))
from compositor import COMPOSITOR  # noqa: E402
from kitapp import Inspect  # noqa: E402

# One turn of the recorded music, in seconds.
TURN = 26.0
BUNDLE = "../shell-menubar/test/app/dist/level.mjs"


def processor(pid):
    """The process's processor time in seconds, all its threads."""
    with open(f"/proc/{pid}/stat") as s:
        fields = s.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def bar_pid(socket_path):
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/environ", "rb") as e:
                if f"KIT_INSPECT={socket_path}".encode() in e.read().split(b"\0"):
                    with open(f"/proc/{pid}/comm") as c:
                        if c.read().startswith(("node", "kit", "MainThread")):
                            return int(pid)
        except OSError:
            pass
    raise RuntimeError("the bar's process is not found")


def measure(work, name, way, state):
    rt = os.path.join(work, name)
    os.makedirs(rt, mode=0o700)
    folder = f.piece(rt, BUNDLE)
    inspect = os.path.join(rt, "inspect.sock")
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, KIT_INSPECT=inspect, LEVELS_PLAY=way, STATE=state, RUNE_CPU_FIRST="only",
               DO_NOT_TRACK="1", MALLOC_ARENA_MAX="2")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "SWAYSOCK"):
        env.pop(k, None)
    log = open(os.path.join(rt, "compositor.log"), "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{f.SIZE[0]}x{f.SIZE[1]}", "--scale", str(f.SCALE),
                             "--renderer", "pixman", "--socket", "wayland-levels", "--control", "--shell-folders", folder],
                            env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, "wayland-levels.control")
    try:
        f.wait_for(lambda: os.path.exists(inspect), 60)
        time.sleep(8.0)
        bar = bar_pid(inspect)
        app = Inspect(inspect)
        read = lambda: (time.monotonic(), app.call("frames"), f.ask(ctl, {"cmd": "frames"})["frames"], processor(bar), processor(comp.pid))
        a = read()
        time.sleep(TURN)
        b = read()
        seconds = b[0] - a[0]
        drawn = b[2]["drawn"] - a[2]["drawn"]
        r = {"case": name, "bar_frames_a_second": round((b[1] - a[1]) / seconds, 1),
             "bar_ms_a_second": round((b[3] - a[3]) * 1000 / seconds, 1),
             "compositor_frames_a_second": round(drawn / seconds, 1),
             "compositor_ms_a_second": round((b[4] - a[4]) * 1000 / seconds, 1),
             "damaged_px_a_frame": round((b[2]["damaged_px"] - a[2]["damaged_px"]) / drawn) if drawn else 0}
        print(json.dumps(r), flush=True)
    except Exception:
        print(open(os.path.join(rt, "compositor.log"), errors="replace").read()[-4000:])
        raise
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()


def main():
    work = tempfile.mkdtemp(prefix="levels-cost-")
    try:
        f.build("../shell-menubar/test/app/level.tsx", BUNDLE)
        # Twice around, so that a slow moment of the machine shows as a difference.
        for turn in (1, 2):
            for way, state in (("today", "playing"), ("calm", "playing"), ("calmer", "playing"), ("calm", "paused")):
                measure(work, f"{way}-{state}-{turn}", way, state)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
