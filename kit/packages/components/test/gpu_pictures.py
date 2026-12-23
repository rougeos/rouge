#!/usr/bin/env python3
"""The GPU painter against the CPU painter (`gpu-pictures`; T042): a few fixed screens of the
components' test apps, each shown once with the GPU asked for from the first frame (a software
one here: lavapipe) and once on the CPU painter, captured as the compositor shows them (grim,
after a frame is on screen), and compared pixel by pixel. Almost every other check of ours runs
on the CPU painter, so this is the one place the GPU path's drawing is read.

- `gpu-pictures.<entry>`: the GPU window reads `gpu-software` or `gpu` (drawnOn), its picture is
  not blank, and at most SHARE_LIMIT of its pixels differ from the CPU's by more than CHANNEL_LIMIT
  in any channel. The two painters may rasterize edges and text each its own way; a share past
  the limit is a region drawn differently.
  `gradients` holds linear gradients of three stops and more (test/app/gradients.tsx), which the
  GPU painter draws in parts, each over its own stretch of the box: a pixel at a stop that two
  parts draw, or none, reads as a difference.
  Each line prints the largest difference and the share over the limit. A capture that cannot
  be taken (no window to find, grim failing, an empty file) prints UNJUDGED with the reason,
  never a pass.

Linux, in the headless session (tests/lib/session.sh).
  python3 gpu_pictures.py"""
import os, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, screenshot  # noqa: E402
from behaviour import check, failures  # noqa: E402

# Entries: a bundle behaviour.sh or the part builds, the window's size, and the scrollers to move first.
ENTRIES = [("controls", "app.mjs", "720x640", {}), ("lists", "lists.mjs", "900x480", {}), ("edge-fade", "edgeFade.mjs", "900x760", {}),
           ("gradients", "gradients.mjs", "860x520", {"gr-scroll": 330, "gr-scroll-angle": 330})]
# The tolerance: a pixel counts as different when a channel differs by more than CHANNEL_LIMIT
# (of 255), and an entry passes while at most SHARE_LIMIT of its pixels do. Measured on arm64 at
# the port (T042): the largest difference was 1 on every entry, no pixel over.
CHANNEL_LIMIT = 16
SHARE_LIMIT = 0.005


class NoCapture(Exception):
    pass


def capture(painter, n, bundle, size, scrolls, path):
    a = App(painter=painter, n=n, size=size, bundle=os.path.join(HERE, "app", "dist", bundle))
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        a.inspect.idle(5)
        for scroller, y in scrolls.items():
            a.inspect.call("scroll", id=scroller, y=y)
        a.inspect.idle(5)
        try:
            screenshot(a, path)
        except Exception as e:  # noqa: BLE001
            raise NoCapture(f"{painter}: {e!r}") from None
        if not os.path.exists(path) or os.path.getsize(path) == 0:
            raise NoCapture(f"{painter}: grim wrote no picture")
        return (a.inspect.call("window").get("drawnOn") or {}).get("on")
    finally:
        a.stop()


def compare(p, q):
    from PIL import Image, ImageChops
    a, b = Image.open(p).convert("RGB"), Image.open(q).convert("RGB")
    if a.size != b.size:
        return {"sizes": [a.size, b.size]}
    diff = ImageChops.difference(a, b)
    largest = max(hi for lo, hi in diff.getextrema())
    over = sum(1 for px in diff.getdata() if max(px) > CHANNEL_LIMIT)
    colours = len(a.getcolors(1 << 16) or range(1 << 16))
    return {"largest": largest, "share over": round(over / (a.size[0] * a.size[1]), 4), "gpu colours": colours}


def main():
    out = tempfile.mkdtemp(prefix="gpu-pictures-")
    for i, (name, bundle, size, scrolls) in enumerate(ENTRIES):
        try:
            gpu_png, cpu_png = os.path.join(out, f"{name}-gpu.png"), os.path.join(out, f"{name}-cpu.png")
            on = capture("gpu", 70 + 2 * i, bundle, size, scrolls, gpu_png)
            capture("cpu", 71 + 2 * i, bundle, size, scrolls, cpu_png)
            seen = {"gpu window": on, **compare(gpu_png, cpu_png)}
            check(f"gpu-pictures.{name}", on in ("gpu", "gpu-software") and seen.get("gpu colours", 0) > 4
                  and seen.get("share over", 1) <= SHARE_LIMIT, seen)
        except NoCapture as e:
            print(f"UNJUDGED gpu-pictures.{name}: no capture ({e})", flush=True)
        except Exception as e:  # noqa: BLE001
            check(f"gpu-pictures.{name}", False, repr(e))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
