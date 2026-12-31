#!/usr/bin/env python3
"""The lock screen's settled design (lock-screen/lockScreen.tsx, T310), with real pointer and
keyboard input in a headless session, read back through our inspect interface:

- layout D: one person at the bottom, everyone and the controls at the top right (lock_bar);
- where the prompt stands on a display too low for it (lock_low);
- the clock's roll over the gold, frame by frame (lock_roll);
- signing in and locking again in the canvas's live entry (lock_move): the desktop comes and goes,
  the password field has the keyboard while the flakes still glide, it keeps its dots until the
  answer is there, and it is empty after a lock;
- what a screen reader is told of the password field as it is typed in, over AT-SPI (lock_told).

Candidate A's keyboard flow is with the other prototypes (test/behaviour.py, lock_checks). There
is no GPU here, so the gold is its plain form: what the scene draws, and how the moves look, is
not checked.

    python3 apps/prototypes/test/lock_screen.py     # in the session, its apps built (the part
                                                    # packages/components/test/parts/470-lock-screen.sh)

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, subprocess, sys, tempfile, time

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, typed, click, wait_for  # noqa: E402
from reading import node, walk, focused, bounds  # noqa: E402

# How long the flakes glide after locking, in seconds (the entry's settled value): the field has
# the keyboard well before that.
FLAKES = 3.0


def lock_bar_checks(a):
    """The lock screen's layout D (lock-screen/lockScreen.tsx, T232) as the owner settled it (T310),
    with eight people: the chosen person alone in the middle, no row of people; at the top right,
    the people's pictures and one bar named "System" beside them, which holds the battery, the
    Wi-Fi menu and the other menus, and nothing at the bottom; everyone is a button named by the
    person, in order, the chosen one selected, four shown and a "+n" menu for the other four, which
    lists them and chooses; "Signed in" under the field for a person with a session; the time and
    the date as one group; Left and Right in the field go through everyone, a press on a picture
    makes that person the one in the middle, and Escape goes back to the first person."""
    def named():
        return node(a, "lock-field").get("label")

    def wait_label(want, tries=16):
        for _ in range(tries):
            if named() == want:
                return True
            time.sleep(0.15)
        return False

    def people():
        g = node(a, "lock-others")
        return [(x.get("id"), x.get("label"), "selected" in (x.get("states") or [])) for x in walk(g)[1:] if x.get("role") == "button"] if g else None

    def chosen():
        return [i for i, _, sel in (people() or []) if sel]

    for _ in range(14):
        if "lock-field" in focused(a):
            break
        time.sleep(0.15)
    check("lock-bar.field-named", wait_label("Password for Ada Brennan"), named())
    bar = node(a, "lock-controls")
    inside = [x.get("id") for x in walk(bar)] if bar else []
    labels = [x.get("label") for x in walk(bar)] if bar else []
    check("lock-bar.one-bar", bool(bar) and bar.get("role") == "toolbar" and bar.get("label") == "System"
          and all(i in inside for i in ("lock-wifi", "lock-accessibility", "lock-layout", "lock-power")) and "Battery: 82%" in labels
          and not node(a, "lock-status") and not node(a, "lock-users"),
          [bar and bar.get("role"), bar and bar.get("label"), inside, labels, bool(node(a, "lock-status")), bool(node(a, "lock-users"))])
    check("lock-bar.wifi-named", (node(a, "lock-wifi") or {}).get("label") == "Wi-Fi: Home", node(a, "lock-wifi"))
    # The bar at the top right, clear of the screen's rounded corners; the pictures beside it, to
    # its left, on its middle.
    b = bounds(a, "lock-controls") or [0, 0, 0, 0]
    g = bounds(a, "lock-others") or [0, 0, 0, 0]
    check("lock-bar.top-right", 16 < b[1] < 60 and 1380 < b[0] + b[2] < 1440 - 16, b)
    check("lock-bar.people-beside", g[2] > 0 and g[0] + g[2] <= b[0] and b[0] - (g[0] + g[2]) < 16 and abs((g[1] + g[3] / 2) - (b[1] + b[3] / 2)) < 1, [g, b])
    grp = node(a, "lock-others")
    check("lock-bar.people-group", bool(grp) and grp.get("role") == "group" and grp.get("label") == "People", [grp and grp.get("role"), grp and grp.get("label")])
    want = [("lock-other-ada", "Ada Brennan, signed in", True), ("lock-other-tomas", "Tomás Ruiz", False),
            ("lock-other-mei", "Mei Tanaka, signed in", False), ("lock-other-olu", "Olu Adeyemi", False),
            ("lock-others-more", "4 more people", False)]
    check("lock-bar.people-named", people() == want, people())
    # The settled design's places: "Signed in" under the field, and the time and date as one group.
    m = node(a, "lock-message")
    check("lock-bar.signed-in-under-field", m.get("label") == "Signed in", m)
    # The person and the field at the bottom (T1618): the line under the field ends a tenth of the
    # height above the lower edge, 90 of 900.
    low = bounds(a, "lock-message") or [0, 0, 0, 0]
    check("lock-bar.prompt-at-bottom", abs(low[1] + low[3] - 810) < 1, low)
    check("lock-bar.clock-named", (node(a, "lock-clock") or {}).get("label") == "10:24, Tuesday, March 3", node(a, "lock-clock"))
    # Right chooses the next person: Tomás is in the middle and selected in the bar.
    click(a, "lock-field")
    key("Right")
    check("lock-bar.arrow-chooses", wait_label("Password for Tomás Ruiz") and "lock-field" in focused(a)
          and wait_for(lambda: chosen() == ["lock-other-tomas"]), [named(), focused(a), people()])
    # A press on a picture makes that person the one in the middle.
    click(a, "lock-other-mei")
    check("lock-bar.press-chooses", wait_label("Password for Mei Tanaka") and wait_for(lambda: chosen() == ["lock-other-mei"]), [named(), people()])
    # The "+n" menu lists the other four by name and chooses: the one chosen takes the fourth place.
    click(a, "lock-others-more")
    menu = wait_for(lambda: node(a, "lock-others-more-menu"))
    items = [x.get("label") for x in walk(menu) if x.get("role") == "menuitem"] if menu else []
    check("lock-bar.more-lists", items == ["Inès Laurent", "Sam Novak", "Priya Raman", "Jonas Berg"], items)
    click(a, "lock-others-more-menu-5")
    check("lock-bar.more-chooses", wait_label("Password for Sam Novak") and wait_for(lambda: chosen() == ["lock-other-sam"])
          and [i for i, _, _ in people() or []] == ["lock-other-ada", "lock-other-tomas", "lock-other-mei", "lock-other-sam", "lock-others-more"], [named(), people()])
    # Escape with the field empty goes back to the first person.
    click(a, "lock-field")
    key("Escape")
    check("lock-bar.escape-first", wait_label("Password for Ada Brennan"), named())


def lock_bar():
    a = App(bundle=os.path.join(HERE, "app", "dist", "lockBar.mjs"), size="1440x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        lock_bar_checks(a)
    finally:
        a.stop()


def lock_low():
    """A display too low for the time and the prompt one under the other (T1618): 380 points. The
    prompt stays on the screen, the line under the field ending at its lower edge."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "lockBar.mjs"), size="1440x900", env={"LOCK_H": "380"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        low = bounds(a, "lock-message") or [0, 0, 0, 0]
        check("lock-low.prompt-on-screen", abs(low[1] + low[3] - 380) < 1, low)
    finally:
        a.stop()


