#!/usr/bin/env python3
"""The question for a network's password (T2389), opened from the Wi-Fi menu of the bar and of the column,
in the desktop's own shell surfaces under our compositor. The network is chosen by a press on its row and
by the keys. In the bar also from the menu reached by the keys alone, the system menu's key and then Right:
before anything on the bar was pressed, and after (T1790). The question then stays, a letter typed and
Return answer it, and Escape and a press elsewhere close it, with the keyboard back where it was. Without a
window too, as after the first sign in. The Wi-Fi is made up (../desktop/apps/shell/test/app/wifiQuestionStays.tsx): it
joins with whatever was typed, and with nothing typed the question stands. In the bar also with the menu's
loss of the keyboard heard late, as the question is asked for or once it is open (KIT_TEST_LATE_LEAVE, the
checks' build): it does not close for that. The compositor's binary as for the column's check. Linux:

    python3 ../desktop/apps/shell-controls/test/wifi_question_stays.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import column  # noqa: E402 (it sets the paths to the rest)
from column import BAR_HEIGHT, DOWN, ENTER, ESC, RIGHT, SCREEN_WIDTH, WIDTH, Column, ask, ask_ok, check, failures, find_words, wait_for  # noqa: E402

CTRL, LETTER = 29, 30


class Traced(column.Desktop):
    """The desktop with its overlays' trace, and the compositor's judgement of each menu's grab, in its log."""

    def __init__(self, bundle, env=None, compositor_env=None, **more):
        super().__init__(bundle, {**(env or {}), "KIT_OVERLAY_TRACE": "1", **EXTRA},
                         compositor_env={**(compositor_env or {}), "ROUGE_COMPOSITOR_LOG": "info,rouge_compositor::popup_grab=debug"}, **more)


EXTRA = dict(pair.split("=", 1) for pair in os.environ.get("WIFI_QUESTION_ENV", "").split() if pair)
column.Desktop = Traced
column.BUNDLE = os.path.join(column.KIT, "..", "desktop", "apps", "shell", "dist", "wifiQuestionStays.mjs")


class Question:
    """The menu and the question of one place: "bar" or "column"."""

    def __init__(self, c, place, with_window):
        self.c, self.d, self.place, self.with_window = c, c.d, place, with_window
        self.anchor = "menu-bar-wifi" if place == "bar" else "control-center-wifi"
        self.opener = "menu-bar-wifi" if place == "bar" else "control-center-wifi-detail"
        # The bar's surface is at the screen's corner; the column's at its end, under the bar.
        self.origin = (0, 0) if place == "bar" else (SCREEN_WIDTH - WIDTH, BAR_HEIGHT)

    def press(self, node):
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(self.origin[0] + x + w / 2), "y": round(self.origin[1] + y + h / 2)})

    def key(self, code):
        ask_ok(self.d.ctl, {"cmd": "test_key", "code": code})

    def node(self):
        return self.d.node(f"{self.anchor}-password")

    def field_focused(self):
        return "focused" in ((self.d.node(f"{self.anchor}-password-field") or {}).get("states") or [])

    def row(self):
        return find_words(self.d.node(f"{self.opener}-menu") or {}, "Studio")

    def walk(self):
        """The bar's Wi-Fi menu by the keys alone. What went wrong, or None."""
        self.d.key(CTRL, "press")
        self.d.key(ESC)
        self.d.key(CTRL, "release")
        if not wait_for(lambda: self.d.node("menu-bar-system-menu"), 5):
            return "no system menu"
        # With a window in front, the menu under its app's name comes first (T2537).
        if self.with_window:
            self.key(RIGHT)
            if not wait_for(lambda: self.d.node("menu-bar-app-menu-name-menu"), 5):
                return "no app menu at Right"
        self.key(RIGHT)
        return None if wait_for(self.row, 5) else "no menu at Right"

    def choose(self, by):
        """The network chosen in the menu, by a "press" or by the "keys", or by them from the first key on (the
        "walk"). What went wrong, or None."""
        if by == "walk":
            wrong = self.walk()
            # The menu opens on Wi-Fi's own switch.
            for code in (DOWN, ENTER) if not wrong else (ESC,):
                self.key(code)
            return wrong
        opener = wait_for(lambda: self.d.node(self.opener), 5)
        if not opener:
            return "no opener"
        self.press(opener)
        row = wait_for(self.row, 5)
        if not row:
            return "no menu"
        if by == "press":
            self.press(row)
        else:
            # Under Wi-Fi's own switch.
            for code in (DOWN, DOWN, ENTER):
                self.key(code)
        return None

    def stands(self):
        """Whether the question is open and has the keys: Return with nothing typed leaves it, and it says
        what is missing. (One that is refused the keyboard is there too, for some thousandths of a second.)"""
        if not wait_for(lambda: self.node() and self.field_focused(), 5, 0.02):
            return False
        self.key(ENTER)
        return bool(wait_for(lambda: find_words(self.node() or {}, "Enter the password."), 3, 0.05))

    def is_gone(self):
        return bool(wait_for(lambda: self.node() is None, 5, 0.02))

    def is_joined(self):
        """What the item or the tile says once the network is joined."""
        words = "Wi-Fi Studio" if self.place == "bar" else "Wi-Fi, Studio"
        return bool(wait_for(lambda: find_words(self.d.tree(), words), 3, 0.05))

    def seen(self):
        """What a failure is read from."""
        focused = []

        def walk(node):
            if "focused" in (node.get("states") or []):
                focused.append(node.get("id") or node.get("role"))
            for child in node.get("children") or []:
                walk(child)
        walk(self.d.tree())
        lines = [l for l in self.d.text().splitlines() if "overlay-" in l or "popup grab" in l]
        return {"focused": focused, "windows": self.d.focused(), "question": self.node(), "log": [l[28:][-420:] for l in lines[-14:]]}


