#!/usr/bin/env python3
"""Why a value is refused (`error` of TextInput, PasswordInput and TextArea; src/fieldReason.tsx,
src/useFieldError.ts), in the form of test/app/fieldReason.tsx, with the session's keyboard and pointer.

  - a press on Add gives the keyboard to the first refused field (the app does, with `native.focusFirst`),
    again after the keyboard has moved on; that field has the red border, the red ring and its reason
    under it, and no field moves;
  - a refused field without the keyboard has its red border and nothing else that is red;
  - Tab moves the reason on with the keyboard; typing takes it away, and what is typed goes on in the
    same field with the same caret; the password's and the text area's come and go the same way;
  - an app that takes a reason away, or gives one, while the field has the keyboard is followed;
  - assistive technology reads the reason as the field's description, with the keyboard in it and
    without; it is told a reason that comes while the field has the keyboard, once, and once more at each
    Return that is refused again; it is told nothing as a reason goes.

The reason lets presses through, so it is not in the accessibility tree: where it is drawn is read from
pictures, by its warning sign, which is red.

Linux, in the headless session (tests/lib/session.sh). Not run on macOS.
  python3 field_reason.py [folder for pictures]"""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
import png  # noqa: E402
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, RUN  # noqa: E402
from reading import out, walk  # noqa: E402

FIELDS = ("Name", "Email", "Password", "Notes")
WHY = {"Name": "Enter a name.", "Email": "An address needs an @.", "Password": "Enter the password.", "Notes": "Shorter, please."}
AWAY = 4 + 24 / 2  # from the field's edge to the middle of the reason, and of its sign
PICTURES = sys.argv[1] if len(sys.argv) > 1 else RUN
PLAIN = {"border": False, "ring": None, "inside": False, "reason": None}
REFUSED = {**PLAIN, "border": True}


def fields(a):
    """The form's fields in the inspect tree, by their names. A field's own text is inside it."""
    found = {}
    for n in walk(a.tree()):
        if n.get("label") in FIELDS and n.get("role") not in ("status", "text", None):
            found.setdefault(n["label"], n)
    return found


def places(a):
    return {name: n.get("bounds") for name, n in fields(a).items()}


def keyboard(a):
    """The names of the fields that have the keyboard: one, or none."""
    return [name for name, n in fields(a).items() if "focused" in (n.get("states") or [])]


def is_red(p):
    return p[0] - p[1] > 50 and p[0] - p[2] > 50 and p[1] - p[2] < 40


def looks(a, picture="now"):
    """Each field as it is drawn: `border` red; `ring`, "red", "other" or None; `inside`, something red in
    it; `reason`, how far under it the middle of a warning sign is."""
    a.inspect.idle(5)
    path = os.path.join(PICTURES, f"field-reason-{picture}.png")
    a.inspect.snapshot(path)
    _, _, px = png.read(path)
    seen = {}
    for name, (x, y, w, h) in places(a).items():
        x, y, w, h = round(x), round(y), round(w), round(h)
        # At the field's end, where no reason lies over it.
        end = slice(x + w - 40, x + w - 20)
        ground = px[y - 5][x + w - 30]
        ring = [p for row in (y - 2, y - 1, y + h, y + h + 1) for p in px[row][end]]
        signs, run = [], 0
        for row in range(y + h + 2, y + h + 34):
            red = row < len(px) and any(is_red(p) for p in px[row][x + 8:x + 22])
            if not red and run >= 8:
                signs.append(row - run / 2 - (y + h))
            run = run + 1 if red else 0
        seen[name] = {
            "border": all(is_red(p) for row in (y, y + h - 1) for p in px[row][end]),
            "ring": "red" if all(map(is_red, ring)) else "other" if all(p != ground for p in ring) else None,
            # Between the round corners.
            "inside": any(is_red(p) for row in px[y + 3:y + h - 3] for p in row[x + 9:x + w - 9]),
            "reason": signs[0] if len(signs) == 1 else signs or None,
        }
    return seen


def has_reason(seen, name):
    """That field alone has the red ring, and its reason under it."""
    one = seen.get(name, {})
    others = [f for n, f in seen.items() if n != name and (f["ring"] or f["reason"])]
    return one.get("border") and one["ring"] == "red" and isinstance(one["reason"], float) and abs(one["reason"] - AWAY) <= 1.5 and not others


def described(c):
    """Each field's description, as an assistive client reads it."""
    read = {}
    for n in c.walk():
        if n["name"] in FIELDS:
            text = re.search(r"^\(<(['\"])(.*)\1>,\)$", c.prop(n["path"], "Accessible", "Description").strip())
            read[n["name"]] = read.get(n["name"]) or (text.group(2) if text else "")
    return read


def told(c, *do):
    """What the client is told while `do` runs, but for the app's readouts."""
    with c.events() as ev:
        for act in do:
            act()
        time.sleep(0.5)
    return [line for line in ev.lines if "Announcement" in line and "out-" not in line]


