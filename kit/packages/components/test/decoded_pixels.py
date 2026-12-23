#!/usr/bin/env python3
"""Image elements that draw decoded pixels, and what those pixels cost (T642; docs/images.md,
"Decoded pixels"), in test/app/decodedPixels.tsx.

- a picture of 40 by 20 (its left half red, its right half blue) in boxes of 140 by 140: whole and
  letterboxed (contain), cropped from the left (cover, left), at its own size in the bottom right
  corner (none), stretched (fill); onLoad gives its size; inspect says `shown`;
- the array it was made of is written over: nothing changes;
- released while it shows: still drawn; the app renders again: the box alone, `notFound` to onError
  once, one line in the log, and the app goes on;
- a page of 2000 by 3000 (24 MB): once the app's array is let go, the process has grown by at most
  PAGE_COPIES of it, and by next to nothing once it is taken away;
- 200 pictures of 4 MiB (800 MiB, three times the most a process may hold) made and dropped with no
  release: none is refused, which needs the engine to collect them as they come; then none is held
  and the memory is back.

    python3 packages/components/test/decoded_pixels.py [cpu|gpu]
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures, node, out, wait_for  # noqa: E402
from images import near, read_ppm, screenshot_ppm  # noqa: E402
from kitapp import App, RUN  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "decodedPixels.mjs")
RED, BLUE, GRAY = (224, 48, 48), (48, 80, 224), (216, 216, 216)
PAGE = 24_000_000
MIB = 1 << 20
# The most copies of a page's pixels the process keeps while it shows one, the painter's included.
PAGE_COPIES = 2.6
# What may stay after pictures are gone: the allocator's and the engine's own room.
LEFT = 24 * MIB


def private(a):
    """The process's own memory, after a collection and with the allocator's free pages returned."""
    for _ in range(3):
        a.inspect.act("do-collect")
        time.sleep(0.4)
    a.inspect.call("memory", trim=True)
    time.sleep(0.3)
    for line in open(f"/proc/{a.p.pid}/smaps_rollup"):
        if line.startswith("Private_Dirty:"):
            return int(line.split()[1]) * 1024


def held(a):
    return a.inspect.call("memory")["pixels"]


def main():
    painter = sys.argv[1] if len(sys.argv) > 1 else "cpu"
    if not os.path.exists(BUNDLE):
        check("decoded-pixels.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="700x520", n=0, painter=painter, cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)

        def screen():
            path = os.path.join(RUN, "decoded-pixels.ppm")
            screenshot_ppm(a, path)
            w, _, px = read_ppm(path)

            def at(id, x, y):
                b = node(a, id)["bounds"]
                i = (int(b[1] + y) * w + int(b[0] + x)) * 3
                return tuple(px[i:i + 3])
            return at

        def judge(name, id, *points):
            at = screen()
            seen = [at(id, x, y) for x, y, _ in points]
            check(f"decoded-pixels.{name}", all(near(c, p[2]) for c, p in zip(seen, points)), seen)

        judge("contain", "dp-contain", (35, 70, RED), (105, 70, BLUE), (70, 20, GRAY), (70, 120, GRAY))
        judge("cover-from-the-left", "dp-cover", (10, 10, RED), (130, 130, RED))
        judge("own-size-in-the-corner", "dp-none", (110, 130, RED), (130, 130, BLUE), (90, 130, GRAY), (120, 110, GRAY))
        judge("fill", "dp-let-go", (10, 5, RED), (130, 135, BLUE))
        states = {i: node(a, i).get("states") for i in ("dp-contain", "dp-cover", "dp-none", "dp-let-go")}
        check("decoded-pixels.says-shown", all("shown" in (s or []) for s in states.values()), states)
        check("decoded-pixels.onload", out(a, "told") == "contain 40 20", out(a, "told"))

        a.inspect.act("do-scribble")
        a.inspect.idle(5)
        judge("array-written-over", "dp-contain", (35, 70, RED), (105, 70, BLUE))

        a.inspect.act("do-release")
        a.inspect.idle(5)
        judge("released.still-drawn", "dp-let-go", (10, 5, RED), (130, 135, BLUE))
        for _ in range(3):
            a.inspect.act("do-render")
            a.inspect.idle(5)
        judge("released.then-nothing", "dp-let-go", (10, 5, GRAY), (130, 135, GRAY))
        said = [line for line in open(a.err_path, errors="replace") if "after its release()" in line]
        check("decoded-pixels.released.said-once", len(said) == 1 and out(a, "told") == "contain 40 20,let-go notFound" and a.p.poll() is None, {"log": said, "told": out(a, "told")})

        before = private(a)
        a.inspect.act("do-page")
        wait_for(lambda: "shown" in (node(a, "dp-page").get("states") or []))
        a.inspect.present()
        shown, holds = private(a), held(a)
        copies = (shown - before) / PAGE
        check("decoded-pixels.page.copies", holds["bytes"] >= PAGE and copies <= PAGE_COPIES, {"painter": painter, "copies": round(copies, 2), "held": holds})
        a.inspect.act("do-no-page")
        a.inspect.idle(5)
        a.inspect.present()
        left = private(a) - before
        check("decoded-pixels.page.gone", held(a)["bytes"] < PAGE and left <= LEFT, {"left_mib": round(left / MIB, 1), "held": held(a)})

        before, had = private(a), held(a)
        a.inspect.act("do-many")
        most = 0
        for _ in range(600):
            most = max(most, held(a)["bytes"])
            if not (out(a, "many") or "").startswith("0 made"):
                break
            time.sleep(0.05)
        check("decoded-pixels.many.none-refused", out(a, "many") == "200 made, 0 refused", {"many": out(a, "many"), "most_held_mib": round(most / MIB)})
        left = private(a) - before
        check("decoded-pixels.many.gone", held(a) == had and left <= LEFT, {"held": held(a), "had": had, "left_mib": round(left / MIB, 1)})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