def judge(name, ok, q, more=None):
    check(name, bool(ok), {**(more or {}), **({} if ok else q.seen())})
    return ok


def run(place, with_window, late=None):
    """`late`: when the menu's loss of the keyboard is heard, "asked" or "open" (KIT_TEST_LATE_LEAVE)."""
    EXTRA.update({"KIT_TEST_LATE_LEAVE": late, "WIFI_QUESTION_LATE": "1"} if late else {})
    c = Column(services=False)
    q = Question(c, place, with_window)
    at = f"wifi-question-stays.{place}{'' if with_window else '.no-window'}{f'.late-{late}' if late else ''}"
    try:
        ready = bool(wait_for(lambda: c.d.node("menu-bar-clock"), 30)) and (not with_window or c.maximized())
        window = c.windows()[0]["id"] if ready and with_window else None
        if ready and place == "column":
            c.press_clock()
            ready = c.is_in()
        check(f"{at}.set-up", ready, {"windows": c.windows()})
        if not ready:
            return
        back = [window] if window is not None and place == "bar" else []
        ways = [("press", "press"), ("keys", "keys")][:1 if late else 2]
        if place == "bar" and not late:
            ways = [("walk", "walk"), *ways, ("walk", "walk-after-a-press")]
        for how, by in ways:
            wrong = q.choose(how)
            if not judge(f"{at}.by-{by}.opens-and-has-the-keys", not wrong and q.stands(), q, {"wrong": wrong}):
                continue
            q.key(LETTER)
            q.key(ENTER)
            judge(f"{at}.by-{by}.a-letter-and-return-answer-it", q.is_joined() and q.is_gone(), q)
            judge(f"{at}.by-{by}.the-keyboard-is-back", wait_for(lambda: c.d.focused() == back, 3), q, {"windows": c.d.focused()})

        if late:
            return
        wrong = q.choose("press")
        if judge(f"{at}.escape.opens", not wrong and q.stands(), q, {"wrong": wrong}):
            q.key(ESC)
            judge(f"{at}.escape.closes-it", q.is_gone() and not (place == "column" and c.d.node("control-center") is None), q)
            judge(f"{at}.escape.the-keyboard-is-back", wait_for(lambda: c.d.focused() == back, 3), q, {"windows": c.d.focused()})
        wrong = q.choose("press")
        if judge(f"{at}.elsewhere.opens", not wrong and q.stands(), q, {"wrong": wrong}):
            ask_ok(c.d.ctl, {"cmd": "test_click", "x": 200, "y": 500})
            judge(f"{at}.elsewhere.closes-it", q.is_gone(), q)
    finally:
        c.stop(f"wifi-question-stays-{place}{'' if with_window else '-no-window'}{f'-late-{late}' if late else ''}")
        for name in ("KIT_TEST_LATE_LEAVE", "WIFI_QUESTION_LATE"):
            EXTRA.pop(name, None)


def main():
    if not os.access(column.COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(column.KIT, "target", "compositor", "required")):
            check("wifi-question-stays.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED wifi-question-stays: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    for place, with_window, late in (("bar", True, None), ("bar", False, None), ("column", True, None), ("bar", True, "asked"), ("bar", True, "open")):
        try:
            run(place, with_window, late)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"wifi-question-stays.{place}.ran-to-its-end", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
