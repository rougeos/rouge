"""One picture opened in Preview again and again gets a window of one size (T3150): at rest, and with
every processor busy. A window takes its content's size only if it has it before it is first shown.

No picture helper is needed: where there is none, the window still takes the picture's size, which
Preview reads from the file, and shows that it cannot draw it."""
import os
from pathlib import Path
import struct
import subprocess
import sys
import zlib

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, window_rect  # noqa: E402

BUNDLE = os.environ.get("PREVIEW_BUNDLE", str(BUILD / "preview-first-size/app.mjs"))
STARTS = int(os.environ.get("PREVIEW_STARTS", "10"))
# kit.size in apps/preview/package.json: what a window opens at when it has no size for its content.
DEFAULT = (920, 620)
# Busy programs for each processor, while the starts "under load" run.
BUSY_EACH = 3


def png(width, height, orientation=None):
    """A cyan picture; with `orientation`, a camera's note of how it was held."""
    def part(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

    notes = b"" if orientation is None else part(b"eXIf", struct.pack(">2sHIHHHIHHI", b"MM", 42, 8, 1, 0x112, 3, 1, orientation, 0, 0))
    rows = (b"\0" + bytes((0, 255, 255)) * width) * height
    return (b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + notes
            + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b""))


def start(path, n, env=None):
    """The window's size, and the app's standard error, of one start with the file."""
    app = App(bundle=BUNDLE, cwd=APP, size=None, n=n, args=("--open", str(path)), env={"KIT_LANG": "en", **(env or {})})
    try:
        app.wait_first_frame(60)
        app.wait_sockets(30)
        app.inspect.idle(15)
        rect = window_rect(app.p.pid)
        return (rect["width"], rect["height"]), open(app.err_path, errors="replace").read()
    finally:
        app.stop()


class busy:
    """`with busy():` every processor of the machine has more to do than it can."""

    def __enter__(self):
        self.all = [subprocess.Popen([sys.executable, "-I", "-c", "while True: pass"])
                    for _ in range(BUSY_EACH * os.cpu_count())]

    def __exit__(self, *exc):
        for one in self.all:
            one.kill()
        for one in self.all:
            one.wait()
        return False


def sizes(path):
    rest = [start(path, 0) for _ in range(STARTS)]
    with busy():
        loaded = [start(path, 0) for _ in range(STARTS)]
    return rest, loaded


def main():
    folder = BUILD / "preview-first-size/files"
    folder.mkdir(parents=True, exist_ok=True)
    # Small (the window is at its smallest), ordinary, and one the camera turned: stored upright
    # of 360 by 600, it is shown 600 by 360.
    for name, data in (("small", png(300, 200)), ("ordinary", png(640, 360)), ("turned", png(360, 600, 6))):
        path = folder / f"{name}.png"
        path.write_bytes(data)
        rest, loaded = sizes(path)
        found = [size for size, _ in rest + loaded]
        said = [line for _, err in rest + loaded for line in err.splitlines() if "initialContentSize" in line]
        check(f"preview.first-size.{name}.one-size", len(set(found)) == 1,
              f"at rest {sorted(set(s for s, _ in rest))}, under load {sorted(set(s for s, _ in loaded))}")
        check(f"preview.first-size.{name}.the-pictures-size", DEFAULT not in found and not said,
              f"{sorted(set(found))}; {said[:2]}")
        if name == "turned":
            check("preview.first-size.turned.upright", all(width > height for width, height in found), sorted(set(found)))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
