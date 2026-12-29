#!/usr/bin/env python3
"""`useVideo` and `<Video>` in a real window (T2632; docs/video.md), in test/app/video.tsx, with clips made
here: six seconds, a color a second, a yellow column at the left and a cyan one at the right, and a
tone. The sound goes to a sound server started for this check, which says who plays into it.

- nothing: an app that shows no video has nothing of GStreamer loaded;
- fits: a wide picture and a tall one are whole, in their proportions and in the middle of their box,
  with black around them;
- plays: it plays, says where it is, pauses; a seek while paused changes the picture;
- again: after the end, play begins again;
- at: a place asked for while the file opens is gone to;
- refused: a file of no kind is unsupported, one that is not there unreadable;
- changed: another file ends the sound of the one before and lets it go;
- closed: the window's close does, and the app goes on.

Linux, in the headless session, on the GPU painter (a software one there), the only one that draws
surfaces. It needs GStreamer, `gst-launch-1.0` and PulseAudio (tests/ci/setup-fedora.sh).

    python3 packages/components/test/video.py"""
import json, os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import wait_for  # noqa: E402
from images import near, read_ppm, screenshot_ppm  # noqa: E402
from kitapp import App, RUN  # noqa: E402
from reading import node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "video.mjs")
FPS, SECONDS, RATE = 25, 6, 48000
RED, GREEN, BLUE, MAGENTA, GRAY, ORANGE = (220, 30, 30), (30, 180, 30), (30, 30, 220), (200, 30, 200), (128, 128, 128), (230, 130, 20)
COLORS = (RED, GREEN, BLUE, MAGENTA, GRAY, ORANGE)
YELLOW, CYAN, BLACK = (230, 230, 30), (30, 230, 230), (0, 0, 0)


