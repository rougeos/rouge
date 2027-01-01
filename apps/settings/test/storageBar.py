"""Pointing at a part of the storage bar, or at its entry in the legend, lights both and fades the
rest (T802). In Kit's headless Linux session, with a real pointer; judged on the window's pixels.
Run from kit/ inside a session (tests/lib/session.sh), after
  node packages/cli/node/cli.mjs build --entry test/storageBar.tsx --out ../../build/settings-storage-bar/app.mjs
in apps/settings. Pictures go to KIT_JOB_FILES, or build/ci-logs/settings."""
import os
from pathlib import Path
import sys
import time

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402
from reading import walk  # noqa: E402

# The parts in their order, with their size of the disk's 512 GB.
PARTS = [("System", 32), ("Other People", 60), ("Projects", 62), ("Movies", 45), ("Downloads", 33),
         ("Documents", 30), ("Apps", 86), ("Shared Space", 84), ("Free for You", 80)]
OUT = Path(os.environ.get("KIT_JOB_FILES") or BUILD / "ci-logs/settings")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    app = App(bundle=str(BUILD / "settings-storage-bar/app.mjs"), cwd=str(APP), size="620x420", env={"KIT_LANG": "en"})
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        time.sleep(0.8)
        nodes = list(walk(app.tree()))
        card = next(n for n in nodes if n.get("label") == "Disk storage")["bounds"]
        texts = {}
        for n in nodes:
            words = n.get("text") or n.get("label") or ""
            for name, size in PARTS:
                if words.replace("\u2068", "").replace("\u2069", "") == f"{name} · {size} GB":
                    texts[name] = n["bounds"]
        check("storage-bar.legend", len(texts) == len(PARTS), sorted(texts))
        left, width, middle = card[0] + 12, card[2] - 24, card[1] + 12 + 20 + 8 + 8
        edges = [left + width * sum(s for _, s in PARTS[:i]) / 512 for i in range(len(PARTS) + 1)]
        bar = {name: ((edges[i] + edges[i + 1]) / 2, middle) for i, (name, _) in enumerate(PARTS)}
        # In the entry's padding, left of its dot.
        legend = {name: (b[0] - 16, b[1] + b[3] / 2) for name, b in texts.items()}
        window = window_rect(app.p.pid)

        def to(at):
            x, y = round(window["x"] + at[0]), round(window["y"] + at[1])
            pointer("move", x - 2, y)
            pointer("move", x, y)
            time.sleep(0.4)

        def look(tag):
            path = OUT / f"storage-bar-{tag}.png"
            app.inspect.snapshot(str(path))
            rows = png_rows(path.read_bytes())
            at = lambda point: pixel(rows, int(point[0]), int(point[1]))
            return {name: at(bar[name]) for name, _ in PARTS}, {name: at(legend[name]) for name in legend}

        away = (card[0] + 40, card[1] + card[3] + 30)
        to(away)
        rest = look("rest")

        def lit(tag, name):
            segments, entries = look(tag)
            full = [n for n in segments if segments[n] == rest[0][n]]
            marked = [n for n in entries if entries[n] != rest[1][n]]
            check(f"storage-bar.{tag}", full == [name] and marked == [name], {"not faded": full, "marked": marked})

        for name, _ in PARTS:
            slug = name.lower().replace(" ", "-")
            to(bar[name])
            lit(f"segment-{slug}", name)
            to(legend[name])
            lit(f"legend-{slug}", name)
        # On the line between two parts exactly one of them is lit.
        for i in range(1, len(PARTS)):
            for side in (-1, 1):
                to((edges[i] + side, middle))
                name = PARTS[i - 1 if side < 0 else i][0]
                lit(f"edge-{i}-{'before' if side < 0 else 'after'}", name)
        to(away)
        check("storage-bar.away", look("away") == rest, "as at rest")
    finally:
        app.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
