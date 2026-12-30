#!/usr/bin/env python3
"""An element's accessible description, a longer text beside its name (T544), and a window's own name
(T376), as assistive technology reads them from outside the app: over AT-SPI on Linux, over the
system's accessibility interface on macOS (macax.swift). The app is app/description.tsx.

- `description.inspect`: the inspect interface's tree has the description of the elements given one,
  and none for the others.
- `description.read`: so has what assistive technology reads, and each name is the name alone.
- `description.changes`: a description that changes with the app's state is read as it is now.
- `description.long-name`: a name taken from an element's own text stops at 400 bytes, at the end of
  a character, for a status, and is the whole text for a button (docs/component-style.md, "Names
  and descriptions").
- `description.password`: a password field is read as one, with the name given to it (`label`) and no
  group around it, as a field that can be typed in; the inspect tree has that name too (T984). Its
  content is a dot for each letter (T996), and the letters are nowhere, neither in what is read from
  outside nor in the inspect tree.
- `description.password-typed`: Linux, with real keys: the app says each letter typed as one dot
  come, and one taken away as one dot gone; neither are the letters in anything it says then.
- `description.menu-rows`: in a menu we draw, each row under a heading is described by it, so that two
  rows of the same name are told apart; one after a separator is under none (T1912).
- `description.menu-press`: each of those two rows, pressed as assistive technology does, is the one
  chosen.
- `description.menu-system`: macOS, the system's own menu with the same entries: each heading is told
  in its place above its rows, as an item that cannot be chosen.
- `description.dialog`: a dialog is told as one, by its title, and as modal; what it stands on, which
  holds the input, is not told as another around it (T2476).
- `description.refused`: Linux. Of two buttons alike, the one inside an element that refuses assistive
  technology (`assistiveRefusal`, T2414) offers no named action, and a press asked for from outside does
  nothing; the other's press and named action work.
- `description.window-opens`: Linux. A window that opens with a status in it announces nothing: it is
  read as it opens (T2431).
- `description.window-name`: the window has the name that the app declares (`kit.name`), in the
  inspect tree and as it is read from outside. For two apps: this one, and the same code under
  another declaration. On Linux so does the application that holds the window (T981). On macOS that
  name is the system's, taken from the program or its bundle: it is given in the line, not judged.
- `description.window-title`: a window given a title (`<Window title>`) has that name instead, in both
  readings, from its first frame on; another once the app changes it; and the app's once it has none
  (T820). The application keeps its own.

It posts no input on macOS. UNJUDGED there where the system does not let the check read other apps.

    python3 description.py    # Linux, in the headless session; on macOS with KIT_ADDON

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import functools, json, os, re, subprocess, sys, tempfile, time
from typing import NamedTuple, Optional

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import App, find  # noqa: E402

IS_MAC = sys.platform == "darwin"
SENTENCE = "At the end of each day, each area’s coordinator writes a report. They show here as they are written."
WANT = {"No Reports Yet": SENTENCE, "Save": "Not saved yet", "Plain": None}
# app/description.tsx's two long texts, 601 bytes each, as they are read for names.
LONG_STATUS = "a" + "ä" * 199  # 399 bytes: one more letter would be 401
LONG_BUTTON = "b" + "ö" * 300
# A button's role as each reader gives it: AT-SPI's number for it, macOS's name.
BUTTON = "AXButton" if IS_MAC else "43"
WINDOW = "AXWindow" if IS_MAC else "23"
APPLICATION = "AXApplication" if IS_MAC else "75"
PASSWORD = "AXSecureTextField" if IS_MAC else "40"
# What a field that can be typed in says: AT-SPI's editable, enabled and focusable.
TYPED_IN = ["enabled"] if IS_MAC else [7, 8, 11]
ROW = "AXMenuItem" if IS_MAC else "35"
DIALOG = "AXDialog" if IS_MAC else "16"
MODAL = "modal" if IS_MAC else 16
# app/description.tsx's menu: each row, and the heading it is under.
ROWS = [("Force Quit", "Messages is not answering"), ("Force Quit", "Photos is not answering"), ("Settings", None)]
SECRET = "Kumquat7"  # what app/description.tsx's Fill puts in the password field
REFUSED = "this system does not let the check read other apps (the Accessibility permission)"


class Refused(Exception):
    """The system does not let the check read other apps."""


class Element(NamedTuple):
    """An element as it is read: `text` is a field's content, `states` AT-SPI's numbers, or on macOS
    whether it is enabled and whether it is modal."""
    role: str
    name: str
    description: Optional[str]
    text: Optional[str]
    states: list


def linux_reader(pid):
    from atspi import Client
    client = Client(pid)

    def read():
        out = []
        for n in client.walk():
            said = client.prop(n["path"], "Accessible", "Description")
            # The reply is `(<'text'>,)`, in double quotes when the text holds a single one.
            text = said.strip()[3:-4] if said.strip().startswith("(<") else ""
            content = re.search(r' text=(".*") caret=', client.details(n))
            out.append(Element(n["role"], n["name"], text or None, json.loads(content.group(1)) if content else None, n["states"]))
        return out

    return read


@functools.cache
def macax():
    """The reader for macOS, compiled once, in a folder that goes when this process ends."""
    work = tempfile.TemporaryDirectory(prefix="kit-ax-", dir="/tmp")
    subprocess.run(["swiftc", "-O", "-o", os.path.join(work.name, "macax"), os.path.join(HERE, "macax.swift")], check=True, capture_output=True, text=True)
    return work


def mac_reader(pid):
    work = macax()

    def read():
        r = subprocess.run([os.path.join(work.name, "macax"), str(pid)], capture_output=True, text=True, timeout=30, cwd=work.name)
        if r.returncode == 3:
            raise Refused()
        # A password field is a text field by its role, and a dialog a window: each is told by its subrole.
        return [Element(n["subrole"] if n.get("subrole") in (PASSWORD, DIALOG) else n.get("role", ""), n.get("title") or n.get("description") or "",
                        n.get("help"), n.get("value"), [s for s in ("enabled", "modal") if n.get(s)]) for n in map(json.loads, r.stdout.splitlines())]

    return read


def press_row(pid, heading):
    """The menu's row under that heading, pressed from outside; the answer."""
    if IS_MAC:
        r = subprocess.run([os.path.join(macax().name, "macax"), str(pid), "press", heading], capture_output=True, text=True, timeout=30)
        return r.stdout.strip() or f"exit {r.returncode}"
    from atspi import Client
    client = Client(pid)
    under = [n for n in client.walk() if str(n["role"]) == ROW and heading in client.prop(n["path"], "Accessible", "Description")]
    return client.call(under[0]["path"], "org.a11y.atspi.Action.DoAction", "0") if under else "no such row"