def make(folder, name, width, height):
    """A clip of the colors, one a second, with its two columns, and a tone."""
    edge = width // 20
    with open(os.path.join(folder, "pictures"), "wb") as f:
        for color in COLORS:
            row = bytes(YELLOW) * edge + bytes(color) * (width - 2 * edge) + bytes(CYAN) * edge
            f.write(row * height * FPS)
    with open(os.path.join(folder, "sound"), "wb") as f:
        # A square wave of 440 Hz, quiet.
        wave = b"".join((1000 if i * 880 // RATE % 2 else -1000).to_bytes(2, "little", signed=True) for i in range(RATE))
        f.write(wave * SECONDS)
    line = (f"filesrc location=pictures ! rawvideoparse width={width} height={height} format=rgb framerate={FPS}/1 ! videoconvert "
            f"! vp8enc deadline=1 keyframe-max-dist=10 target-bitrate=3000000 ! queue ! m. "
            f"filesrc location=sound ! rawaudioparse pcm-format=s16le sample-rate={RATE} num-channels=1 ! audioconvert "
            f"! opusenc ! queue ! m. webmmux name=m ! filesink location={name}")
    subprocess.run(["gst-launch-1.0", "-q", *line.split()], cwd=folder, check=True, timeout=60)


class Sound:
    """A PulseAudio of this check's own, which plays into nothing."""

    def __init__(self, folder):
        self.socket = os.path.join(folder, "pulse")
        self.env = {"PULSE_SERVER": "unix:" + self.socket, "PULSE_RUNTIME_PATH": os.path.join(folder, "pulse-run")}
        self.log = open(os.path.join(folder, "pulse.log"), "w")
        self.p = subprocess.Popen(
            ["pulseaudio", "-n", "--daemonize=no", "--exit-idle-time=-1", "--use-pid-file=false",
             "-L", "module-null-sink", "-L", f"module-native-protocol-unix socket={self.socket}"],
            env=dict(os.environ, **self.env), stdout=self.log, stderr=self.log)
        if not wait_for(lambda: os.path.exists(self.socket), 60):
            raise RuntimeError("no sound server: " + open(self.log.name).read()[-2000:])

    def streams(self):
        """The numbers of what plays into it, or waits to."""
        said = subprocess.run(["pactl", "list", "short", "sink-inputs"], env=dict(os.environ, **self.env), capture_output=True, text=True, check=True, timeout=10).stdout
        return [line.split()[0] for line in said.splitlines()]

    def is_held_back(self):
        """Whether all that plays into it has stopped for now."""
        said = subprocess.run(["pactl", "list", "sink-inputs"], env=dict(os.environ, **self.env, LC_ALL="C"), capture_output=True, text=True, check=True, timeout=10).stdout
        corked = [line.split()[-1] for line in said.splitlines() if "Corked:" in line]
        return bool(corked) and all(word == "yes" for word in corked)

    def stop(self):
        self.p.terminate()
        self.p.wait(10)


def held(pid, path):
    """Whether the process has the file open."""
    folder = f"/proc/{pid}/fd"
    for fd in os.listdir(folder):
        try:
            if os.readlink(os.path.join(folder, fd)) == path:
                return True
        except OSError:
            pass
    return False


def within(seconds, pred):
    end = time.time() + seconds
    while not (v := pred()) and time.time() < end:
        time.sleep(0.05)
    return v


def says(a, name, value, seconds=15):
    return within(seconds, lambda: out(a, name) == value)


def number(a, name):
    value = out(a, name)
    try:
        return float(value)
    except (TypeError, ValueError):
        return -1.0


def seen(a, places):
    """What is on screen at these places of the video's box."""
    a.inspect.idle(5)
    path = os.path.join(RUN, "video.ppm")
    screenshot_ppm(a, path)
    w, _, px = read_ppm(path)
    box = node(a, "video").get("bounds") or [0, 0, 0, 0]
    at = lambda x, y: tuple(px[(int(box[1] + y) * w + int(box[0] + x)) * 3:][:3])
    return box, [at(x, y) for x, y in places]


# The wide clip in its box of 400 by 300: 400 by 150, from 75 down.
WIDE = ((200, 150), (6, 150), (393, 150), (200, 80), (200, 219), (200, 69), (200, 230), (6, 6), (393, 293))
# The tall one: 150 by 300, from 125 across.
TALL = ((200, 150), (129, 150), (271, 150), (200, 5), (200, 294), (119, 150), (280, 150), (6, 6), (393, 293))


def shows(a, color, places=WIDE, seconds=5):
    """The picture of `color` is there, whole and in the middle, with black around it."""
    want = (color, YELLOW, CYAN, color, color, BLACK, BLACK, BLACK, BLACK)
    last = []

    def is_there():
        box, colors = seen(a, places)
        last[:] = [box, colors]
        return box[2:] == [400, 300] and all(near(c, w, 45) for c, w in zip(colors, want))
    return within(seconds, is_there), last


def loaded(pid):
    with open(f"/proc/{pid}/maps") as f:
        return sorted({line.split()[-1] for line in f if "libgst" in line})


def start(folder, sound):
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "video-check", "type": "module", "kit": {"id": "com.rougeos.test.Video", "runsWithoutWindow": True, "playsSound": True}}, f)
    env = dict(sound.env, VIDEO_DIR=folder, GST_REGISTRY=os.path.join(folder, "registry.bin"))
    a = App(bundle=BUNDLE, size="560x480", n=0, painter="gpu", cwd=folder, env=env)
    a.wait_first_frame(60)
    a.wait_sockets()
    return a


