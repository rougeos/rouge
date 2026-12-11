#!/usr/bin/env python3
"""Read a GPUI app's semantic tree over AT-SPI and act on controls by their author id.

    a11yctl.py enable                    turn on accessibility on the session bus
    a11yctl.py tree [--app NAME] [--all] print the tree as JSON (interactive nodes, or --all)
    a11yctl.py click ID                  AT-SPI Action "click" on the node whose AccessibleId is ID
    a11yctl.py focus ID                  AT-SPI Component.GrabFocus
    a11yctl.py set ID TEXT               set a text field's value: AT-SPI EditableText if the
                                         node has it, else the app's agent endpoint (agent.rs)
    a11yctl.py agent JSON                send one raw request to the app's agent endpoint

The tree comes from GPUI's AccessKit tree through accesskit_unix (AT-SPI); nothing here
reads pixels or synthesises input.
"""
import json
import os
import socket
import sys
import time

Atspi = None


def _atspi():
    global Atspi
    if Atspi is None:
        import gi

        gi.require_version("Atspi", "2.0")
        from gi.repository import Atspi as A

        Atspi = A
    return Atspi

INTERACTIVE = {"push button", "toggle button", "check box", "entry", "text", "page tab", "list item", "spin button", "switch", "radio button", "link", "menu item", "combo box"}
APP = "gpui-spike-demo"


def enable():
    os.system(
        "dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus "
        "org.freedesktop.DBus.Properties.Set string:org.a11y.Status string:IsEnabled variant:boolean:true >/dev/null"
    )


def find_app(name=None):
    desktop = Atspi.get_desktop(0)
    apps = []
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is None:
            continue
        apps.append(app)
    if name:
        for app in apps:
            if (app.get_name() or "") == name:
                return app
    # Otherwise the most recent app with a frame.
    return apps[-1] if apps else None


def node_json(acc, depth, all_nodes):
    role = acc.get_role_name()
    out = {"role": role, "name": acc.get_name() or ""}
    try:
        aid = acc.get_accessible_id()
        if aid:
            out["id"] = aid
    except Exception:
        pass
    desc = acc.get_description()
    if desc:
        out["description"] = desc
    states = acc.get_state_set()
    flags = [s for s in ("focused", "focusable", "selected", "checked", "editable", "enabled", "showing") if states.contains(getattr(Atspi.StateType, s.upper()))]
    out["states"] = flags
    text = acc.get_text_iface() if hasattr(acc, "get_text_iface") else None
    try:
        t = acc.get_text()
        if t is not None:
            n = Atspi.Text.get_character_count(acc)
            out["text"] = Atspi.Text.get_text(acc, 0, n)
            out["caret"] = Atspi.Text.get_caret_offset(acc)
    except Exception:
        pass
    try:
        v = acc.get_value()
        if v is not None:
            out["value"] = Atspi.Value.get_current_value(acc)
    except Exception:
        pass
    try:
        a = acc.get_action()
        if a is not None:
            out["actions"] = [Atspi.Action.get_action_name(acc, i) for i in range(Atspi.Action.get_n_actions(acc))]
    except Exception:
        pass
    try:
        e = Atspi.Component.get_extents(acc, Atspi.CoordType.WINDOW)
        out["bounds"] = [e.x, e.y, e.width, e.height]
    except Exception:
        pass
    try:
        out["editable_text"] = acc.get_editable_text() is not None
    except Exception:
        pass
    kids = []
    for i in range(acc.get_child_count()):
        c = acc.get_child_at_index(i)
        if c is not None:
            kids.append(node_json(c, depth + 1, all_nodes))
    if kids:
        out["children"] = kids
    return out


def flatten(n, acc_out, path=""):
    if "id" in n or n["role"] in INTERACTIVE:
        flat = {k: v for k, v in n.items() if k != "children"}
        acc_out.append(flat)
    for c in n.get("children", []):
        flatten(c, acc_out)


def walk_find(acc, ident):
    try:
        if acc.get_accessible_id() == ident:
            return acc
    except Exception:
        pass
    for i in range(acc.get_child_count()):
        c = acc.get_child_at_index(i)
        if c is not None:
            r = walk_find(c, ident)
            if r is not None:
                return r
    return None


def agent(req, app="demo"):
    path = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "gpui-spike-agent", f"{app}.sock")
    s = socket.socket(socket.AF_UNIX)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    return json.loads(data)


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    cmd = args[0]
    app_name = APP
    if "--app" in args:
        app_name = args[args.index("--app") + 1]
    if cmd == "enable":
        enable()
        return 0
    if cmd == "agent":
        print(json.dumps(agent(json.loads(args[1])), indent=2, ensure_ascii=False))
        return 0
    _atspi()
    app = find_app(app_name)
    if app is None:
        print(json.dumps({"error": "app not found on the AT-SPI bus"}))
        return 1
    if cmd == "tree":
        t0 = time.monotonic()
        tree = node_json(app, 0, "--all" in args)
        ms = (time.monotonic() - t0) * 1000
        if "--all" in args:
            print(json.dumps(tree, indent=2, ensure_ascii=False))
        else:
            flat = []
            flatten(tree, flat)
            print(json.dumps({"app": app.get_name(), "read_ms": round(ms, 1), "nodes": flat}, indent=2, ensure_ascii=False))
        return 0
    ident = args[1]
    node = walk_find(app, ident)
    if node is None:
        print(json.dumps({"ok": False, "error": f"no node with id {ident}"}))
        return 1
    if cmd == "click":
        names = [Atspi.Action.get_action_name(node, i) for i in range(Atspi.Action.get_n_actions(node))]
        idx = names.index("click") if "click" in names else 0
        ok = Atspi.Action.do_action(node, idx)
        print(json.dumps({"ok": bool(ok), "via": "AT-SPI Action", "action": names[idx] if names else None}))
    elif cmd == "focus":
        ok = Atspi.Component.grab_focus(node)
        print(json.dumps({"ok": bool(ok), "via": "AT-SPI Component.GrabFocus"}))
    elif cmd == "set":
        text = args[2]
        if node.get_editable_text() is not None:
            ok = Atspi.EditableText.set_text_contents(node, text)
            print(json.dumps({"ok": bool(ok), "via": "AT-SPI EditableText"}))
        else:
            r = agent({"op": "set_value", "id": ident, "value": text})
            r["via"] = "agent endpoint (AccessKit's AT-SPI adapter has no EditableText)"
            print(json.dumps(r, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
