#!/usr/bin/env python3
"""An element's accessible description, a longer text beside its name (T544), as assistive technology
reads it from outside the app: over AT-SPI on Linux, over the system's accessibility interface on
macOS (macax.swift). The app is app/description.tsx.

- `description.inspect`: the inspect interface's tree has the description of the elements given one,
  and none for the others.
- `description.read`: so has what assistive technology reads, and each name is the name alone.
- `description.changes`: a description that changes with the app's state is read as it is now.
- `description.long-name`: a name taken from an element's own text stops at 400 bytes, at the end of
  a character (docs/component-style.md, "Names and descriptions").

It posts no input. UNJUDGED on macOS where the system does not let the check read other apps.

    python3 description.py    # Linux, in the headless session; on macOS with KIT_ADDON

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import App, find  # noqa: E402

IS_MAC = sys.platform == "darwin"
SENTENCE = "At the end of each day, each area’s coordinator writes a report. They show here as they are written."
WANT = {"No Reports Yet": SENTENCE, "Save": "Not saved yet", "Plain": None}
LONG = "a" + "ä" * 199  # 399 bytes: one more letter would be 401


class Refused(Exception):
    """The system does not let the check read other apps."""


def linux_reader(pid):
    from atspi import Client
    client = Client(pid)

    def read():
        out = {}
        for n in client.walk():
            said = client.prop(n["path"], "Accessible", "Description")
            # The reply is `(<'text'>,)`, in double quotes when the text holds a single one.
            text = said.strip()[3:-4] if said.strip().startswith("(<") else ""
            # The texts inside have the same words as names; the element that is named comes first.
            out.setdefault(n["name"], text or None)
        return out

    return read


def mac_reader(pid):
    work = tempfile.TemporaryDirectory(prefix="kit-ax-", dir="/tmp")
    tool = os.path.join(work.name, "macax")
    subprocess.run(["swiftc", "-O", "-o", tool, os.path.join(HERE, "macax.swift")], check=True, capture_output=True, text=True)

    def read():
        r = subprocess.run([tool, str(pid)], capture_output=True, text=True, timeout=30, cwd=work.name)
        if r.returncode == 3:
            raise Refused()
        out = {}
        for n in map(json.loads, r.stdout.splitlines()):
            name = n.get("title") or n.get("description")
            if name:
                out.setdefault(name, n.get("help"))
        return out

    return read


def until(read, holds, timeout=10):
    """What `read` gives once it `holds` (a tree is built when it is first asked for), or at last."""
    end = time.time() + timeout
    while True:
        seen = read()
        if holds(seen) or time.time() > end:
            return seen
        time.sleep(0.3)


def run(a):
    tree = a.tree()
    inside = {id: (find(tree, id) or {}).get("description") for id in ("empty", "save", "plain", "long")}
    check("description.inspect", inside == {"empty": SENTENCE, "save": "Not saved yet", "plain": None, "long": None}, inside)
    try:
        read = (mac_reader if IS_MAC else linux_reader)(a.p.pid)
        seen = until(read, lambda s: all(k in s for k in WANT))
    except Refused:
        not_judged("description.read", "this system does not let the check read other apps (the Accessibility permission)", {})
        return
    got = {k: seen.get(k, "not found") for k in WANT}
    check("description.read", got == WANT, {"read": got, "names": sorted(k[:40] for k in seen)[:20]})
    long = next((k for k in seen if k.startswith("aä")), "")
    check("description.long-name", long == LONG, {"bytes": len(long.encode()), "letters": len(long)})
    a.action("save")
    a.inspect.idle(5)
    after = until(read, lambda s: s.get("Save") == "Saved")
    check("description.changes", after.get("Save") == "Saved", {"read": after.get("Save")})


def main():
    if not IS_MAC:
        subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True, capture_output=True, timeout=10)
    # As scroll_into_view.py: on macOS the renderer chooses what draws.
    a = App(bundle=os.path.join(HERE, "app", "dist", "description.mjs"), size="640x480", painter="shipped" if IS_MAC else "cpu")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
        if not IS_MAC:
            subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "off"], check=False, capture_output=True, timeout=10)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
