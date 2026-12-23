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
- `description.window-name`: the window has the name that the app declares (`kit.name`), in the
  inspect tree and as it is read from outside. For two apps: this one, and the same code under
  another declaration. On Linux so does the application that holds the window (T981). On macOS that
  name is the system's, taken from the program or its bundle: it is given in the line, not judged.

It posts no input. UNJUDGED on macOS where the system does not let the check read other apps.

    python3 description.py    # Linux, in the headless session; on macOS with KIT_ADDON

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import functools, json, os, subprocess, sys, tempfile, time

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
REFUSED = "this system does not let the check read other apps (the Accessibility permission)"


class Refused(Exception):
    """The system does not let the check read other apps."""


def linux_reader(pid):
    from atspi import Client
    client = Client(pid)

    def read():
        out = []
        for n in client.walk():
            said = client.prop(n["path"], "Accessible", "Description")
            # The reply is `(<'text'>,)`, in double quotes when the text holds a single one.
            text = said.strip()[3:-4] if said.strip().startswith("(<") else ""
            out.append((n["role"], n["name"], text or None))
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
        return [(n.get("role", ""), n.get("title") or n.get("description") or "", n.get("help")) for n in map(json.loads, r.stdout.splitlines())]

    return read


def described(seen):
    """Each name read, with its description. The texts inside an element may have the same words as
    names; the element that is named comes first."""
    out = {}
    for _, name, description in seen:
        out.setdefault(name, description)
    return out


def until(read, holds, timeout=10):
    """What `read` gives (every element's role, name and description) once it `holds` (a tree is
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
    seen = until(read, lambda s: any(role == WINDOW for role, _, _ in s))
    return a.tree().get("label"), *([name for role, name, _ in seen if role == kind] for kind in (WINDOW, APPLICATION))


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
    status = next((name for _, name, _ in elements if name.startswith("aä")), "")
    button = next((name for role, name, _ in elements if role == BUTTON and name.startswith("bö")), "")
    check("description.long-name", (status, button) == (LONG_STATUS, LONG_BUTTON),
          {"status bytes": len(status.encode()), "button bytes": len(button.encode()),
           "roles": [[role, name[:2]] for role, name, _ in elements if name[:2] in ("aä", "bö")]})
    a.action("save")
    a.inspect.idle(5)
    after = described(until(read, lambda s: described(s).get("Save") == "Saved"))
    check("description.changes", after.get("Save") == "Saved", {"read": after.get("Save")})


def main():
    if not IS_MAC:
        subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True, capture_output=True, timeout=10)
    names = {}
    try:
        with tempfile.TemporaryDirectory(prefix="kit-declared-") as work:
            for n, name in enumerate(["Descriptions", "Another App"]):
                # As scroll_into_view.py: on macOS the renderer chooses what draws.
                a = App(bundle=os.path.join(HERE, "app", "dist", "description.mjs"), size="640x480", n=n,
                        cwd=declared(os.path.join(work, str(n)), name), painter="shipped" if IS_MAC else "cpu")
                try:
                    a.wait_first_frame()
                    a.wait_sockets()
                    a.inspect.idle(5)
                    if n == 0:
                        run(a)
                    names[name] = window_names(a)
                finally:
                    a.stop()
        check("description.window-name", all(got[:2] == (name, [name]) and (IS_MAC or got[2] == [name]) for name, got in names.items()), names)
    except Refused:
        not_judged("description.window-name", REFUSED, {})
    finally:
        if not IS_MAC:
            subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "off"], check=False, capture_output=True, timeout=10)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
