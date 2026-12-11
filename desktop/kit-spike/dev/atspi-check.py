#!/usr/bin/env python3
"""Inspect a kit app through AT-SPI, as a screen reader would, and invoke an action.

Usage: atspi-check.py [dump | click NAME | text]
  dump        print every application on the bus and the kit app's tree
              (role, name, states, text, actions, author id)
  click NAME  find the first push button named NAME and run its first action over AT-SPI
"""
import sys

import pyatspi


def describe(acc):
    parts = [acc.getRoleName(), repr(acc.name)]
    try:
        attrs = dict(a.split(":", 1) for a in acc.getAttributes() if ":" in a)
        if "id" in attrs:
            parts.append("id=" + attrs["id"])
    except Exception:
        pass
    try:
        aid = acc.accessibleId
        if aid:
            parts.append("accessible-id=" + aid)
    except Exception:
        pass
    states = acc.getState()
    flags = [pyatspi.stateToString(s) for s in states.getStates()
             if s in (pyatspi.STATE_FOCUSED, pyatspi.STATE_FOCUSABLE, pyatspi.STATE_EDITABLE,
                      pyatspi.STATE_CHECKED, pyatspi.STATE_SELECTED)]
    if flags:
        parts.append("[" + ",".join(flags) + "]")
    try:
        t = acc.queryText()
        txt = t.getText(0, -1)
        if txt:
            parts.append("text=" + repr(txt[:60]))
    except NotImplementedError:
        pass
    try:
        a = acc.queryAction()
        names = [a.getName(i) for i in range(a.nActions)]
        if names:
            parts.append("actions=" + ",".join(names))
    except NotImplementedError:
        pass
    try:
        c = acc.queryComponent()
        e = c.getExtents(pyatspi.DESKTOP_COORDS)
        parts.append(f"@{e.x},{e.y} {e.width}x{e.height}")
    except NotImplementedError:
        pass
    return " ".join(parts)


def walk(acc, depth=0, out=None, limit=200):
    if out is not None and len(out) >= limit:
        return
    line = "  " * depth + describe(acc)
    if out is not None:
        out.append((acc, line))
    for i in range(acc.childCount):
        child = acc.getChildAtIndex(i)
        if child is not None:
            walk(child, depth + 1, out, limit)


def find_app():
    desktop = pyatspi.Registry.getDesktop(0)
    apps = [desktop.getChildAtIndex(i) for i in range(desktop.childCount)]
    print("applications on the AT-SPI bus:", [a.name for a in apps if a is not None])
    for a in apps:
        if a is not None and ("kit" in (a.name or "").lower() or a.childCount > 0):
            return a
    return None


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "dump"
    app = find_app()
    if app is None:
        print("no kit application found on the AT-SPI bus")
        sys.exit(1)
    nodes = []
    walk(app, 0, nodes)
    if cmd == "dump":
        for _, line in nodes:
            print(line)
    elif cmd == "click":
        name = sys.argv[2]
        for acc, _ in nodes:
            if acc.getRoleName() in ("push button", "button") and (acc.name == name or name in describe(acc)):
                act = acc.queryAction()
                print("invoking", act.getName(0), "on", describe(acc))
                act.doAction(0)
                return
        print("button not found:", name)
        sys.exit(1)


if __name__ == "__main__":
    main()
