#!/usr/bin/env python3
"""Dump what an AT-SPI client (a screen reader) sees of the demo window.

Usage: atspi-dump.py [APP_NAME_SUBSTRING] [--act ID]

Prints role, name, states (focused, checked, ...), text contents of text
fields and available actions, as a screen reader such as Orca would get them.
With --act ID, performs the first AT-SPI action on the node whose accessible
id (AccessKit author_id) is ID, through the AT-SPI Action interface.
"""
import sys

import pyatspi

want = "dioxus"
act = None
args = sys.argv[1:]
while args:
    a = args.pop(0)
    if a == "--act":
        act = args.pop(0)
    else:
        want = a.lower()

desktop = pyatspi.Registry.getDesktop(0)
apps = [desktop.getChildAtIndex(i) for i in range(desktop.childCount)]
print("applications on the bus:", [a.name for a in apps if a is not None])
app = next((a for a in apps if a is not None and want in (a.name or "").lower()), None)
if app is None:
    # AccessKit names the application after the window title; fall back to any app with a frame.
    app = next((a for a in apps if a is not None and a.childCount), None)
if app is None:
    sys.exit("no application found")

INTERESTING = [
    pyatspi.STATE_FOCUSED,
    pyatspi.STATE_FOCUSABLE,
    pyatspi.STATE_CHECKED,
    pyatspi.STATE_EDITABLE,
    pyatspi.STATE_SENSITIVE,
    pyatspi.STATE_MULTI_LINE,
]


def acc_id(node):
    try:
        return node.accessibleId or ""
    except Exception:
        return ""


def describe(node):
    parts = [node.getRoleName()]
    i = acc_id(node)
    if i:
        parts.append("#" + i)
    if node.name:
        parts.append(repr(node.name))
    st = node.getState()
    flags = [pyatspi.stateToString(s) for s in INTERESTING if st.contains(s)]
    if not st.contains(pyatspi.STATE_SENSITIVE):
        flags.append("INSENSITIVE")
    flags = [f for f in flags if f not in ("sensitive", "focusable")]
    if flags:
        parts.append("[" + ",".join(flags) + "]")
    try:
        t = node.queryText()
        txt = t.getText(0, t.characterCount)
        if txt and txt != node.name:
            parts.append("text=" + repr(txt))
    except NotImplementedError:
        pass
    except Exception as e:  # report adapter errors instead of stopping
        parts.append(f"<text error: {e.__class__.__name__}>")
    try:
        a = node.queryAction()
        names = [a.getName(k) for k in range(a.nActions)]
        if names:
            parts.append("actions=" + ",".join(names))
    except NotImplementedError:
        pass
    return " ".join(parts)


found = None


def walk(node, depth):
    global found
    if node is None:
        return
    if act and acc_id(node) == act:
        found = node
    print("  " * depth + describe(node))
    for k in range(node.childCount):
        walk(node.getChildAtIndex(k), depth + 1)


print("app:", app.name)
walk(app, 0)

if act:
    if found is None:
        sys.exit(f"no node with id {act}")
    a = found.queryAction()
    print(f"doing action {a.getName(0)!r} on #{act}:", a.doAction(0))
