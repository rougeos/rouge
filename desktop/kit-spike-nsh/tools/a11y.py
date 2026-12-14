#!/usr/bin/env python3
"""Reads and drives an app through AT-SPI, as an agent would, with no synthetic pointer input.
    a11y.py tree APP_NAME_SUBSTRING [MAXDEPTH]   print role, name, accessible id, actions, states
    a11y.py act APP ID_OR_NAME [ACTION]           run an action (default: the first) on the element
                                                  whose accessible id, or else name, matches
    a11y.py text APP ID_OR_NAME TEXT              set an editable text's contents
"""
import sys, time
import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi


def app(name):
    d = Atspi.get_desktop(0)
    for i in range(d.get_child_count()):
        a = d.get_child_at_index(i)
        if a and name.lower() in (a.get_name() or "").lower():
            return a
    sys.exit(f"no app matching {name!r}; apps: {[d.get_child_at_index(i).get_name() for i in range(d.get_child_count())]}")


def info(n):
    try:
        aid = n.get_accessible_id()
    except Exception:
        aid = None
    acts = []
    try:
        ai = n.get_action_iface()
        if ai:
            acts = [ai.get_action_name(i) for i in range(ai.get_n_actions())]
    except Exception:
        pass
    st = n.get_state_set()
    states = [s for s in ("focusable", "focused", "checked", "selected", "editable", "sensitive", "showing") if st.contains(getattr(Atspi.StateType, s.upper()))]
    return n.get_role_name(), n.get_name(), aid, acts, states


def walk(n, depth, maxd, out):
    if depth > maxd:
        return
    out.append((depth, n))
    for i in range(n.get_child_count()):
        c = n.get_child_at_index(i)
        if c:
            walk(c, depth + 1, maxd, out)


def find(root, key):
    nodes = []
    walk(root, 0, 60, nodes)
    for _, n in nodes:
        try:
            if n.get_accessible_id() == key:
                return n
        except Exception:
            pass
    for _, n in nodes:
        if n.get_name() == key:
            return n
    sys.exit(f"nothing with id or name {key!r}")


cmd = sys.argv[1]
root = app(sys.argv[2])
if cmd == "tree":
    nodes = []
    t0 = time.monotonic()
    walk(root, 0, int(sys.argv[3]) if len(sys.argv) > 3 else 40, nodes)
    for d, n in nodes:
        role, name, aid, acts, states = info(n)
        print("  " * d + f"{role} name={name!r} id={aid!r} actions={acts} states={states}")
    print(f"# {len(nodes)} nodes in {time.monotonic() - t0:.2f} s")
elif cmd == "act":
    n = find(root, sys.argv[3])
    ai = n.get_action_iface()
    names = [ai.get_action_name(i) for i in range(ai.get_n_actions())]
    idx = names.index(sys.argv[4]) if len(sys.argv) > 4 else 0
    print("action", names[idx], "->", ai.do_action(idx))
elif cmd == "text":
    n = find(root, sys.argv[3])
    et = n.get_editable_text_iface()
    print("set_text_contents ->", et.set_text_contents(sys.argv[4]))