def described(seen):
    """Each name read, with its description. The texts inside an element may have the same words as
    names; the element that is named comes first."""
    out = {}
    for e in seen:
        out.setdefault(e.name, e.description)
    return out


def until(read, holds, timeout=10):
    """What `read` gives (every element) once it `holds` (a tree is
    built when it is first asked for), or at last."""
    end = time.time() + timeout
    while True:
        seen = read()
        if holds(seen) or time.time() > end:
            return seen
        time.sleep(0.3)


def declared(folder, name):
    """A folder whose package.json declares an app of that name, to start an app in."""
    os.makedirs(folder)
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "declared", "kit": {"id": f"com.rougeos.test.{name.replace(' ', '')}", "name": name}}, f)
    return folder


def window_names(a):
    """The name of the app's window in the inspect tree; and as they are read from outside, that of
    each window and of the application."""
    read = (mac_reader if IS_MAC else linux_reader)(a.p.pid)
    seen = until(read, lambda s: any(e.role == WINDOW for e in s))
    return a.tree().get("label"), *([e.name for e in seen if e.role == kind] for kind in (WINDOW, APPLICATION))


def window_titles(a):
    """The same as the window is called "Documents", then "Pictures", then nothing; and what the app says
    of it to the backend."""
    names, told = [window_names(a)], [a.inspect.call("window")]
    for press, want in (("rename", "Pictures"), ("no-title", "Titles")):
        a.action(press)
        a.inspect.idle(5)
        names.append(until(lambda: window_names(a), lambda got: got[:2] == (want, [want])))
        told.append(a.inspect.call("window"))
    return names, [(w["id"], w["title"]) for w in told]


