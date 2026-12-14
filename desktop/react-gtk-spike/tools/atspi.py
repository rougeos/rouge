#!/usr/bin/env python3
"""Read and drive a running GTK 4 app from outside, through AT-SPI (the accessibility bus that
screen readers use), plus real pointer and keyboard input through sway's seat commands.

    tools/atspi.py tree [--pid PID]                 the app's accessibility tree as JSON
    tools/atspi.py find ID [--pid PID]              one node by stable id
    tools/atspi.py act ID [ACTION]                  AT-SPI action by id (default: the first)
    tools/atspi.py settext ID TEXT                  set an editable field's text by id
    tools/atspi.py focus ID                         give a widget keyboard focus by id
    tools/atspi.py click ID                         real pointer click at the widget's centre
    tools/atspi.py clickxy X Y                      real pointer click at screen coordinates
    tools/atspi.py type TEXT                        real key presses (wtype, Wayland virtual keyboard)
    tools/atspi.py key NAME                         one key, e.g. Return, BackSpace

The stable id is the GTK widget name (`name` prop in JSX), which GTK 4 exports over AT-SPI as
the accessible id (org.a11y.atspi.Accessible.AccessibleId). Run inside the sway session
(tools/run.sh). Every call has its own timeout.
"""
import json, os, subprocess, sys, time
import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

Atspi.set_timeout(2000, 5000)


def apps(pid=None):
    desk = Atspi.get_desktop(0)
    out = []
    for i in range(desk.get_child_count()):
        a = desk.get_child_at_index(i)
        if a is None:
            continue
        try:
            apid = a.get_process_id()
        except Exception:
            continue
        if pid is None or apid == pid:
            out.append(a)
    return out


def node(acc, depth=0, maxdepth=60):
    d = {"role": acc.get_role_name()}
    try:
        aid = acc.get_accessible_id()
    except Exception:
        aid = None
    if aid:
        d["id"] = aid
    name = acc.get_name()
    if name:
        d["name"] = name
    desc = acc.get_description()
    if desc:
        d["description"] = desc
    try:
        st = acc.get_state_set()
        states = [Atspi.StateType(s).value_nick for s in st.get_states()]
        keep = {"focused", "checked", "selected", "editable", "sensitive", "showing", "pressed", "expanded"}
        d["states"] = sorted(s for s in states if s in keep)
    except Exception:
        pass
    try:
        comp = acc.get_component_iface()
        if comp:
            r = comp.get_extents(Atspi.CoordType.WINDOW)
            d["bounds"] = [r.x, r.y, r.width, r.height]
    except Exception:
        pass
    try:
        ai = acc.get_action_iface()
        if ai:
            d["actions"] = [Atspi.Action.get_action_name(acc, i) for i in range(Atspi.Action.get_n_actions(acc))]
    except Exception:
        pass
    try:
        if acc.get_text_iface():
            d["text"] = Atspi.Text.get_text(acc, 0, -1)
    except Exception as e:
        d["textError"] = str(e)
    if acc.get_editable_text_iface() if hasattr(acc, "get_editable_text_iface") else False:
        d["editableText"] = True
    if depth < maxdepth:
        kids = []
        for i in range(acc.get_child_count()):
            c = acc.get_child_at_index(i)
            if c is not None:
                kids.append(node(c, depth + 1, maxdepth))
        if kids:
            d["children"] = kids
    return d


def walk(acc):
    yield acc
    for i in range(acc.get_child_count()):
        c = acc.get_child_at_index(i)
        if c is not None:
            yield from walk(c)


def find(ident, pid=None):
    for a in apps(pid):
        for acc in walk(a):
            try:
                if acc.get_accessible_id() == ident:
                    return acc
            except Exception:
                pass
    return None


def sway(*cmd):
    subprocess.run(["swaymsg", *cmd], check=True, timeout=10, capture_output=True)


VP = "/tmp/rgtk-vp.fifo"


def vp(*lines):
    """Send commands to the persistent virtual pointer (tools/vp.sh). Headless sway has no
    pointer device of its own, and one-shot tools (wlrctl) remove theirs before a client can
    bind it, so `swaymsg seat cursor` clicks never reach the app."""
    fd = os.open(VP, os.O_WRONLY | os.O_NONBLOCK)
    try:
        os.write(fd, ("".join(l + "\n" for l in lines)).encode())
    finally:
        os.close(fd)
    time.sleep(0.05)


def clickxy(x, y):
    vp(f"move {x} {y}")
    time.sleep(0.03)
    vp("click")


def main():
    a = sys.argv[1:]
    pid = None
    if "--pid" in a:
        i = a.index("--pid")
        pid = int(a[i + 1])
        del a[i:i + 2]
    cmd = a[0]
    t0 = time.monotonic()
    if cmd == "tree":
        print(json.dumps([node(x) for x in apps(pid)], ensure_ascii=False, indent=1))
    elif cmd == "find":
        acc = find(a[1], pid)
        print(json.dumps(node(acc, maxdepth=0) if acc else None, ensure_ascii=False))
    elif cmd == "act":
        acc = find(a[1], pid)
        if not acc:
            sys.exit(f"no node {a[1]}")
        ai = acc.get_action_iface()
        names = [ai.get_action_name(i) for i in range(ai.get_n_actions())]
        idx = names.index(a[2]) if len(a) > 2 else 0
        ok = ai.do_action(idx)
        print(json.dumps({"id": a[1], "action": names[idx], "ok": ok, "ms": round((time.monotonic() - t0) * 1000, 1)}))
    elif cmd == "settext":
        acc = find(a[1], pid)
        if not acc:
            sys.exit(f"no node {a[1]}")
        # GTK 4 puts the editable text on the entry's inner text node.
        target = None
        for x in walk(acc):
            if x.get_editable_text_iface() if hasattr(x, "get_editable_text_iface") else None:
                target = x
                break
        if target is None:
            print(json.dumps({"id": a[1], "ok": False, "error": "no EditableText interface"}))
            sys.exit(1)
        ok = target.get_editable_text_iface().set_text_contents(a[2])
        print(json.dumps({"id": a[1], "ok": ok, "ms": round((time.monotonic() - t0) * 1000, 1)}))
    elif cmd == "focus":
        acc = find(a[1], pid)
        ok = acc.get_component_iface().grab_focus()
        print(json.dumps({"id": a[1], "ok": ok}))
    elif cmd == "click":
        acc = find(a[1], pid)
        if not acc:
            sys.exit(f"no node {a[1]}")
        r = acc.get_component_iface().get_extents(Atspi.CoordType.WINDOW)
        # Windows are floating at 0,0 with no border (session.sh), so window = screen coordinates.
        clickxy(r.x + r.width / 2, r.y + r.height / 2)
        print(json.dumps({"id": a[1], "at": [r.x + r.width // 2, r.y + r.height // 2]}))
    elif cmd == "clickxy":
        clickxy(float(a[1]), float(a[2]))
    elif cmd == "scroll":  # scroll X Y STEPS: wheel steps at a point (positive: down)
        vp(f"move {a[1]} {a[2]}")
        for _ in range(abs(int(a[3]))):
            vp(f"scroll {15 if int(a[3]) > 0 else -15}")
    elif cmd == "type":
        # wtype makes a new virtual keyboard per call; GTK binds it a moment later, so the first
        # key would be lost without the leading sleep.
        subprocess.run(["wtype", "-s", "200", a[1]], check=True, timeout=20)
    elif cmd == "key":
        subprocess.run(["wtype", "-s", "200", "-k", a[1]], check=True, timeout=10)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
