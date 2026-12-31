#!/usr/bin/env python3
"""Settings' pages open at their top (T372; owner, 2026-12-31: "When I open settings pages they
scroll the content to the bottom"). In a real window of a session the caller has started
(tests/lib/session.sh), the sidebar is pressed area by area, long pages and short, and each page's
content is read where it stands in its scroller:

    python3 apps/prototypes/test/settings_pages.py <bundle> [<bundle opened scrolled> ...]

The second kind of bundle opens its first page scrolled (`initialScroll`, as a canvas entry does):
only that page may stand scrolled."""
import os
import sys
import time

KIT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, pointer, screenshot  # noqa: E402
from driving import click  # noqa: E402

FOLDER = os.path.join(KIT, "apps", "prototypes", "settings")
OUT = os.environ.get("KIT_JOB_FILES", "/tmp")
# The content panel's top edge in the window.
PANE = 44
AREAS = ["battery", "network", "look", "storage", "privacy", "battery", "you", "access", "agents", "screen"]


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def stands(a):
    """The top of what the page holds, in the window: the highest of its nodes. At its top it is under
    the window's header (PANE points down); a scrolled page has nodes above that."""
    ys = [n["bounds"][1] for n in walk(a.tree())
          if n.get("id", "").startswith(("settings-page", "settings-agent-", "settings-app-", "settings-result"))]
    return round(min(ys)) if ys else None


def run(bundle, is_opened_scrolled):
    a = App(bundle=os.path.abspath(bundle), size="980x640", n=0, cwd=FOLDER)
    failed = []
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.8)
        print("FIRST", stands(a))
        if (stands(a) or PANE) < PANE and not is_opened_scrolled:
            failed.append("the first page")
        ids = [n["id"] for n in walk(a.tree()) if n.get("id", "").startswith("settings-area-")]
        for k, area in enumerate(AREAS):
            item = "settings-area-%s" % area
            if item not in ids:
                print("NOT IN THE SIDEBAR", area, ids)
                continue
            click(a, item)
            time.sleep(0.8)
            at = stands(a)
            print("OPENED", area, "stands at", at)
            screenshot(a, os.path.join(OUT, "%s-%02d-%s.png" % (os.path.basename(bundle)[:-4], k, area)))
            # Pressing the area that is shown already changes nothing: the first page stays as it was opened.
            if at is None or (at < PANE and not (is_opened_scrolled and k == 0)):
                failed.append("%s (%s)" % (area, at))
            # Leave it scrolled to its end, so that a place kept for the next page would show.
            pointer("move", 600, 380)
            pointer("scroll", 4000)
            time.sleep(1.2)
    finally:
        a.stop()
    return failed


failed = []
for i, bundle in enumerate(sys.argv[1:]):
    print("== ", os.path.basename(bundle))
    failed += ["%s: %s" % (os.path.basename(bundle), f) for f in run(bundle, i > 0)]
print("FAIL pages.open-at-top: " + "; ".join(failed) if failed else "PASS pages.open-at-top")
sys.exit(1 if failed else 0)
