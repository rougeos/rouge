#!/usr/bin/env python3
"""Image elements that draw decoded pixels, and what those pixels cost (T642; docs/images.md,
"Decoded pixels"), in test/app/decodedPixels.tsx.

- a picture of 40 by 20 (its left half red, its right half blue) in boxes of 140 by 140: whole and
  letterboxed (contain), cropped from the left (cover, left), at its own size in the bottom right
  corner (none), stretched (fill); onLoad gives its size; inspect says `shown`;
- a border is drawn over the picture, along its rounded edge, and takes no room from it;
- the array it was made of is written over: nothing changes;
- released while it shows: still drawn; the app renders again: the box alone, `notFound` to onError
  once, and the app goes on (what a development build says is in decodedImage.test.mjs);
- a page of 2000 by 3000 (24 MB): once the app's array is let go, the process has grown by at most
  PAGE_COPIES of it, and by next to nothing once it is taken away;
- 2,000 pictures of 32 by 32: what each takes beyond its 4 KiB, and nothing once they are let go;
- 200 pictures of 4 MiB (800 MiB, three times the most a process may hold) made and dropped with no
  release: none is refused, which needs the engine to collect them as they come; then none is held,
  and what the allocator has in use is back where it was (KEPT). A second 200 leave no more. The
  process itself may have kept the allocator's free room (ROOM).

    python3 packages/components/test/decoded_pixels.py [cpu|gpu]
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import wait_for  # noqa: E402
from reading import node, out  # noqa: E402
from images import near, read_ppm, screenshot_ppm  # noqa: E402
from kitapp import App, RUN  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "decodedPixels.mjs")
RED, BLUE, GRAY = (224, 48, 48), (48, 80, 224), (216, 216, 216)
GREEN, WHITE = (0, 160, 64), (255, 255, 255)
PAGE = 24_000_000
MIB = 1 << 20
# The most copies of a page's pixels the process keeps while it shows one: the core's and the
# painter's (measured 1.8 to 2.05 with each painter).
PAGE_COPIES = 2.3
# What may stay after pictures are gone (measured under 2 MiB).
LEFT = 8 * MIB
# The free top of a thread's arena that glibc keeps for the next allocations: up to twice the
# largest block it has seen freed, 64 MiB at most. malloc_trim does not return it. Whether it keeps
# the room differs from run to run and from one turn to the next: most hosted runs read about 42 MiB
# left, others none, and two of them none after the first turn and 42 after the second. So how much
# the room grows says nothing of a leak.
ROOM = 64 * MIB
# What may be in use after the pictures are gone, by the allocator's own count, which leaves the free
# room out: at most 0.11 MiB over 17 starts of four or five turns. One picture kept each turn, or
# its array alone, which nothing of ours counts, is 4 MiB after the first turn and 8 after the second.
KEPT = 2 * MIB
# What a picture of 32 by 32 may take in use beside its pixels: its objects on both sides.
SMALL_OBJECTS = 1024
# What may be in use after 2,000 of them are gone, by the same count: 0.33 to 0.44 MiB in 60 turns.
# Their pixels are 7.8 MiB, so one kept in ten is seen. The process's own memory is no measure of so
# little: with two pools, as an app is started, it was 0 to 5.4 MiB higher with nothing kept, and with
# the C library's own number 0.4 to 0.7 (20 turns). A pool that is touched may hold a whole huge page.
SMALL_KEPT = 1 * MIB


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


def in_use(a):
    return a.inspect.call("memory")["malloc"]["in_use"]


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
        judge("border-over-it", "dp-edged", (70, 2, GREEN), (2, 70, GREEN), (10, 70, RED), (130, 70, BLUE), (1, 1, WHITE))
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
        check("decoded-pixels.released.told-once", out(a, "told") == "contain 40 20,let-go notFound" and a.p.poll() is None, out(a, "told"))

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

        # In use by the allocator's own count: the process's memory also grows by the holes the
        # app's arrays leave between the pictures.
        before, used, had = private(a), in_use(a), held(a)
        a.inspect.act("do-small")
        grown, each = private(a) - before, (in_use(a) - used) / 2000
        check("decoded-pixels.small.each", held(a)["pictures"] == had["pictures"] + 2000 and 4096 <= each <= 4096 + SMALL_OBJECTS,
              {"in_use_each": round(each), "process_each": round(grown / 2000)})
        a.inspect.act("do-small")
        left = private(a) - before
        kept = in_use(a) - used
        check("decoded-pixels.small.gone", held(a) == had and kept <= SMALL_KEPT and left <= ROOM + LEFT,
              {"held": held(a), "in_use_mib": round(kept / MIB, 2), "left_mib": round(left / MIB, 1)})

        before, used, had, left, kept = private(a), in_use(a), held(a), [], []
        for turn in (1, 2):
            a.inspect.act("do-many")
            most = 0
            for _ in range(600):
                most = max(most, held(a)["bytes"])
                if (out(a, "many") or "").endswith(f"turn {turn}"):
                    break
                time.sleep(0.05)
            check(f"decoded-pixels.many.none-refused.{turn}", out(a, "many") == f"200 made, 0 refused, turn {turn}", {"many": out(a, "many"), "most_held_mib": round(most / MIB)})
            left.append(private(a) - before)
            kept.append(in_use(a) - used)
        check("decoded-pixels.many.gone", held(a) == had and max(kept) <= KEPT and max(left) <= ROOM + LEFT,
              {"held": held(a), "had": had, "left_mib": [round(v / MIB, 1) for v in left], "in_use_mib": [round(v / MIB, 2) for v in kept]})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