def is_told(lines, *names):
    return len(lines) == len(names) and all(WHY[name] in line for name, line in zip(names, lines))


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "fieldReason.mjs"), size="600x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)

        at, seen = places(a), looks(a, "before")
        read = wait_for(lambda: (lambda d: d if len(d) == 4 else None)(described(c)))
        check("field-reason.nothing-before", list(seen) == list(FIELDS) and all(f == PLAIN for f in seen.values()) and read == dict.fromkeys(FIELDS, ""), {"drawn": seen, "read": read})

        # Add, with nothing filled in: all four are refused.
        click(a, "add")
        wait_for(lambda: keyboard(a) == ["Name"])
        seen = looks(a, "added")
        check("field-reason.the-first-has-the-keyboard", keyboard(a) == ["Name"] and has_reason(seen, "Name"), {"keyboard": keyboard(a), "drawn": seen["Name"]})
        rest = {n: f for n, f in seen.items() if n != "Name"}
        check("field-reason.the-others-have-the-border-alone", all(f == REFUSED for f in rest.values()) and len(rest) == 3, rest)
        check("field-reason.moves-nothing", places(a) == at, {"before": at, "after": places(a)})
        read = described(c)
        check("field-reason.is-each-field's-description", read == WHY, read)

        # The keyboard goes on, and the reason with it.
        key("Tab")
        wait_for(lambda: keyboard(a) == ["Email"])
        seen, read = looks(a, "tabbed"), described(c)
        check("field-reason.goes-on-with-the-keyboard", keyboard(a) == ["Email"] and has_reason(seen, "Email") and seen["Name"] == REFUSED, {"keyboard": keyboard(a), "drawn": seen})
        check("field-reason.stays-the-description", read == WHY, read)
        click(a, "add")
        wait_for(lambda: keyboard(a) == ["Name"])
        seen = looks(a)
        check("field-reason.the-first-again", keyboard(a) == ["Name"] and has_reason(seen, "Name") and seen["Email"] == REFUSED, {"keyboard": keyboard(a), "drawn": seen})

        # Typing takes it away, with nothing said, and goes on in the field.
        lines = told(c, lambda: typed("A"), lambda: typed("da"))
        wait_for(lambda: out(a, "name") == "Ada")
        seen, read = looks(a, "typed"), described(c)
        check("field-reason.typing-takes-it-away", out(a, "name") == "Ada" and keyboard(a) == ["Name"] and seen["Name"] == {**PLAIN, "ring": "other"} and read == {**WHY, "Name": ""},
              {"typed": out(a, "name"), "keyboard": keyboard(a), "drawn": seen["Name"], "read": read})
        check("field-reason.goes-in-silence", lines == [], lines)

        # Return tries it from a field. What is refused there is said, and said again.
        key("Return")
        wait_for(lambda: keyboard(a) == ["Email"])
        check("field-reason.return-goes-to-the-next", keyboard(a) == ["Email"] and has_reason(looks(a), "Email"), keyboard(a))
        typed("x")
        wait_for(lambda: described(c)["Email"] == "")
        first, second = told(c, lambda: key("Return")), told(c, lambda: key("Return"))
        seen = looks(a)
        check("field-reason.is-said-in-the-field", is_told(first, "Email") and has_reason(seen, "Email") and keyboard(a) == ["Email"], {"told": first, "drawn": seen["Email"]})
        check("field-reason.is-said-again", is_told(second, "Email"), second)

        # An app that looks again by itself, with the keyboard in the field (a click would take it to the button).
        gone = told(c, lambda: a.action("do-clear"))
        seen, read = looks(a), described(c)
        had = keyboard(a)
        come = told(c, lambda: a.action("do-refuse"))
        after = looks(a)
        check("field-reason.the-app-takes-it-away", gone == [] and had == ["Email"] and seen["Email"] == {**PLAIN, "ring": "other"} and read["Email"] == "", {"told": gone, "keyboard": had, "drawn": seen["Email"], "read": read})
        check("field-reason.the-app-gives-it", is_told(come, "Email") and has_reason(after, "Email") and described(c)["Email"] == WHY["Email"], {"told": come, "drawn": after["Email"]})

        # The password's field, which has no test id of its own, and the text area.
        typed("@b")
        wait_for(lambda: "@" in (out(a, "email") or ""))
        key("Return")
        wait_for(lambda: keyboard(a) == ["Password"])
        seen, read = looks(a, "password"), described(c)
        check("field-reason.password", keyboard(a) == ["Password"] and has_reason(seen, "Password") and seen["Notes"] == REFUSED and read["Password"] == WHY["Password"],
              {"keyboard": keyboard(a), "drawn": seen, "read": read})
        typed("k")
        wait_for(lambda: described(c)["Password"] == "")
        seen = looks(a)
        check("field-reason.password-typed", keyboard(a) == ["Password"] and seen["Password"] == {**PLAIN, "ring": "other"} and described(c)["Password"] == "", {"keyboard": keyboard(a), "drawn": seen["Password"]})
        key("Return")
        wait_for(lambda: keyboard(a) == ["Notes"])
        seen, read = looks(a, "notes"), described(c)
        check("field-reason.text-area", keyboard(a) == ["Notes"] and has_reason(seen, "Notes") and read["Notes"] == WHY["Notes"], {"keyboard": keyboard(a), "drawn": seen["Notes"], "read": read})
        key("Tab")
        wait_for(lambda: keyboard(a) == [])
        seen = looks(a)
        check("field-reason.text-area-left", keyboard(a) == [] and seen["Notes"] == REFUSED and described(c)["Notes"] == WHY["Notes"], {"keyboard": keyboard(a), "drawn": seen["Notes"]})
        click(a, "notes")
        typed("x")
        wait_for(lambda: described(c)["Notes"] == "")
        tries = out(a, "tries")
        click(a, "add")
        wait_for(lambda: out(a, "tries") != tries)
        seen = looks(a, "accepted")
        check("field-reason.accepted", out(a, "tries") != tries and all(not f["border"] and f["ring"] != "red" and f["reason"] is None for f in seen.values()) and not any(described(c).values()),
              {"tries": [tries, out(a, "tries")], "drawn": seen, "read": described(c)})
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    assistive(True)
    try:
        n = main()
    finally:
        assistive(False)
    sys.exit(n)
