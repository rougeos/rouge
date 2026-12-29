#!/usr/bin/env python3
"""The question for a network's password at the bar's item and the column's tile (T1897), in the desktop's
own shell surfaces under our compositor: with "Show Password" on, a press on the window beside it closes it
(while it is open the keyboard is its own, and leaves it only with it), and after a lock it is closed or back at dots; opened again it starts as dots. The Wi-Fi is made up
(../desktop/apps/shell/test/app/wifiQuestion.tsx). The compositor's binary as for the column's check. Linux:

    python3 ../desktop/apps/shell-controls/test/wifi_question.py [bar] [column]

With no place named, both.
Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import column  # noqa: E402 (it sets the paths to the rest)
from column import BAR_HEIGHT, SCREEN_WIDTH, WIDTH, Column, ask, ask_ok, check, failures, find_words, wait_for  # noqa: E402
from kitapp import find  # noqa: E402
from launcher import A, BACKSPACE, C, CTRL, LOGO, RIGHT, TAB, V  # noqa: E402


class Traced(column.Desktop):
    """The desktop with the overlays' own trace in its log."""

    def __init__(self, bundle, env=None, compositor_env=None, **more):
        super().__init__(bundle, {**(env or {}), "KIT_OVERLAY_TRACE": "1"},
                         compositor_env={**(compositor_env or {}), "ROUGE_COMPOSITOR_LOG": "info,rouge_compositor::popup_grab=debug"}, **more)


column.Desktop = Traced
column.BUNDLE = os.path.join(column.KIT, "..", "desktop", "apps", "shell", "dist", "wifiQuestion.mjs")
# The key's code for a letter.
LETTER = 30


