#!/usr/bin/env python3
"""A column of pages of mixed shapes with its thumbnails, by real keys and what a screen reader hears
(T2816; test/app/pages.tsx, src/pagesSample.canvas.tsx):

  - Page Down and Page Up turn a page, and the page in view is named;
  - the sidebar opens midway: the thumbnails have their names, the page in view is the one marked,
    and the column keeps it in view;
  - a press on a thumbnail shows its page;
  - the strip is reached by Tab, and Up, Down, Home and End choose a page;
  - zoomed in, a press on a thumbnail keeps the zoom.

Stills go to $KIT_JOB_FILES where that is set. Linux, in the headless session (tests/lib/session.sh).
  python3 pages.py"""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import bounds, focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "pages.mjs")


def told(a):
    """(page, percent, y) from the bar."""
    n = find(a.tree(), "pages-told") or {}
    words = (n.get("label") or n.get("text") or "").replace(",", "").replace("%", "").split()
    return (int(words[1]), int(words[4]), int(words[5])) if len(words) == 6 else None


def until(a, pred):
    return wait_for(lambda: (t := told(a)) and pred(t) and t, 20) or told(a)


def thumbnail(a, page):
    return find(a.tree(), f"pages-thumbnail-{page}") or {}


def marked(a):
    return [p for p in range(1, 9) if "selected" in (thumbnail(a, p).get("states") or [])]


def still(a, name):
    out = os.environ.get("KIT_JOB_FILES")
    if out:
        time.sleep(0.3)
        a.inspect.call("snapshot", path=os.path.join(out, f"pages-{name}.png"))


def run(a):
    first = until(a, lambda t: t[0] == 1)
    check("pages.it opens at the first page", first and first[0] == 1 and first[2] == 0, first)
    key("Tab")
    key("Next")
    second = until(a, lambda t: t[0] == 2 and t[2] > 0)
    check("pages.Page Down turns to the second page", second and second[0] == 2 and second[2] > 0, second)
    key("Next")
    third = until(a, lambda t: t[2] > second[2])
    check("pages.and on to the third", third and third[0] == 3, third)
    key("Prior")
    back = until(a, lambda t: t[2] < third[2])
    check("pages.Page Up turns back", back and back[2] == second[2] and back[0] == 2, back)
    still(a, "column")

    wide = bounds(a, "pages-stage")[2]
    a.action("pages-sidebar")
    opened = until(a, lambda t: t[1] < first[1])
    narrow = bounds(a, "pages-stage")[2]
    check("pages.the sidebar opens midway and the page in view stays at the top",
          narrow < wide and opened and opened[0] == 2 and abs(opened[2] - back[2]) <= 1, (opened, back, wide, narrow))
    wait_for(lambda: marked(a) == [2], 20)
    names = [thumbnail(a, p).get("label") for p in (1, 2, 3)]
    check("pages.the thumbnails have names", names == ["Page 1", "Page 2", "Page 3"], names)
    check("pages.the thumbnail of the page in view is marked", marked(a) == [2], marked(a))
    strip = find(a.tree(), "pages-thumbnails") or {}
    check("pages.the strip has a name and says where it is",
          strip.get("label") == "Thumbnails" and "Page 2 of 8" in str(strip.get("description")), (strip.get("label"), strip.get("description")))
    heights = [thumbnail(a, p).get("bounds", [0, 0, 0, 0])[3] for p in (1, 2)]
    check("pages.a wide page's thumbnail is lower than a tall one's", heights[0] < heights[1], heights)
    still(a, "sidebar")

    a.action("pages-thumbnail-4")
    fourth = until(a, lambda t: t[0] == 4)
    wait_for(lambda: marked(a) == [4], 20)
    check("pages.a press on a thumbnail shows its page", fourth and fourth[0] == 4 and marked(a) == [4], (fourth, marked(a)))

    for _ in range(8):
        if "pages-thumbnails" in focused(a):
            break
        key("Tab")
    check("pages.Tab reaches the strip", "pages-thumbnails" in focused(a), focused(a))
    for name, k, page in (("Down", "Down", 5), ("Up", "Up", 4), ("End", "End", 8), ("Home", "Home", 1)):
        key(k)
        t = until(a, lambda t: t[0] == page)
        wait_for(lambda: marked(a) == [page], 20)
        check(f"pages.{name} on the strip chooses page {page}", t and t[0] == page and marked(a) == [page], (t, marked(a)))

    a.action("pages-in")
    zoomed = until(a, lambda t: t[1] > opened[1])
    check("pages.zoomed in", zoomed and zoomed[1] > opened[1], (zoomed, opened))
    a.action("pages-thumbnail-3")
    r = until(a, lambda t: t[0] == 3)
    check("pages.zoomed in, a press on a thumbnail keeps the zoom", r and r[0] == 3 and r[1] == zoomed[1], (r, zoomed))
    still(a, "zoomed")


def main():
    work = tempfile.mkdtemp(prefix="pages-")
    a = App(bundle=BUNDLE, size="560x560", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        time.sleep(0.8)
        run(a)
    finally:
        a.stop()
        shutil.rmtree(work, ignore_errors=True)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