def lock_told():
    """A person who hears the lock screen hears each key they type (T996): the field that has the
    keyboard is the password field of the person in the middle, it tells one dot for each letter, and
    the letters are in nothing the app says."""
    from atspi import Client
    assistive = lambda state: subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", state], check=state == "on", capture_output=True, timeout=10)
    assistive("on")
    try:
        a = App(bundle=os.path.join(HERE, "app", "dist", "lockBar.mjs"), size="1440x900")
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            client = Client(a.p.pid)
            field = wait_for(lambda: client.find("Password for Ada Brennan", 40))
            with client.events() as said:
                click(a, "lock-field")
                typed("letmein")
            told = client.details(field) if field else None
            came = [m[1] for m in (re.search(r"TextChanged \('insert', \d+, \d+, <'([^']*)'>", l) for l in said.lines) if m]
            tree = "\n".join(client.tree(details=True))
            letters = [l for l in [*said.lines, *tree.split("\n")] if re.search("letmein|<'[a-z]'>", l)]
            check("lock-told.dots", told is not None and ' text="' + "\\u2022" * 7 + '"' in told and "".join(came) == "\u2022" * 7, {"field": told, "came": came})
            check("lock-told.no-letters", "\\u2022" in tree and not letters, letters[:3])
        finally:
            a.stop()
    finally:
        assistive("off")