def run(place):
    """`place`: "bar" or "column". The bar's runs with Control, the column's on our desktop with the
    logo key."""
    desktop, held = ("GNOME", CTRL) if place == "bar" else ("Rouge", LOGO)
    c = Column(services=False, compositor_env={"XDG_CURRENT_DESKTOP": desktop})
    c.d.ours["XDG_CURRENT_DESKTOP"] = desktop
    anchor = "menu-bar-wifi" if place == "bar" else "control-center-wifi"
    at = f"wifi-question.{place}"
    # The bar's surface is at the screen's corner; the column's at its end, under the bar.
    dx, dy = (0, 0) if place == "bar" else (SCREEN_WIDTH - WIDTH, BAR_HEIGHT)

    def click(node):
        x, y, w, h = node["bounds"]
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": round(dx + x + w / 2), "y": round(dy + y + h / 2)})

    def switch():
        def walk(node):
            if node.get("role") == "switch" and node.get("label") == "Show Password":
                return node
            return next((found for child in node.get("children") or [] if (found := walk(child))), None)
        question = c.d.node(f"{anchor}-password")
        return walk(question) if question else None

    def is_on():
        return "checked" in ((switch() or {}).get("states") or [])

    def shown():
        """The question, asked for from the menu, with the switch turned on."""
        opener = "menu-bar-wifi" if place == "bar" else "control-center-wifi-detail"
        if not wait_for(lambda: c.d.node(opener), 5):
            return "no opener"
        time.sleep(0.5)
        click(c.d.node(opener))
        row = wait_for(lambda: find_words(c.d.tree(), "Studio"), 5)
        if not row:
            return "no menu"
        time.sleep(0.5)
        click(row)
        if not wait_for(switch, 5):
            return "no question"
        time.sleep(0.5)
        # The keyboard is the question's: a letter typed is in its field.
        c.d.key(LETTER)
        if not wait_for(lambda: find_words(c.d.tree(), "Password for “Typed”"), 3):
            return "the letter did not arrive"
        if is_on():
            return "on before it was pressed"
        click(switch())
        return "shown" if wait_for(is_on, 3) else "the press did not turn it on"

    def copied_in_the_window():
        """"from", typed in the window and copied there."""
        c.d.key(TAB)
        time.sleep(0.3)
        c.d.type("from")
        time.sleep(0.3)
        c.d.hold(held, A)
        c.d.hold(held, C)
        # The app pastes it itself: it has copied, which it must before the keyboard leaves it.
        c.d.key(RIGHT)
        c.d.hold(held, V)
        time.sleep(0.5)

    def field():
        def walk(node):
            if node.get("role") == "textbox":
                return node
            return next((found for child in node.get("children") or [] if (found := walk(child))), None)
        return walk(c.d.node(f"{anchor}-password"))

    def says_typed(is_typed):
        """Whether the question's title comes to say that its field holds something, or nothing: the
        tree says no password's text."""
        name = "Typed" if is_typed else "Studio"
        return bool(wait_for(lambda: find_words(c.d.tree(), f"Password for “{name}”"), 4, 0.1))

    def empties():
        c.d.hold(held, A)
        c.d.key(BACKSPACE)
        return says_typed(False)

    def pastes():
        # The press on the switch took the keyboard off the field.
        click(field())
        if not wait_for(lambda: "focused" in (field().get("states") or []), 3):
            raise RuntimeError("the field did not take the keyboard")
        time.sleep(0.3)
        c.d.key(LETTER)
        emptied = says_typed(True) and empties()
        c.d.hold(held, V)
        got = emptied and says_typed(True)
        check(f"{at}.paste.what-an-app-copied", got, {"emptied": emptied, "question": c.d.node(f"{anchor}-password")})
        # A password that differs from what the app copied, selected and copied: nothing comes of it.
        c.d.key(LETTER)
        c.d.hold(held, A)
        c.d.hold(held, C)
        time.sleep(0.3)

    def app_field():
        return find(c.opened[0].tree(), "sh-field") or {}

    def pastes_what_it_had():
        """The app, its field pressed past its text, pastes what it had copied before the question."""
        x, y, w, h = app_field()["bounds"]
        window_at = c.windows()[0]
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": round(window_at["x"] + x + w / 2), "y": round(window_at["y"] + y + h / 2)})
        time.sleep(0.4)
        before = app_field().get("value")
        c.d.hold(held, V)
        # What it had copied is one "from", of the two in its field; the password was "froma".
        want = "from" * 3
        wait_for(lambda: app_field().get("value") == want, 3)
        got = app_field().get("value")
        check(f"{at}.paste.nothing-copied-out-of-a-password", before == "fromfrom" and got == want, {"before": before, "then": got})

    def seen():
        """What a failure is read from."""
        def walk(node, out):
            if "focused" in (node.get("states") or []):
                out.append(node.get("id") or node.get("role"))
            for child in node.get("children") or []:
                walk(child, out)
            return out
        return {"focused": walk(c.d.tree(), []), "windows": c.d.focused(), "question": c.d.node(f"{anchor}-password"),
                "log": [l[-200:] for l in c.d.text().splitlines() if "overlay-" in l or "popup" in l.lower()][-40:],
                "after": [l[-300:] for l in c.d.text().splitlines()[-25:]],
                "grabs": [l[-500:] for l in c.d.text().splitlines() if "popup grab" in l]}

    def gone_or_dots():
        time.sleep(1)
        return not is_on()

    try:
        ready = bool(wait_for(lambda: c.d.node("menu-bar-clock"), 30)) and c.maximized()
        window = c.windows()[0]["id"] if ready else None
        if ready:
            copied_in_the_window()
        if ready and place == "column":
            c.press_clock()
            ready = c.is_in()
        opened = shown() if ready else "no desktop"
        check(f"{at}.control-shown", opened == "shown", opened if opened == "shown" else (opened, seen() if ready else {}))
        if opened != "shown":
            return
        pastes()
        # A press on the window, well away from the question: what takes the keyboard from a popover.
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": 200, "y": 500})
        closed = bool(wait_for(lambda: c.d.node(f"{anchor}-password") is None, 3))
        has_keyboard = bool(wait_for(lambda: c.d.focused() == [window], 3))
        check(f"{at}.the-keyboard-taken-closes-it", closed and has_keyboard,
              {"closed": closed, "on": is_on(), "focused": c.d.focused(), "window": window})

        if place == "column":
            # The column goes with its question, a moment after it: opened again only once it has.
            gone = c.is_back()
            check(f"{at}.the-column-goes-with-it", gone, {"focused": c.d.focused()} if gone else seen())
            if not gone:
                return
        pastes_what_it_had()
        if place == "column":
            c.press_clock()
            c.is_in()
        opened = shown()
        check(f"{at}.again-starts-as-dots", opened == "shown", opened if opened == "shown" else (opened, seen()))
        if opened != "shown":
            return
        ask_ok(c.d.ctl, {"cmd": "lock"})
        lock = lambda: ask(c.d.ctl, {"cmd": "lock_state"})["lock"]
        locked = wait_for(lambda: lock()["stage"] != "open", 5)
        dots = gone_or_dots()
        check(f"{at}.the-lock-leaves-no-letters", bool(locked) and dots, {"stage": lock()["stage"], "question": c.d.node(f"{anchor}-password") is not None, "on": is_on()})
        ask_ok(c.d.ctl, {"cmd": "unlock"})
        opened_again = wait_for(lambda: lock()["stage"] == "open", 5)
        check(f"{at}.none-after-the-lock", bool(opened_again) and gone_or_dots(), {"stage": lock()["stage"], "on": is_on()})
    finally:
        if failures:
            print(c.d.text()[-3000:], flush=True)
        c.stop(f"wifi-question-{place}")


def main():
    if not os.access(column.COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(column.KIT, "target", "compositor", "required")):
            check("wifi-question.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED wifi-question: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    for place in sys.argv[1:] or ("bar", "column"):
        try:
            run(place)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"wifi-question.{place}.ran-to-its-end", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
