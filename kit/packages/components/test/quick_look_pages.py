#!/usr/bin/env python3
"""The pages of a PDF in Quick Look, over a list that keeps the keyboard, by real keys and a real
pointer (T102, T2816; test/app/quickLookPages.tsx):

  - every page is as wide as the panel, a wide one as low as its own shape, 8 points between two;
  - Page Down and Page Up turn a page and the title bar names it, while the list has the keyboard and
    keeps its selection;
  - a damaged page and a document that needs a password say so;
  - the button shows the thumbnails beside the pages, the panel wider by them; the page in view is
    marked, and a press on a thumbnail shows its page;
  - the choice is told to the app and taken from it: it holds for the next showing and the next PDF.

Stills go to $KIT_JOB_FILES where that is set. Linux, in the headless session (tests/lib/session.sh).
  python3 quick_look_pages.py"""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import bounds, focused, out  # noqa: E402

GAP, STRIP = 8, 104


def there(a, id):
    return find(a.tree(), id) is not None


def says(a, words):
    def inside(n):
        return n.get("label") == words or n.get("text") == words or any(inside(c) for c in n.get("children", []))
    return inside(a.tree())


def named(a):
    n = find(a.tree(), "ql-size") or {}
    return (n.get("label") or n.get("text") or "").replace("\u2066", "").replace("\u2069", "").replace("\u2068", "")


def page(a, n):
    return bounds(a, f"ql-page-{n}")


def at_top(a, n):
    """Page `n` starts where the column's view does."""
    return wait_for(lambda: there(a, f"ql-page-{n}") and abs(page(a, n)[1] - bounds(a, "ql-pages")[1]) <= 1 and named(a) == f"Page {n} of 12", 20)


def marked(a):
    return [p for p in range(1, 13) if "selected" in ((find(a.tree(), f"ql-thumbnail-{p}") or {}).get("states") or [])]


def still(a, name):
    folder = os.environ.get("KIT_JOB_FILES")
    if folder:
        time.sleep(0.4)
        a.inspect.call("snapshot", path=os.path.join(folder, f"quick-look-pages-{name}.png"))


def keeps(a, name, row="f0"):
    check(f"quick-look-pages.the list keeps the keyboard and its row, {name}", focused(a) == ["files"] and out(a, "selected") == row, (focused(a), out(a, "selected")))


