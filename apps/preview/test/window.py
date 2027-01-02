"""Preview's new keys, pressed on our desktop under our compositor, with either choice of shortcut key
(T3165): Actual Size (with 0) and Zoom to Fit (with 9), over a picture of the check's own that is
larger than the window. The windows are the app's own; the picture is drawn by test/window.tsx, as
the base's picture helper is not here. Build that first (kit-react build --entry test/window.tsx
--out ../../build/preview-window/app.mjs). UNJUDGED without the compositor."""
import json
import os
from pathlib import Path
import struct
import sys
import tempfile
import zlib

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUNDLE = KIT.parent / "build/preview-window/app.mjs"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures, not_judged  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from desktop_app import app_on_desktop  # noqa: E402
from driving import wait_for  # noqa: E402
from reading import walk  # noqa: E402

WIDTH, HEIGHT = 2400, 1600


def picture(path):
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    rows = (b"\0" + b"\x30\x60\x90" * WIDTH) * HEIGHT
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, HEIGHT, 8, 2, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def run(chosen, n, work):
    file = Path(work) / "wide.png"
    picture(file)
    name = "preview." + chosen
    with app_on_desktop(chosen, str(BUNDLE), APP, "920x620", n, args=("--files", str(file))) as (app, press, _):
        said = lambda: json.dumps(app.tree(), ensure_ascii=False)
        # A fitted picture says its size alone; any other zoom says its percentage too.
        is_fitted = lambda: f"{WIDTH:,} × {HEIGHT:,} pixels" in (tree := said()) and "pixels · " not in tree
        is_actual = lambda: "pixels · 100%" in said()
        seen = lambda: [n["label"] for n in walk(app.tree()) if n.get("label")]
        check(name + ".open", wait_for(is_fitted, tries=100), seen())
        press("0", "mod")
        check(name + ".actual-size", wait_for(is_actual), seen())
        press("9", "mod")
        check(name + ".zoom-to-fit", wait_for(is_fitted), seen())


def main():
    if not os.path.exists(COMPOSITOR):
        not_judged("preview.keys", "no compositor", COMPOSITOR)
        return 0
    with tempfile.TemporaryDirectory(prefix="pv-") as work:
        run("command", 84, work)
        run("control", 85, work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
