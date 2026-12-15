#!/usr/bin/env python3
"""What an AT-SPI client (a screen reader, or an agent using accessibility) sees of a Rune window.
Adapted from the Dioxus spike's tools/atspi-dump.py (branch spike/kit-dioxus).

    atspi.py dump [APP]               role, accessible id, name, states, text, actions
    atspi.py act ID [APP]             first AT-SPI action on the node whose accessible id is ID
    atspi.py settext ID TEXT [APP]    EditableText.setTextContents on node ID
"""
import sys, time

import pyatspi

cmd = sys.argv[1] if len(sys.argv) > 1 else "dump"
args = sys.argv[2:]
want = "rune"
target = text = None
if cmd == "act":
    target = args.pop(0)
elif cmd == "settext":
    target, text = args.pop(0), args.pop(0)
if args:
    want = args[0].lower()

desktop = pyatspi.Registry.getDesktop(0)
apps = [desktop.getChildAtIndex(i) for i in range(desktop.childCount)]
print("applications on the bus:", [a.name for a in apps if a is not None])
app = next((a for a in apps if a is not None and want in (a.name or "").lower()), None)
if app is None:
    sys.exit("no application found")

STATES = [pyatspi.STATE_FOCUSED, pyatspi.STATE_FOCUSABLE, pyatspi.STATE_CHECKED, pyatspi.STATE_EDITABLE,
          pyatspi.STATE_SELECTED, pyatspi.STATE_MULTI_LINE]


def acc_id(n):
    try:
        return n.accessibleId or ""
    except Exception:
        return ""


def describe(n):
    parts = [n.getRoleName()]
    if acc_id(n):
        parts.append("#" + acc_id(n))
    if n.name:
        parts.append(repr(n.name))
    st = n.getState()
    flags = [pyatspi.stateToString(s) for s in STATES if st.contains(s) and s != pyatspi.STATE_FOCUSABLE]
    if flags:
        parts.append("[" + ",".join(flags) + "]")
    try:
        t = n.queryText()
        s = t.getText(0, t.characterCount)
        if s and s != n.name:
            parts.append("text=" + repr(s))
    except NotImplementedError:
        pass
    except Exception as e:
        parts.append(f"<text error {e.__class__.__name__}>")
    try:
        a = n.queryAction()
        names = [a.getName(k) for k in range(a.nActions)]
        if names:
            parts.append("actions=" + ",".join(names))
    except NotImplementedError:
        pass
    return " ".join(parts)


found = None
count = 0


def walk(n, depth, show):
    global found, count
    if n is None:
        return
    count += 1
    if target and acc_id(n) == target:
        found = n
    if show:
        print("  " * depth + describe(n))
    for k in range(n.childCount):
        walk(n.getChildAtIndex(k), depth + 1, show)


t0 = time.monotonic()
walk(app, 0, cmd == "dump")
print(f"# {count} nodes walked in {(time.monotonic() - t0) * 1000:.0f} ms")
if target:
    if found is None:
        sys.exit(f"no node with id {target}")
    t0 = time.monotonic()
    if cmd == "act":
        a = found.queryAction()
        print(f"action {a.getName(0)!r} on #{target}:", a.doAction(0))
    else:
        print(f"setTextContents on #{target}:", found.queryEditableText().setTextContents(text))
    print(f"# {(time.monotonic() - t0) * 1000:.0f} ms")
