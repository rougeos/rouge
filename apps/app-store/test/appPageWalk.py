"""One walk of the redesigned page of an app (T3124), with the session's own pointer and keys. A trial,
taken out again after it: a picture of every step goes to KIT_JOB_FILES."""
import os
from pathlib import Path
import sys
import time
import traceback

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
from driving import key, typed  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402

OUT = Path(os.environ["KIT_JOB_FILES"])
failures = []


def nodes(value):
    if isinstance(value, dict):
        yield value
        value = list(value.values())
    if isinstance(value, list):
        for child in value:
            yield from nodes(child)


class Walk:
    def __init__(self, tag, n, size="1024x724", installs=""):
        self.tag, self.step = tag, 0
        self.app = App(bundle=str(KIT.parent / "build/app-page-walk/app.mjs"), cwd=APP, size=size, n=n,
                       env={"KIT_LANG": "en", "XDG_CURRENT_DESKTOP": None, "WALK_INSTALLS": installs})
        self.app.wait_first_frame(30)
        self.app.wait_sockets()
        self.app.inspect.idle(5)
        time.sleep(1)

    def all(self):
        return [n for n in nodes(self.app.tree()) if n.get("bounds")]

    def find(self, what):
        """By its id, or by the label of something to press."""
        named = [n for n in self.all() if n.get("id") == what]
        return (named or [n for n in self.all() if n.get("label") == what and n.get("role") in
                ("button", "link", "option", "treeitem", "listitem", "row")] or [None])[0]

    def wait(self, what, seconds=3, gone=False):
        end = time.time() + seconds
        while time.time() < end:
            if bool(self.find(what)) != gone:
                return True
            time.sleep(0.1)
        return False

    def check(self, name, ok, detail=""):
        print(("ok   " if ok else "FAIL ") + f"{self.tag}.{name} {'' if ok else detail}", flush=True)
        if not ok:
            failures.append(name)

    def shot(self, name, settle=0.5):
        time.sleep(settle)
        self.step += 1
        self.app.inspect.snapshot(str(OUT / f"{self.tag}-{self.step:02d}-{name}.png"))

    def at(self, x, y):
        o = window_rect(self.app.p.pid)
        pointer("move", int(o["x"] + x), int(o["y"] + y))

    def reach(self, what):
        """Turns the wheel over the page until it is in sight."""
        o = window_rect(self.app.p.pid)
        for _ in range(40):
            b = self.find(what)["bounds"]
            middle = b[1] + b[3] / 2
            if 60 < middle < o["height"] - 20:
                return b
            self.at(o["width"] * 0.6, o["height"] * 0.7)
            pointer("scroll", 80 if middle > 60 else -80)
            time.sleep(0.25)
        raise RuntimeError(f"{what} did not come into sight: {b}")

    def press(self, what, x=None):
        if not self.wait(what):
            raise RuntimeError(f"no {what}; labels: {[n.get('label') for n in self.all() if n.get('role') == 'button'][:60]}")
        b = self.find(what)["bounds"] if what == "Back" else self.reach(what)
        self.at(b[0] + (b[2] / 2 if x is None else x), b[1] + b[3] / 2)
        pointer("click")
        time.sleep(0.4)

    def focused(self):
        return [(n.get("id"), n.get("role"), n.get("label")) for n in self.all() if "focused" in (n.get("states") or [])]

    def tab_to(self, what, most=40):
        seen = []
        for _ in range(most):
            now = self.focused()
            seen += [label or id for id, _, label in now]
            if any(what in (id, label) for id, _, label in now):
                return seen
            key("tab")
        return None

    def page(self):
        return next((n.get("label") for n in self.all() if n.get("role") == "main"), None)

    def heading_top(self):
        return self.find("app-permissions")["bounds"][1]


def install(w, shots=True):
    top = w.heading_top()
    w.press("app-install")
    w.check("install.waits", w.wait("app-progress"))
    w.check("install.place", w.heading_top() == top, "the page moved")
    time.sleep(3)
    if shots:
        w.shot("downloading", 0)
        w.check("install.place-downloading", w.heading_top() == top, "the page moved")


