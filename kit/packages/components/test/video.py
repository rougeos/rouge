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
- closed: the window's close does, and the app goes on;
- colors: patches of known numbers are the colors that they must be, by the matrix and range that the
  file names, or by its lines where it names none;
- turned, pixels: a clip with a turn in its tag stands as it says, one with pixels twice as wide as
  high is seen so;
- silent: a sound server that goes away in the middle leaves the picture playing;
- system: H.264 and H.265, which go to the system's decoder, show its pictures of 8 and of 10 bits in
  their colors. A stand-in of the decoder answers on its socket; with KIT_MEDIA_SERVICE (the base's
  program) and KIT_FFMPEG (with libx264 and libx265) the decoder is the real one, on clips of the patches.

Linux, in the headless session, on the GPU painter (a software one there), the only one that draws
surfaces. It needs GStreamer, `gst-launch-1.0` and PulseAudio (tests/ci/setup-fedora.sh).

    python3 packages/components/test/video.py"""
import fcntl, json, mmap, os, shutil, socket, struct, subprocess, sys, tempfile, threading, time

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


# Patches of Y, Cb and Cr, side by side. By BT.601 and BT.709, and by the two ranges, each is another color.
PATCHES = ((120, 90, 180), (140, 60, 100), (100, 180, 90), (180, 110, 140))
BT601, BT709 = (0.299, 0.114), (0.2126, 0.0722)
# Each clip: its name, its size, what its caps say to the muxer (None: no colors named), and what it is.
COLORED = (
    ("limited601.webm", 320, 240, "2:4:5:1", BT601, False),
    ("full601.webm", 320, 240, "1:4:5:1", BT601, True),
    ("limited709.webm", 320, 240, "2:3:5:1", BT709, False),
    ("full709.webm", 320, 240, "1:3:5:1", BT709, True),
    ("unnamed480.webm", 640, 480, None, BT601, False),
    # GStreamer's own rule would take this one for BT.709.
    ("unnamed640.webm", 480, 640, None, BT601, False),
    ("unnamed720.webm", 960, 720, None, BT709, False),
)
# Quarters of a picture: top left, top right, bottom left, bottom right.
QUARTERS = (RED, GREEN, BLUE, GRAY)
# Each clip with a turn: what stands where, read the same way.
TURNED = (
    ("rotate-90", (2, 0, 3, 1)),
    ("rotate-180", (3, 2, 1, 0)),
    ("rotate-270", (1, 3, 0, 2)),
    ("flip-rotate-0", (1, 0, 3, 2)),
)
BT2020 = (0.2627, 0.0593)
# What the system's decoder is asked for: each clip, its bits, the code points that it says of its pictures
# (matrix, range), and what they are.
SYSTEM = (
    ("system8.mp4", 8, 1, 1, BT709, False),
    ("system10.mp4", 10, 9, 2, BT2020, True),
)
CLIPS = [c[0] for c in COLORED] + [f"{turn}.mp4" for turn, _ in TURNED] + ["pixels.mkv"] + [c[0] for c in SYSTEM]
DATA = os.path.join(KIT, "crates", "video", "tests", "data")


def rgb(patch, matrix, is_full):
    """The color of one Y, Cb and Cr."""
    (y, cb, cr), (kr, kb) = patch, matrix
    if not is_full:
        y, cb, cr = (y - 16) * 255 / 219, (cb - 128) * 255 / 224 + 128, (cr - 128) * 255 / 224 + 128
    r, b = y + 2 * (1 - kr) * (cr - 128), y + 2 * (1 - kb) * (cb - 128)
    g = (y - kr * r - kb * b) / (1 - kr - kb)
    return tuple(min(max(round(v), 0), 255) for v in (r, g, b))


def launch(folder, line):
    subprocess.run(["gst-launch-1.0", "-q", *line.split()], cwd=folder, check=True, timeout=60)


def make_others(folder):
    """The clips of CLIPS, a second of one picture each, without sound."""
    for name, width, height, colorimetry, _, _ in COLORED:
        band = width // len(PATCHES)
        planes = [b"".join(bytes([p[i]]) * (band // (1 if i == 0 else 2)) for p in PATCHES) * (height // (1 if i == 0 else 2)) for i in range(3)]
        with open(os.path.join(folder, "pictures"), "wb") as f:
            f.write(b"".join(planes) * FPS)
        # After the encoder the caps say what the muxer is to write: the numbers stay as they are.
        caps = f"capssetter join=true caps=video/x-vp8,colorimetry=(string){colorimetry}" if colorimetry else \
            f"capssetter replace=true caps=video/x-vp8,width={width},height={height},framerate={FPS}/1"
        launch(folder, f"filesrc location=pictures ! rawvideoparse width={width} height={height} format=i420 framerate={FPS}/1 "
                       f"! vp8enc deadline=1 min-quantizer=0 max-quantizer=4 ! {caps} ! webmmux ! filesink location={name}")
    width, height = 320, 240
    with open(os.path.join(folder, "pictures"), "wb") as f:
        top, bottom = (bytes(a) * (width // 2) + bytes(b) * (width // 2) for a, b in (QUARTERS[:2], QUARTERS[2:]))
        f.write((top * (height // 2) + bottom * (height // 2)) * FPS)
    raw = f"filesrc location=pictures ! rawvideoparse width={width} height={height} format=rgb framerate={FPS}/1 ! videoconvert"
    for turn, _ in TURNED:
        launch(folder, f"{raw} ! video/x-raw,format=I420 ! vp9enc deadline=1 target-bitrate=3000000 ! taginject tags=image-orientation={turn} ! vp9parse ! mp4mux ! filesink location={turn}.mp4")
    launch(folder, f"{raw} ! video/x-raw,format=I420 ! vp8enc deadline=1 target-bitrate=3000000 ! capssetter join=true caps=video/x-vp8,pixel-aspect-ratio=(fraction)2/1 ! matroskamux ! filesink location=pixels.mkv")


class Decoder:
    """The system's decoder's socket (os/services/media/protocol): the base's program, one a connection,
    or a stand-in whose pictures are the patches."""

    # The stand-in says to each opening that the app's share is in use.
    is_busy = False
    # The shape of a pixel that the stand-in's pictures say: 0 and 0, not said.
    shape = (0, 0)

    def __init__(self, program):
        self.program = program
        self.folder = os.path.join(os.environ["XDG_RUNTIME_DIR"], "rouge-media")
        os.makedirs(self.folder, mode=0o700, exist_ok=True)
        path = os.path.join(self.folder, "decode")
        if os.path.exists(path):
            os.remove(path)
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.bind(path)
        self.socket.listen()
        self.opened = []
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            try:
                connection = self.socket.accept()[0]
            except OSError:
                return
            self.opened.append(connection.fileno())
            if self.program:
                child = subprocess.Popen([self.program], stdin=connection)
                connection.close()
                threading.Thread(target=child.wait, daemon=True).start()
            else:
                threading.Thread(target=stand_in, args=(connection,), daemon=True).start()

    def stop(self):
        self.socket.close()
        shutil.rmtree(self.folder, ignore_errors=True)


def stand_in(connection):
    """One stream: each packet of video is a picture of the patches, 8 bits for H.264 and 10 for H.265,
    each of sound is silence. The pictures' memory is asked of the client."""
    said = b""
    files = []

    def more():
        nonlocal said
        part, came, _, _ = socket.recv_fds(connection, 65536, 4)
        if not part:
            raise ConnectionError
        files.extend(came)
        said += part

    def send(kind, body):
        connection.sendall(struct.pack("<IB", len(body) + 1, kind) + body)

    width, height, slots, held, pool, is_asked = 320, 240, 6, set(), None, False
    try:
        while b"\0" not in said:
            more()
        call, said = said.split(b"\0", 1)
        codec = json.loads(call)["parameters"]["codec"]
        if Decoder.is_busy:
            connection.sendall(b'{"error":"com.rougeos.Media.Busy","parameters":{}}\0')
            return
        connection.sendall(b'{"parameters":{"version":2}}\0')
        bits = 8 if codec == "h264" else 10
        _, _, matrix, color_range, _, _ = SYSTEM[0 if bits == 8 else 1]
        sample = 1 if bits == 8 else 2
        band = width // len(PATCHES)
        planes = []
        for i, (w, h) in enumerate(((width, height), (width // 2, height // 2), (width // 2, height // 2))):
            row = b"".join((p[i] * (1 if bits == 8 else 4)).to_bytes(sample, "little") * (band * w // width) for p in PATCHES)
            planes.append(row * h)
        picture = b"".join(planes)
        # A whole number of pages.
        size = (len(picture) + 4095) // 4096 * 4096
        waiting = []
        while True:
            while len(said) >= 4 and len(said) >= 4 + struct.unpack_from("<I", said)[0]:
                length = struct.unpack_from("<I", said)[0]
                kind, body, said = said[4], said[5:4 + length], said[4 + length:]
                if kind == 1:
                    send(24, b"")
                    waiting.append(body[:8])
                elif kind == 2:
                    held.discard(struct.unpack("<II", body)[1])
                elif kind == 3:
                    send(19, b"")
                elif kind == 4:
                    waiting = []
                    send(21, body)
                elif kind == 5:
                    fd = files.pop(0)
                    pool = mmap.mmap(fd, size * slots)
                    # F_ADD_SEALS: no shrinking, no growing, no new writers.
                    fcntl.fcntl(fd, 1033, 2 | 4 | 0x10)
                    os.close(fd)
            while waiting:
                if codec == "aac":
                    send(18, waiting.pop(0) + struct.pack("<IIQ", RATE, 1, 4) + bytes(4096))
                    continue
                if pool is None:
                    if not is_asked:
                        send(16, struct.pack("<III", 1, slots, size))
                        is_asked = True
                    break
                free = [n for n in range(slots) if n not in held]
                if not free:
                    break
                slot = free[0]
                pool[slot * size:slot * size + len(picture)] = picture
                offsets = [slot * size, slot * size + len(planes[0]), slot * size + len(planes[0]) + len(planes[1])]
                strides = [width * sample, width // 2 * sample, width // 2 * sample]
                send(17, struct.pack("<II", 1, slot) + waiting.pop(0) + struct.pack("<II4I", width, height, 0, 0, width, height)
                     + bytes([1 if bits == 8 else 2, matrix, color_range, 2, 2, 0]) + struct.pack("<3I3III", *offsets, *strides, *Decoder.shape))
                held.add(slot)
            more()
    except (ConnectionError, OSError):
        pass
    finally:
        connection.close()


def make_system(folder):
    """The clips of SYSTEM. For the stand-in, whose pictures are its own, clips of crates/video/tests/data;
    for the real decoder, the patches, encoded."""
    ffmpeg = os.environ.get("KIT_FFMPEG") if os.environ.get("KIT_MEDIA_SERVICE") else None
    for (name, bits, matrix, _, _, is_full), stored in zip(SYSTEM, ("h264-aac.mp4", "hevc-aac.mp4")):
        if not ffmpeg:
            shutil.copy(os.path.join(DATA, stored), os.path.join(folder, name))
            continue
        width, height = 320, 240
        band = width // len(PATCHES)
        planes = [b"".join(bytes([p[i]]) * (band // (1 if i == 0 else 2)) for p in PATCHES) * (height // (1 if i == 0 else 2)) for i in range(3)]
        with open(os.path.join(folder, "pictures"), "wb") as f:
            f.write(b"".join(planes) * FPS)
        encoder = "libx264" if bits == 8 else "libx265"
        pixels = "yuv420p" if bits == 8 else "yuv420p10le"
        space = "bt709" if matrix == 1 else "bt2020nc"
        # The values as they are: 10 bits are 8 bits times four. The colors are named on the pictures themselves, which
        # is what an encoder writes into its stream.
        named = f"setparams=colorspace={space}:range={'pc' if is_full else 'tv'}"
        subprocess.run([ffmpeg, "-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "yuv420p", "-s", f"{width}x{height}", "-r", str(FPS),
                        "-i", "pictures", "-vf", f"format={pixels},{named}", "-c:v", encoder, "-preset", "medium", "-crf", "4",
                        "-pix_fmt", pixels, name], cwd=folder, check=True, timeout=120)


def judge_system(a):
    """The clips of SYSTEM, in their order."""
    for name, _, _, _, matrix, is_full in SYSTEM:
        a.inspect.act("open-next")
        places = [(int(200 + (i - 1.5) * 100), 150) for i in range(4)]
        is_shown, last = stand(a, places, [rgb(p, matrix, is_full) for p in PATCHES], off=6, seconds=10)
        check(f"video.system.{name.split('.')[0]}", is_shown, last)
    if os.environ.get("KIT_MEDIA_SERVICE"):
        return
    # The last clip again, with the app's share of the decoder in use, and then free.
    Decoder.is_busy = True
    a.inspect.act("try-again")
    check("video.system.busy", says(a, "state", "busy") and says(a, "playing", "no"), out(a, "state"))
    Decoder.is_busy = False
    check("video.system.busy.stays", not within(2, lambda: out(a, "state") != "busy"), out(a, "state"))
    a.inspect.act("try-again")
    check("video.system.busy.again", says(a, "state", "ready"), out(a, "state"))
    # The last clip once more, its pictures now saying pixels twice as wide as high: 640 by 240 as it is
    # seen, so 400 by 150 in the box, from 75 down.
    Decoder.shape = (2, 1)
    a.inspect.act("try-again")
    _, _, _, _, matrix, is_full = SYSTEM[-1]
    places = [(int(200 + (i - 1.5) * 100), 112) for i in range(4)] + [(200, 40), (200, 260)]
    is_shown, last = stand(a, places, [rgb(p, matrix, is_full) for p in PATCHES] + [BLACK, BLACK], off=6, seconds=10)
    check("video.system.shape", is_shown, last)
    Decoder.shape = (0, 0)


class Sound:
    """A PulseAudio of this check's own, which plays into nothing."""

    def __init__(self, folder):
        self.socket = os.path.join(folder, "pulse")
        self.env = {"PULSE_SERVER": "unix:" + self.socket, "PULSE_RUNTIME_PATH": os.path.join(folder, "pulse-run")}
        self.log = open(os.path.join(folder, "pulse.log"), "w")
        self.start()

    def start(self):
        if os.path.exists(self.socket):
            os.remove(self.socket)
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
    env = dict(sound.env, VIDEO_DIR=folder, VIDEO_CLIPS=",".join(CLIPS), GST_REGISTRY=os.path.join(folder, "registry.bin"))
    a = App(bundle=BUNDLE, size="560x480", n=0, painter="gpu", cwd=folder, env=env)
    a.wait_first_frame(60)
    a.wait_sockets()
    return a


def stand(a, places, want, off=45, seconds=5):
    """Whether these places of the box come to have these colors."""
    last = []

    def is_there():
        box, colors = seen(a, places)
        last[:] = [colors]
        return box[2:] == [400, 300] and all(near(c, w, off) for c, w in zip(colors, want))
    return within(seconds, is_there), (want, last)


def judge_others(a):
    """The clips of CLIPS, in their order."""
    for name, width, height, _, matrix, is_full in COLORED:
        a.inspect.act("open-next")
        # The picture's place in the box of 400 by 300, and the middle of each patch.
        scale = min(400 / width, 300 / height)
        places = [(int(200 + (i - 1.5) * width / 4 * scale), 150) for i in range(4)]
        is_shown, last = stand(a, places, [rgb(p, matrix, is_full) for p in PATCHES], off=6)
        check(f"video.colors.{name.split('.')[0]}", is_shown, last)
    for turn, order in TURNED:
        a.inspect.act("open-next")
        left, top, width, height = (87, 0, 225, 300) if turn in ("rotate-90", "rotate-270") else (0, 0, 400, 300)
        places = [(left + width * x // 4, top + height * y // 4) for y in (1, 3) for x in (1, 3)]
        is_shown, last = stand(a, places, [QUARTERS[i] for i in order])
        check(f"video.turned.{turn}", is_shown, last)
    a.inspect.act("open-next")
    # 640 by 240 as it is seen: 400 by 150, from 75 down.
    is_shown, last = stand(a, ((100, 112), (300, 112), (100, 187), (300, 187), (200, 40), (200, 260)), (*QUARTERS, BLACK, BLACK))
    check("video.pixels.shape", is_shown, last)
    judge_system(a)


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

    judge_others(a)

    a.inspect.act("open-at")
    ready = says(a, "state", "ready")
    is_shown, last = shows(a, MAGENTA)
    check("video.at.place", ready and is_shown and says(a, "position", "3.50"), (last, out(a, "position")))

    a.inspect.act("play")
    going = within(5, lambda: number(a, "position") > 3.6 and sound.streams())
    sound.stop()
    # A color lasts a second: two on, another is there.
    on = within(8, lambda: number(a, "position") > 5.2 or out(a, "state") == "ended")
    is_shown, last = shows(a, ORANGE)
    check("video.silent.server-gone", bool(going) and on and is_shown and out(a, "state") in ("ready", "ended"), (bool(going), out(a, "state"), out(a, "position"), last))

    # A server again, and the file again, which finds it.
    sound.start()
    a.inspect.act("open-wide")
    a.inspect.act("play")
    playing = within(5, lambda: out(a, "state") == "ready" and number(a, "position") > 0.3 and sound.streams())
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
    sound = a = decoder = None
    try:
        make(folder, "wide.webm", 640, 240)
        make(folder, "tall.webm", 120, 240)
        make_others(folder)
        make_system(folder)
        decoder = Decoder(os.environ.get("KIT_MEDIA_SERVICE"))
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
        if decoder:
            decoder.stop()
        shutil.rmtree(folder, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