def password(a, read):
    """The password field, filled by the app and then typed into."""
    letters = lambda: (find(a.tree(), "letters") or {}).get("label")
    a.action("fill")
    a.inspect.idle(5)
    seen, tree = until(read, lambda s: any(e.role == PASSWORD for e in s)), a.tree()
    field = next((e for e in seen if e.role == PASSWORD), None)
    inside = (find(tree, "password") or {}).get("label")
    told = [e.role for e in seen if SECRET in f"{e.name} {e.description} {e.text}"]
    check("description.password", letters() == f"{len(SECRET)} letters" and field is not None and field.name == inside == "Password for Ada"
          and set(TYPED_IN) <= set(field.states) and field.text == "•" * len(SECRET) and not told and SECRET not in json.dumps(tree),
          {"read": field, "inspect": inside, "letters": letters(), "told in": told})
    if IS_MAC:
        return
    sys.path.insert(0, HERE)
    from atspi import Client
    from driving import click, key, typed
    with Client(a.p.pid).events() as ev:
        click(a, "password")
        typed("Zebra")
        key("BackSpace")
    # The field's focus is heard, so what is typed after it would be too.
    heard = any("StateChanged" in l and "'focused', 1" in l for l in ev.lines)
    told = [l for l in ev.lines if re.search("Kumquat|Zebra|<'[A-Za-z]'>", l)]
    # Several letters may come in one signal; together they are as many dots as letters.
    changes = [re.search(r"TextChanged \('(\w+)', \d+, (\d+), <'([^']*)'>", l) for l in ev.lines if "TextChanged" in l]
    dots = {way: "".join(m[3] for m in changes if m and m[1] == way) for way in ("insert", "delete")}
    after = next((e.text for e in read() if e.role == PASSWORD), None)
    check("description.password-typed", letters() == f"{len(SECRET) + 4} letters" and heard and not told and None not in changes
          and dots == {"insert": "•" * 5, "delete": "•"} and after == "•" * (len(SECRET) + 4),
          {"letters": letters(), "focus heard": heard, "told in": told[:3], "dots": dots, "read after": after,
           "changes": [l.split(" ", 1)[1] for l in ev.lines if "TextChanged" in l][:8]})


def menu(a, read):
    """The menu we draw, read from outside and in the inspect tree, and its rows pressed from outside."""
    walk = lambda n: [n, *(m for c in n.get("children") or [] for m in walk(c))]
    rows = lambda seen: [(e.name, e.description) for e in seen if e.role == ROW]
    a.action("apps")
    a.inspect.idle(5)
    got = rows(until(read, lambda s: len(rows(s)) == len(ROWS)))
    inside = [(n.get("label"), n.get("description")) for n in walk(a.tree()) if n.get("role") == "menuitem"]
    check("description.menu-rows", got == inside == ROWS, {"read": got, "inspect": inside})
    chosen = []
    for name, (_, heading) in zip(("photos", "messages"), reversed(ROWS[:2])):
        if not any(n.get("role") == "menuitem" for n in walk(a.tree())):
            a.action("apps")
            a.inspect.idle(5)
            until(read, lambda s: len(rows(s)) == len(ROWS))
        answer = press_row(a.p.pid, heading)
        said = until(lambda: (find(a.tree(), "chosen") or {}).get("label"), lambda label: label == f"Chosen: {name}")
        chosen.append((name, answer, said))
        until(lambda: [n for n in walk(a.tree()) if n.get("role") == "menuitem"], lambda left: not left)
    check("description.menu-press", all(label == f"Chosen: {name}" for name, _, label in chosen), {"row, answer, the app": chosen})


def dialog(a, read):
    """A dialog of the library, open: every dialog that is told, by its name and whether it is modal."""
    walk = lambda n: [n, *(m for c in n.get("children") or [] for m in walk(c))]
    told = lambda seen: [(e.name, MODAL in e.states) for e in seen if e.role == DIALOG]
    a.action("erase")
    a.inspect.idle(5)
    got = told(until(read, lambda s: any(name == "Erase Disk?" for name, _ in told(s))))
    inside = [n.get("label") for n in walk(a.tree()) if n.get("role") == "dialog"]
    check("description.dialog", got == [("Erase Disk?", True)] and inside == ["Erase Disk?"], {"read (name, modal)": got, "inspect": inside})
    a.action("erase-dialog-cancel")
    a.inspect.idle(5)
    until(read, lambda s: not told(s))


def refused(a):
    """Two buttons alike, each asked from outside for all that it offers."""
    from atspi import Client
    client = Client(a.p.pid)
    said = lambda: (find(a.tree(), "asked") or {}).get("label")
    action = "org.a11y.atspi.Action"
    offered, after = {}, {}
    for name in ("Sealed Letter", "Letter"):
        at = client.find(name, BUTTON)["path"]
        offered[name] = re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", client.call(at, f"{action}.GetActions"))
        after[name] = []
        # One more than either offers.
        for n in range(3):
            client.call(at, f"{action}.DoAction", str(n))
            time.sleep(0.3)
            a.inspect.idle(5)
            after[name].append(said())
    check("description.refused", "Archive" in offered["Letter"] and "Archive" not in offered["Sealed Letter"] and set(after["Sealed Letter"]) == {"Asked: nothing"}
          and {"Asked: Letter pressed", "Asked: Letter archived"} <= set(after["Letter"]), {"offered": offered, "after each": after})