def wide():
    w = Walk("wide", 80)
    try:
        w.shot("discover")
        card = next(n for n in w.all() if n.get("role") == "button" and "Star Atlas" in (n.get("label") or ""))
        print("NOTE card", card.get("label"), card.get("id"), flush=True)
        w.press(card.get("id") or card["label"])
        w.check("card.opens", w.page() == "Star Atlas", w.page())
        w.shot("page")
        w.press("app-picture-1")
        w.check("picture.opens", w.wait("app-picture-dialog"))
        w.shot("picture")
        w.press("Next picture")
        w.shot("picture-next")
        key("Right"); key("Right"); key("Right")
        w.shot("picture-last")
        key("Left")
        w.shot("picture-left")
        key("Escape")
        w.check("picture.escape", w.wait("app-picture-dialog", gone=True))
        b = w.find("app-pictures")["bounds"]
        w.at(b[0] + b[2] / 2, b[1] + b[3] / 2)
        for _ in range(4):
            pointer("hscroll", 120)
            time.sleep(0.2)
        w.shot("pictures-scrolled")
        w.press("app-permissions-all")
        w.check("details.opens", w.wait("app-permissions-dialog"))
        w.shot("details")
        w.press("Done")
        w.check("details.done", w.wait("app-permissions-dialog", gone=True))
        w.press("app-about-more")
        w.shot("about-more")
        w.press("app-releases-more")
        w.shot("older-versions")
        w.at(600, 500)
        pointer("scroll", 3000)
        w.shot("end")
        w.press("app-releases-more")
        w.press("app-about-more")
        pointer("scroll", -5000)
        time.sleep(0.5)
        top = w.heading_top()
        install(w)
        w.check("install.ends", w.wait("app-open", 15))
        w.check("install.place-installed", w.heading_top() == top, "the page moved")
        w.shot("installed")
        time.sleep(1)
        w.press("app-open")
        w.shot("opening", 0)
        time.sleep(1.5)
        w.press("app-remove")
        w.shot("remove-asks")
        w.press("Cancel")
        w.check("remove.cancel", bool(w.find("app-open")))
        w.press("app-remove")
        w.press("Remove")
        w.shot("removing", 0)
        w.check("remove.ends", w.wait("app-install", 5))
        w.shot("removed")
        w.press("Back")
        w.check("back", w.page() != "Star Atlas", w.page())
        w.shot("back")
        # A search, its result, and the page of an app with little.
        key("ctrl+f")
        typed("spanner")
        w.shot("search")
        card = next(n for n in w.all() if n.get("role") == "button" and "Spanner" in (n.get("label") or ""))
        w.press(card.get("id") or card["label"])
        w.check("search.opens", w.page() == "Spanner", w.page())
        w.shot("little")
        w.press("app-permissions-all")
        w.shot("little-details")
        key("Escape")
        w.press("Back")
        w.check("search.back", w.page() == "Search Results", w.page())
        w.shot("search-back")
    finally:
        w.app.stop()


def search_to(w, text, name):
    key("ctrl+f")
    typed(text)
    time.sleep(0.5)
    card = next(n for n in w.all() if n.get("role") == "button" and name in (n.get("label") or ""))
    w.press(card.get("id") or card["label"])
    w.check(f"{text}.opens", name in (w.page() or ""), w.page())


def others():
    w = Walk("others", 81)
    try:
        search_to(w, "manuscript", "Manuscript")
        w.shot("long-names")
        search_to(w, "margin", "Margin")
        w.shot("update")
        top = w.heading_top()
        notes = w.find("app-releases")["bounds"][1]
        w.press("app-update")
        w.check("update.starts", w.wait("app-progress"))
        w.shot("updating", 2)
        w.check("update.ends", w.wait("app-remove", 15))
        w.check("update.place", w.heading_top() == top, "the page moved")
        w.check("update.order", w.find("app-releases")["bounds"][1] == notes, "the cards changed places")
        w.shot("updated")
    finally:
        w.app.stop()
    w = Walk("keys", 82)
    try:
        search_to(w, "star atlas", "Star Atlas")
        seen = w.tab_to("app-install")
        w.check("reach-install", seen is not None, w.focused())
        print("NOTE tab order to Install:", seen, flush=True)
        w.shot("focus")
        seen = w.tab_to("app-picture-1")
        w.check("reach-picture", seen is not None, w.focused())
        key("space")
        w.check("picture-by-key", w.wait("app-picture-dialog"))
        w.shot("picture")
        key("Return")
        w.check("done-by-return", w.wait("app-picture-dialog", gone=True))
        w.check("focus-returns", any(id == "app-picture-1" for id, _, _ in w.focused()), w.focused())
        seen = w.tab_to("app-permissions-all")
        w.check("reach-details", seen is not None, w.focused())
        print("NOTE tab order on:", seen, flush=True)
        w.shot("details-focus")
        key("ctrl+bracketleft")
        w.check("back-by-key", w.page() == "Search Results", w.page())
    finally:
        w.app.stop()


def fails():
    w = Walk("fail", 83, installs="fail")
    try:
        search_to(w, "star atlas", "Star Atlas")
        top = w.heading_top()
        install(w, False)
        w.check("fails", w.wait("Try Again", 15))
        w.check("fail.place", w.heading_top() == top, "the page moved")
        w.shot("failed")
        time.sleep(1)
        w.press("Try Again")
        w.check("retry.starts", w.wait("app-progress"))
        w.shot("again", 1)
        w.check("retry.ends", w.wait("app-open", 20))
        w.shot("installed")
    finally:
        w.app.stop()
    w = Walk("offline", 84, installs="offline")
    try:
        search_to(w, "star atlas", "Star Atlas")
        w.shot("offline")
        w.press("app-install")
        w.check("offline.nothing-starts", not w.find("app-progress"))
        search_to(w, "margin", "Margin")
        w.shot("offline-update")
    finally:
        w.app.stop()


def small():
    w = Walk("small", 85, "640x360")
    try:
        w.shot("discover")
        card = next(n for n in w.all() if n.get("role") == "button" and "Star Atlas" in (n.get("label") or ""))
        w.press(card.get("id") or card["label"])
        w.check("card.opens", w.page() == "Star Atlas", w.page())
        w.shot("page")
        w.press("app-picture-1")
        w.shot("picture")
        key("Escape")
        install(w)
        w.check("install.ends", w.wait("app-open", 15))
        w.shot("installed")
        w.reach("app-about-more")
        w.shot("about")
        w.reach("app-permissions-all")
        w.shot("cards")
        w.press("app-permissions-all")
        w.shot("details")
        key("Escape")
        w.press("Back")
        w.shot("back")
    finally:
        w.app.stop()


for walk in (wide, others, fails, small):
    try:
        walk()
    except Exception:
        failures.append(walk.__name__)
        print(f"FAIL {walk.__name__} stopped", traceback.format_exc()[-1500:], flush=True)
print(f"{len(failures)} failed", failures, flush=True)
sys.exit(len(failures) > 0)