def lock_roll_checks(a):
    """The lock screen's clock over the gold, its time lit by the scene (T310): the scene draws the
    time from a mask of the time's box (docs/scenes.md, "A scene around text"), so a digit drawn
    outside that box would be cut there. The box reaches a line above and below the time for that.
    Recorded frame by frame through a change of minute that rolls two digits (10:29 to 10:30):
    every digit drawn (at more than 5%) is inside the time's box in that frame; the
    roll is seen (a digit away from its line in some frame); the clock says 10:30 after. The digit's
    box is judged, not its blur: the scene's mask carries no blur (docs/scenes.md), and the last
    digit's box meets the time's at its right edge by design. Here, with
    no GPU, the interface draws the time; the boxes are the same with a GPU, where the scene draws
    it (the owner judged the roll there, on their screen)."""
    digit = re.compile(r"^lock-time-number-.+")
    a.inspect.call("lists", record=True)
    a.inspect.present()
    a.inspect.act("lock-roll-next", "press")
    time.sleep(1.2)
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False) or {}
    frames = [f.get("nodes") or {} for f in run.get("drawn") or []]
    outside, tops, judged = [], [], 0
    for n, nodes in enumerate(frames):
        box = (nodes.get("lock-time") or {}).get("rect")
        if not box:
            continue
        for k, v in nodes.items():
            r = v.get("rect")
            if not digit.match(k) or not r or v.get("opacity", 1) <= 0.05:
                continue
            judged += 1
            if r[0] < box[0] - 0.5 or r[1] < box[1] - 0.5 or r[0] + r[2] > box[0] + box[2] + 0.5 or r[1] + r[3] > box[1] + box[3] + 0.5:
                outside.append({"frame": n, "digit": k, "rect": [round(x, 1) for x in r], "box": [round(x, 1) for x in box]})
            tops.append(round(r[1] - box[1], 1))
    check("lock-roll.digits-inside-the-box", judged > 0 and not outside, {"frames": len(frames), "digits judged": judged, "outside": outside[:6]})
    # The roll: a digit away from the line the others rest on, in some frame.
    line = max(set(tops), key=tops.count) if tops else None
    check("lock-roll.rolled", line is not None and any(abs(t - line) > 2 for t in tops), {"frames": len(frames), "line": line, "tops": sorted(set(tops))[:12]})
    check("lock-roll.after", wait_for(lambda: (node(a, "lock-clock") or {}).get("label") == "10:30, Tuesday, March 3"), node(a, "lock-clock"))