def system_menu(a):
    """The same menu as macOS shows it. The app ends with it open."""
    read = mac_reader(a.p.pid)
    items = lambda seen: [(e.name, bool(e.states)) for e in seen if e.role == ROW and e.name]
    a.action("apps")
    got = items(until(read, lambda s: items(s)))
    want = [item for name, heading in ROWS for item in ([(heading, False)] if heading else []) + [(name, True)]]
    check("description.menu-system", got == want, {"read": got})


def run(a):
    tree = a.tree()
    inside = {id: (find(tree, id) or {}).get("description") for id in ("empty", "save", "plain", "long-status")}
    check("description.inspect", inside == {"empty": SENTENCE, "save": "Not saved yet", "plain": None, "long-status": None}, inside)
    try:
        read = (mac_reader if IS_MAC else linux_reader)(a.p.pid)
        elements = until(read, lambda s: all(k in described(s) for k in WANT))
    except Refused:
        not_judged("description.read", REFUSED, {})
        return
    seen = described(elements)
    got = {k: seen.get(k, "not found") for k in WANT}
    check("description.read", got == WANT, {"read": got, "names": sorted(k[:40] for k in seen)[:20]})
    # The status comes before the text inside it; a button is looked for by its role.
    status = next((e.name for e in elements if e.name.startswith("aä")), "")
    button = next((e.name for e in elements if e.role == BUTTON and e.name.startswith("bö")), "")
    check("description.long-name", (status, button) == (LONG_STATUS, LONG_BUTTON),
          {"status bytes": len(status.encode()), "button bytes": len(button.encode()),
           "roles": [[e.role, e.name[:2]] for e in elements if e.name[:2] in ("aä", "bö")]})
    a.action("save")
    a.inspect.idle(5)
    after = described(until(read, lambda s: described(s).get("Save") == "Saved"))
    check("description.changes", after.get("Save") == "Saved", {"read": after.get("Save")})
    password(a, read)
    menu(a, read)
    dialog(a, read)
    if not IS_MAC:
        refused(a)


def window_opens(work):
    """The app started while a client is there, and what was announced until its status could be read."""
    from atspi import Announced, Client
    with Announced() as heard:
        a = App(bundle=os.path.join(HERE, "app", "dist", "description.mjs"), size="640x480", n=8, cwd=declared(work, "Opens"), painter="cpu")
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            is_read = until(lambda: Client(a.p.pid).find("Asked: nothing"), bool) is not None
            time.sleep(1.0)
        finally:
            a.stop()
    check("description.window-opens", is_read and heard.count == 0, {"read": is_read, "announced": heard.count})


def main():
    if not IS_MAC:
        subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True, capture_output=True, timeout=10)
    names = {}
    try:
        with tempfile.TemporaryDirectory(prefix="kit-declared-") as work:
            for n, (name, env) in enumerate([("Descriptions", {"KIT_SYSTEM_MENUS": "0"}), ("Another App", None), ("Titles", {"WINDOW_TITLE": "Documents"})]):
                # As scroll_into_view.py: on macOS the renderer chooses what draws.
                a = App(bundle=os.path.join(HERE, "app", "dist", "description.mjs"), size="640x480", n=n,
                        cwd=declared(os.path.join(work, str(n)), name), painter="shipped" if IS_MAC else "cpu", env=env)
                try:
                    a.wait_first_frame()
                    a.wait_sockets()
                    a.inspect.idle(5)
                    if n == 0:
                        run(a)
                    if name == "Titles":
                        titles, told = window_titles(a)
                    else:
                        names[name] = window_names(a)
                    if IS_MAC and n == 1:
                        system_menu(a)
                finally:
                    a.stop()
            if not IS_MAC:
                window_opens(os.path.join(work, "opens"))
        check("description.window-name", all(got[:2] == (name, [name]) and (IS_MAC or got[2] == [name]) for name, got in names.items()), names)
        want = ["Documents", "Pictures", "Titles"]
        check("description.window-title", all(got[:2] == (name, [name]) and (IS_MAC or got[2] == ["Titles"]) for name, got in zip(want, titles))
              and told == [("folder", "Documents"), ("folder", "Pictures"), ("folder", None)], {"read": titles, "told": told})
    except Refused:
        not_judged("description.window-name", REFUSED, {})
        not_judged("description.window-title", REFUSED, {})
    finally:
        if not IS_MAC:
            subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "off"], check=False, capture_output=True, timeout=10)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
