#!/usr/bin/env python3
"""A small agent client over AT-SPI: list an app's accessibility tree and act on controls by id,
with no synthetic pointer or keyboard input. Uses only the standard AT-SPI bus (pyatspi).

    dev/atctl.py tree [APP]                 the tree as JSON lines: id, role, name, states, bounds
    dev/atctl.py get APP ID                 one node, with its text and value
    dev/atctl.py click APP ID               the node's first action ("click"/"activate"/"toggle")
    dev/atctl.py set-text APP ID TEXT       replace an editable text's contents
    dev/atctl.py focus APP ID               grab focus

APP is the application's accessible name (GTK uses the program name) or its process id.
ID is the AT-SPI AccessibleId, which GTK fills from the widget's name (gtk_widget_set_name).
"""
import json, sys, time, warnings
warnings.simplefilter("ignore", DeprecationWarning)
import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

ROLE = lambda n: n.get_role_name()


def apps():
    d = Atspi.get_desktop(0)
    return [d.get_child_at_index(i) for i in range(d.get_child_count())]


def find_app(key):
    for a in apps():
        if a is None:
            continue
        if a.get_name() == key or str(a.get_process_id()) == key:
            return a
    raise SystemExit(f"no app {key!r}; have: {[a.get_name() for a in apps() if a]}")


def node_id(n):
    try:
        return n.get_accessible_id() or ""
    except Exception:
        return ""


def walk(n, depth=0, path="0"):
    yield n, depth, path
    try:
        cnt = n.get_child_count()
    except Exception:
        return
    for i in range(cnt):
        c = n.get_child_at_index(i)
        if c is not None:
            yield from walk(c, depth + 1, f"{path}.{i}")


def describe(n, depth=None):
    st = n.get_state_set()
    states = [s.value_nick for s in Atspi.StateType.__enum_values__.values() if st.contains(s)] if False else \
        [Atspi.StateType(i).value_nick for i in range(Atspi.StateType.LAST_DEFINED) if st.contains(Atspi.StateType(i))]
    r = {"id": node_id(n), "role": ROLE(n), "name": n.get_name()}
    if depth is not None:
        r["depth"] = depth
    keep = {"focused", "focusable", "checked", "pressed", "selected", "editable", "sensitive", "showing", "visible"}
    r["states"] = [s for s in states if s in keep]
    try:
        e = n.get_extents(Atspi.CoordType.WINDOW)
        r["bounds"] = [e.x, e.y, e.width, e.height]
    except Exception:
        pass
    try:
        ai = n.get_action_iface()
        if ai:
            r["actions"] = [Atspi.Action.get_action_name(n, i) for i in range(Atspi.Action.get_n_actions(n))]
    except Exception:
        pass
    return r


def text_of(n):
    if not n.get_text_iface():
        return None
    return Atspi.Text.get_text(n, 0, Atspi.Text.get_character_count(n))


def by_id(app, key):
    for n, _, path in walk(app):
        if node_id(n) == key:
            return n
    raise SystemExit(f"no node with id {key!r}")


def main():
    cmd, *a = sys.argv[1:]
    t0 = time.monotonic()
    if cmd == "apps":
        for x in apps():
            if x:
                print(x.get_name(), x.get_process_id())
        return
    app = find_app(a[0]) if a else apps()[-1]
    if cmd == "tree":
        for n, d, _ in walk(app):
            if n.get_state_set().contains(Atspi.StateType.SHOWING) or d < 2:
                print(json.dumps(describe(n, d), ensure_ascii=False))
    elif cmd == "get":
        n = by_id(app, a[1])
        r = describe(n)
        r["text"] = text_of(n)
        print(json.dumps(r, ensure_ascii=False))
    elif cmd == "click":
        n = by_id(app, a[1])
        ai = n.get_action_iface()
        if not ai or ai.get_n_actions() == 0:
            raise SystemExit("node has no action")
        ok = ai.do_action(0)
        print(json.dumps({"ok": ok, "action": Atspi.Action.get_action_name(n, 0), "ms": round((time.monotonic() - t0) * 1000, 1)}))
    elif cmd == "set-text":
        n = by_id(app, a[1])
        et = n.get_editable_text_iface()
        if not et:
            raise SystemExit("node has no editable text")
        ok = et.set_text_contents(a[2])
        print(json.dumps({"ok": ok, "text": text_of(n), "ms": round((time.monotonic() - t0) * 1000, 1)}, ensure_ascii=False))
    elif cmd == "focus":
        n = by_id(app, a[1])
        print(json.dumps({"ok": n.get_component_iface().grab_focus()}))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