def judge(a, folder, sound):
    wide, tall = os.path.join(folder, "wide.webm"), os.path.join(folder, "tall.webm")
    pid = a.p.pid
    a.inspect.idle(5)
    check("video.nothing.no-gstreamer", loaded(pid) == [] and sound.streams() == [], (loaded(pid)[:3], sound.streams()))

    a.inspect.act("open-wide")
    ready = says(a, "state", "ready", 30)
    check("video.fits.ready", ready and (out(a, "playing"), out(a, "duration")) == ("no", "6.00"), (out(a, "state"), out(a, "playing"), out(a, "duration")))
    check("video.fits.loaded-now", any("libgstreamer" in line for line in loaded(pid)), loaded(pid)[:3])
    is_shown, last = shows(a, RED)
    check("video.fits.wide", is_shown, last)

    a.inspect.act("seek")
    is_shown, last = shows(a, BLUE)
    check("video.plays.paused-seek", is_shown and says(a, "position", "2.50") and out(a, "playing") == "no", (last, out(a, "position")))

    a.inspect.act("play")
    going = within(5, lambda: number(a, "position") > 3.2)
    check("video.plays.position", going and out(a, "playing") == "yes", (out(a, "position"), out(a, "playing")))
    check("video.plays.sound", len(within(5, sound.streams) or []) == 1 and held(pid, wide), (sound.streams(), held(pid, wide)))
    a.inspect.act("pause")
    says(a, "playing", "no")
    time.sleep(0.3)
    stopped = number(a, "position")
    # Longer than a color lasts: what the player went on showing would be another by then, whatever the app says.
    time.sleep(1.5)
    is_shown, last = shows(a, COLORS[min(max(int(stopped), 0), SECONDS - 1)], seconds=0)
    silent = within(5, sound.is_held_back)
    check("video.plays.pause", out(a, "playing") == "no" and number(a, "position") == stopped > 2.5 and is_shown and silent, (stopped, number(a, "position"), silent, last))

    a.inspect.act("near-end")
    a.inspect.act("play")
    ended = says(a, "state", "ended")
    check("video.again.ended", ended and (out(a, "playing"), out(a, "position")) == ("no", "6.00"), (out(a, "state"), out(a, "playing"), out(a, "position")))
    is_shown, last = shows(a, ORANGE)
    check("video.again.last-picture", is_shown, last)
    a.inspect.act("play")
    begun = within(5, lambda: out(a, "state") == "ready" and out(a, "playing") == "yes" and 0.3 < number(a, "position") < 4)
    check("video.again.begins", begun, (out(a, "state"), out(a, "playing"), out(a, "position")))

    before = sound.streams()
    a.inspect.act("open-tall")
    ready = says(a, "state", "ready") and says(a, "playing", "no")
    is_shown, last = shows(a, RED, TALL)
    check("video.fits.tall", ready and is_shown, last)
    ended = within(5, lambda: not held(pid, wide) and len(sound.streams()) == 1 and sound.streams() != before)
    check("video.changed.lets-go", ended and held(pid, tall), (before, sound.streams(), held(pid, wide), held(pid, tall)))

    a.inspect.act("open-noise")
    refused = says(a, "state", "unsupported")
    check("video.refused.unsupported", refused and within(5, lambda: sound.streams() == [] and not held(pid, tall) and not held(pid, os.path.join(folder, "noise.webm"))), (out(a, "state"), sound.streams()))
    a.inspect.act("open-missing")
    check("video.refused.unreadable", says(a, "state", "unreadable"), out(a, "state"))

    a.inspect.act("open-at")
    ready = says(a, "state", "ready")
    is_shown, last = shows(a, MAGENTA)
    check("video.at.place", ready and is_shown and says(a, "position", "3.50"), (last, out(a, "position")))

    a.inspect.act("play")
    playing = within(5, lambda: number(a, "position") > 3.6 and sound.streams())
    had = (bool(playing), held(pid, wide))
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid:
            subprocess.run(["swaymsg", f"[con_id={n['id']}]", "kill"], capture_output=True, timeout=5)
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    ended = within(10, lambda: sound.streams() == [] and not held(pid, wide))
    check("video.closed.ends", had == (True, True) and ended and a.p.poll() is None, (had, sound.streams(), a.p.poll()))


def main():
    if not os.path.exists(BUNDLE):
        check("video.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    folder = os.path.realpath(tempfile.mkdtemp(prefix="kit-video-"))
    sound = a = None
    try:
        make(folder, "wide.webm", 640, 240)
        make(folder, "tall.webm", 120, 240)
        with open(os.path.join(folder, "noise.webm"), "wb") as f:
            f.write(bytes((i * 2654435761 >> 24) & 255 for i in range(65536)))
        sound = Sound(folder)
        a = start(folder, sound)
        judge(a, folder, sound)
    finally:
        if a:
            if failures:
                print(open(a.err_path, errors="replace").read()[-3000:])
            a.stop()
        if sound:
            sound.stop()
        shutil.rmtree(folder, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