def run(a):
    key("space")
    opened = wait_for(lambda: there(a, "ql-page-1") and named(a) == "Page 1 of 12", 20)
    check("quick-look-pages.it opens at the first page", bool(opened), named(a))
    check("quick-look-pages.the pages fill the panel's width", abs(page(a, 1)[2] - bounds(a, "ql")[2]) <= 1, (page(a, 1), bounds(a, "ql")))
    still(a, "first")

    for n in (2, 3):
        key("Next")
        check(f"quick-look-pages.Page Down shows page {n}", at_top(a, n), (named(a), page(a, n), bounds(a, "ql-pages")))
    wide_first = wait_for(lambda: there(a, "ql-page-4") and page(a, 4)[3] < page(a, 4)[2], 20)
    three, four, five = page(a, 3), page(a, 4), page(a, 5)
    check("quick-look-pages.a wide page is as wide as the others and as high as its own shape",
          bool(wide_first) and abs(four[2] - three[2]) <= 1 and abs(four[3] - four[2] * 600 / 800) <= 1 and abs(three[3] - three[2] * 800 / 600) <= 1, (three, four))
    check("quick-look-pages.8 points between two pages",
          abs(four[1] - three[1] - three[3] - GAP) <= 1 and abs(five[1] - four[1] - four[3] - GAP) <= 1, (three, four, five))
    key("Next")
    check("quick-look-pages.Page Down shows the wide page", at_top(a, 4), (named(a), page(a, 4)))
    still(a, "wide")
    key("Prior")
    check("quick-look-pages.Page Up turns back", at_top(a, 3), (named(a), page(a, 3)))
    keeps(a, "after Page Down and Page Up")
    for n in (4, 5, 6, 7):
        key("Next")
        at_top(a, n)
    damaged = wait_for(lambda: says(a, "This page is damaged."), 20)
    check("quick-look-pages.a damaged page says so", bool(damaged), named(a))
    for n in (6, 5, 4, 3, 2, 1):
        key("Prior")
        at_top(a, n)
    check("quick-look-pages.Page Up reaches the first page", at_top(a, 1), named(a))

    panel, width = bounds(a, "ql")[2], page(a, 1)[2]
    check("quick-look-pages.no thumbnails before they are asked for", not there(a, "ql-thumbnails") and out(a, "kept") == "false", out(a, "kept"))
    click(a, "ql-thumbnails-button")
    shown = wait_for(lambda: there(a, "ql-thumbnail-1") and abs(bounds(a, "ql")[2] - panel - STRIP) <= 1, 20)
    check("quick-look-pages.the button shows the thumbnails, the panel wider by them", bool(shown) and out(a, "kept") == "true" and abs(page(a, 1)[2] - width) <= 1,
          (panel, bounds(a, "ql")[2], out(a, "kept")))
    check("quick-look-pages.they stand beside the pages", there(a, "ql-thumbnails") and bounds(a, "ql-thumbnails")[0] + bounds(a, "ql-thumbnails")[2] <= page(a, 1)[0] + 1,
          there(a, "ql-thumbnails") and (bounds(a, "ql-thumbnails"), page(a, 1)))
    check("quick-look-pages.the thumbnail of the page in view is marked", wait_for(lambda: marked(a) == [1], 20), marked(a))
    keeps(a, "after a press on the button")
    key("Next")
    check("quick-look-pages.Page Down with thumbnails moves their mark", at_top(a, 2) and wait_for(lambda: marked(a) == [2], 20), (named(a), marked(a)))
    click(a, "ql-thumbnail-4")
    check("quick-look-pages.a press on a thumbnail shows its page", at_top(a, 4) and wait_for(lambda: marked(a) == [4], 20), (named(a), marked(a)))
    heights = [bounds(a, f"ql-thumbnail-{p}")[3] for p in (3, 4)]
    check("quick-look-pages.a wide page's thumbnail is lower", heights[1] < heights[0], heights)
    keeps(a, "after a press on a thumbnail")
    still(a, "thumbnails")

    key("Escape")
    wait_for(lambda: not there(a, "ql"))
    key("space")
    again = wait_for(lambda: there(a, "ql-thumbnail-1") and named(a) == "Page 1 of 12", 20)
    check("quick-look-pages.the choice holds for the next showing", bool(again), (out(a, "kept"), named(a)))
    key("Down")
    other = wait_for(lambda: out(a, "selected") == "f1" and there(a, "ql-thumbnail-1") and says(a, "Travel notes.pdf"), 20)
    check("quick-look-pages.and for the next PDF, at its first page", bool(other) and named(a) == "Page 1 of 12", (out(a, "selected"), named(a)))
    click(a, "ql-thumbnails-button")
    hidden = wait_for(lambda: not there(a, "ql-thumbnails") and out(a, "kept") == "false", 20)
    check("quick-look-pages.the button hides them", bool(hidden), out(a, "kept"))
    key("Escape")
    wait_for(lambda: not there(a, "ql"))
    key("space")
    back = wait_for(lambda: there(a, "ql-page-1"), 20)
    check("quick-look-pages.hidden holds too", bool(back) and not there(a, "ql-thumbnails"), out(a, "kept"))
    key("Down")
    locked = wait_for(lambda: says(a, "This PDF needs a password."), 20)
    check("quick-look-pages.a PDF that needs a password says so", bool(locked) and not there(a, "ql-page-1") and not there(a, "ql-thumbnails-button"), named(a))
    keeps(a, "at the end", "f2")


def main():
    work = tempfile.mkdtemp(prefix="kit-quick-look-pages-")
    a = App(bundle=os.path.join(HERE, "app", "dist", "quick_look_pages.mjs"), size="800x760", env={"QL_DIR": work})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        run(a)
    finally:
        a.stop()
        shutil.rmtree(work, ignore_errors=True)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