def lock_roll():
    a = App(bundle=os.path.join(HERE, "app", "dist", "lockRoll.mjs"), size="1440x900", env={"KIT_WATCH_DRAWN": "lock-time,lock-time-number*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        lock_roll_checks(a)
    finally:
        a.stop()


def lock_move_checks(a):
    """Signing in and locking again, in the live entry over the gold (T310). The field keeps its dots
    until the answer is there, and a refusal empties it. Signing in: the desktop comes and the lock
    screen's field is gone. Locking: the password field is empty and has the keyboard before the
    flakes' glide ends (the owner: "It should be as soon as the UI animation is done, not the full
    animation."), the desktop is gone, and what is typed at once signs in again; locked at once,
    while the sign-in still moves, the field has the keyboard and is empty too. Then the same over
    the person's own wallpaper, where the desktop leaves another way."""
    def until(pred, limit):
        # Seconds until `pred` holds, or None after `limit`.
        start = time.monotonic()
        while time.monotonic() - start < limit:
            if pred():
                return round(time.monotonic() - start, 2)
            time.sleep(0.05)
        return None

    def desktop():
        # The desktop's dock: the desktop's own box has no role, so it is never in the tree.
        return bool(node(a, "lock-desktop-dock"))

    def message():
        return (node(a, "lock-message") or {}).get("label")

    def drawn():
        # What the field draws where its first letters are, clear of the caret in an empty field and
        # after seven dots. The tree does not say what a secret field holds, so it is looked at.
        x, y, _, _ = bounds(a, "lock-field")
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "field.png")
            a.inspect.call("snapshot", path=f, rect=[x + 16, y + 6, 44, 16])
            return Image.open(f).convert("RGB")

    def apart(p, q):
        # The share of the pixels that differ plainly, in percent.
        far = [max(abs(m - n) for m, n in zip(i, j)) > 40 for i, j in zip(p.getdata(), q.getdata())]
        return round(100 * sum(far) / len(far), 1) if p.size == q.size else 100.0

    def sign_in():
        typed("letmein")
        key("Return")
        return until(lambda: desktop() and not node(a, "lock-field"), 8)

    def lock():
        a.inspect.act("lock-sign-out", "press")
        return until(lambda: "lock-field" in focused(a), 8)

    until(lambda: node(a, "lock-field"), 8)
    click(a, "lock-field")
    check("lock-move.starts-locked", "lock-field" in focused(a) and not desktop(), focused(a))
    empty = drawn()
    # A password refused, so that nothing leaves. The answer takes 0.7 s: a picture that came after
    # it is taken again (five refusals would close the field).
    for _ in range(3):
        typed("nothing")
        dots = drawn()
        key("Return")
        until(lambda: message() == "Checking\u2026", 2)
        checking, during = drawn(), message() == "Checking\u2026"
        until(lambda: message() == "Incorrect password. Try again.", 4)
        if during:
            break
    seen = {"seen while checking": during, "typed against empty, %": apart(dots, empty), "checking against typed, %": apart(checking, dots)}
    check("lock-move.dots-until-the-answer", during and apart(dots, empty) > 5 and apart(checking, dots) < 2, seen)
    refused = drawn()
    check("lock-move.refusal-empties", message() == "Incorrect password. Try again." and apart(refused, empty) < 2, [message(), apart(refused, empty)])
    for name in ("gold", "own-wallpaper"):
        if name == "own-wallpaper":
            a.inspect.act("lock-background-choice", "press")
            until(lambda: node(a, "lock-background-choice-list-own"), 4)
            a.inspect.act("lock-background-choice-list-own", "press")
            shown = lambda: [x.get("label") for x in walk(node(a, "lock-background-choice"))[1:]]
            until(lambda: "Their wallpaper" in shown(), 4)
            check("lock-move.own-wallpaper.chosen", "Their wallpaper" in shown(), shown())
            time.sleep(0.8)
            click(a, "lock-field")
        took = sign_in()
        check(f"lock-move.{name}.signs-in", took is not None, {"seconds": took, "desktop": desktop(), "field": bool(node(a, "lock-field"))})
        if took is None:
            return
        # The sign-in's move over (1 s), locked from the desktop at rest.
        time.sleep(1.5)
        took = lock()
        check(f"lock-move.{name}.field-focused-while-the-flakes-glide", took is not None and took < FLAKES, {"seconds": took, "focused": focused(a)})
        gone = until(lambda: not desktop(), 4)
        check(f"lock-move.{name}.desktop-gone", gone is not None, gone)
        # The interface in place (1.2 s), the flakes still gliding.
        time.sleep(1.2)
        check(f"lock-move.{name}.focus-stays", "lock-field" in focused(a), focused(a))
        kept = apart(drawn(), empty)
        check(f"lock-move.{name}.field-empty-after-the-lock", kept < 2, {"against empty, %": kept})
        # The end of this sign-in is held (test/app/lockMove.tsx), so that the lock comes before it on
        # a slow machine too.
        a.inspect.act("test-hold", "press")
        took = sign_in()
        # Seen once (T2600): the dots were there and Return did nothing. A second one tells a lost Return from lost letters.
        again = None if took is not None else {"focused": focused(a), "message": message(), "typed against empty, %": apart(drawn(), empty) if node(a, "lock-field") else None}
        if again:
            key("Return")
            again["message after a second Return"] = until(lambda: message() != again["message"], 4) and message()
        check(f"lock-move.{name}.signs-in-again", took is not None, {"seconds": took, "refused": again})
        if took is None:
            return
        held = lambda: (node(a, "test-hold") or {}).get("label")
        until(lambda: held() == "Sign-In Held", 4)
        check(f"lock-move.{name}.locked-during-the-sign-in", held() == "Sign-In Held", held())
        took = lock()
        until(lambda: not desktop(), 4)
        # In place: the keyboard is still there, and nothing of the password that has just signed
        # in, not even its dots.
        time.sleep(1.2)
        check(f"lock-move.{name}.field-focused-when-locked-at-once", took is not None and took < FLAKES and "lock-field" in focused(a), {"seconds": took, "focused": focused(a)})
        kept = apart(drawn(), empty)
        check(f"lock-move.{name}.field-empty-when-locked-at-once", kept < 2, {"against empty, %": kept})


def lock_move():
    a = App(bundle=os.path.join(HERE, "app", "dist", "lockMove.mjs"), size="1904x1000")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        lock_move_checks(a)
    finally:
        a.stop()


def main():
    lock_bar()
    lock_low()
    lock_told()
    lock_roll()
    lock_move()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
