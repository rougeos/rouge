#!/usr/bin/env python3
"""The launcher's times (T972; docs/proposals/launcher.md, "How it is measured"), under our compositor
and with its software painter, with 40 apps and with 500, each with an icon of its own:

- from the program's start until the panel could be shown;
- from the key to the refresh that shows it, by the compositor's own clock;
- from a letter to the last picture it changed, so with its results in it. Read from the compositor's
  count of frames every 2 ms, so an upper bound by about that;
- the program's memory at rest, after that.

Prints one line a figure; it judges nothing (launcher.py does). Linux:

    python3 apps/shell-launcher/test/timing.py [--renderer pixman|gles] [--apps 40,500]"""
import argparse, os, random, statistics, struct, sys, time, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from launcher import BUNDLE, CODES, Desktop, ask, wait_for  # noqa: E402

WORDS = ["Disk", "Photo", "Music", "Mail", "Text", "Video", "Color", "Font", "Map", "Task", "Sound", "Web", "Code", "Clock", "Game", "Paint"]
KINDS = ["Viewer", "Editor", "Manager", "Player", "Tools", "Studio", "Browser", "Monitor", "Center", "Recorder"]


def icon(path, seed):
    """A PNG of 128 by 128, a disk in two colors on nothing."""
    rnd = random.Random(seed)
    a, b = (bytes(rnd.randrange(256) for _ in range(3)) + b"\xff" for _ in range(2))
    rows = b"".join(b"\0" + b"".join((a if x > y else b) if (x - 64) ** 2 + (y - 64) ** 2 < 3600 else b"\0\0\0\0" for x in range(128)) for y in range(128))
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 128, 128, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 1)) + chunk(b"IEND", b""))


def spread(ms):
    s = sorted(ms)
    return f"{statistics.median(s):.0f} ms at the median, {s[int(len(s) * 0.95)]:.0f} at the 95th percentile, {s[-1]:.0f} at the most, of {len(s)}" if s else "none"


def installed(n):
    """What puts `n` apps in the image's folder, before the program starts."""
    def put(d):
        icons = d.at("image", "share", "icons", "hicolor", "128x128", "apps")
        os.makedirs(icons)
        for i in range(n):
            id = f"org.example.App{i}"
            name = f"{WORDS[i % len(WORDS)]} {KINDS[i // len(WORDS) % len(KINDS)]}" + (f" {i // 160 + 1}" if i >= 160 else "")
            icon(os.path.join(icons, id + ".png"), i)
            d.install(id, name, image=True, icon=id)
    return put


def changes(d, code, quiet=0.15, most=2.0):
    """From a key to the last frame it changed: once none came for `quiet` s."""
    count = lambda: ask(d.ctl, {"cmd": "frames"})["frames"]["drawn"]
    before, t0 = count(), time.monotonic()
    d.key(code)
    seen, last = before, None
    while time.monotonic() - t0 < most and (last is None or time.monotonic() - last < quiet):
        n = count()
        if n != seen:
            seen, last = n, time.monotonic()
        time.sleep(0.002)
    return None if last is None else (last - t0) * 1000


def memory(pid):
    with open(f"/proc/{pid}/smaps_rollup") as f:
        return next(int(l.split()[1]) for l in f if l.startswith("Pss:")) / 1024


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--renderer", default="pixman")
    p.add_argument("--apps", default="40,500")
    o = p.parse_args()
    for n in map(int, o.apps.split(",")):
        d = Desktop(BUNDLE, renderer=o.renderer, prepare=installed(n))
        say = lambda what: print(f"MEASURE launcher, {n} apps, {o.renderer}: {what}", flush=True)
        try:
            ready = wait_for(lambda: d.now()["ready"], 40, 0.005)
            say(f"ready {(time.monotonic() - d.started) * 1000:.0f} ms after the compositor's start" if ready else f"never ready: {d.text()[-1500:]}")
            if not ready:
                continue
            wait_for(lambda: len(d.listed()[0]) == 20, 20, 0.02)
            say(f"its first page is listed at {(time.monotonic() - d.started) * 1000:.0f} ms")
            time.sleep(2)
            for i in range(30):
                d.is_ready()
                time.sleep(0.1 + 0.003 * (i % 6))  # the frame without it is over: a key in one waits for the next
                d.chord()
                time.sleep(0.2)
                d.chord()
            say("from the key to the screen " + spread([us / 1000 for us in d.now()["shown_us"][-30:]]))
            # What of that is the compositor's own drawing: each frame's time, the last 64.
            say("the compositor draws a frame in " + spread([us / 1000 for _, us in ask(d.ctl, {"cmd": "frames"})["frames"]["recent"]]))
            first, more = [], []
            for word in ("photo", "disk", "map", "studio", "game", "clock", "text", "web"):
                d.is_ready()
                d.chord()
                time.sleep(0.3)
                took = [changes(d, CODES[c]) for c in word]
                first += [t for t in took[:1] if t is not None]
                more += [t for t in took[1:] if t is not None]
                d.chord()
                time.sleep(0.2)
            say("from the first letter to its results " + spread(first))
            say("from a later letter to its results " + spread(more))
            time.sleep(1)
            say(f"the program's memory at rest {memory(d.pid()):.0f} MB")
        finally:
            d.stop(f"timing-{n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
