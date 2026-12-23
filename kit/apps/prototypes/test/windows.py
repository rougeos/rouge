#!/usr/bin/env python3
"""The Files and Messages prototypes as windows of their own (T304): each started as it ships, from
its own folder with the command line of its package.json's `start` script (so from its own
declaration), in the headless session, its tree read through the inspect interface:

- it opens: the frame fills the window, as the app's own window (no drawn lights), with the app's
  id and name read back from the compositor;
- it states the minimum size its declaration gives (`kit.minSize`) to the compositor
  (xdg_toplevel.set_min_size, read from the Wayland client's own log);
- it is made its minimum size, a middle size and full screen by the compositor, and at each
  re-lays out without a fault: the frame fills the window, nothing outside a list is drawn outside
  the window, nothing inside a list is drawn across its width, the controls named below are all
  drawn and none overlaps another, and the window's title and the parts named below keep their
  room.

Linux, in the headless session, after apps/prototypes/test/behaviour.sh --build-only:

    python3 apps/prototypes/test/windows.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shlex, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, find, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from behaviour import walk  # noqa: E402

# A middle size, between the minimum and the session's display (1920x1080 at scale 1).
MIDDLE = (1280, 800)
# Roles whose content scrolls: what is in them may lie beyond them along the scroll, not across it.
SCROLLS = ("scroll",)


def start_args(folder):
    """The `start` script's options after the bundle, as shipped. The window's size and title bar
    are the declaration's (`kit.size`, `kit.titleBar`), as the shipped start reads them: kitapp's
    App is given no `--size`."""
    script = json.load(open(os.path.join(folder, "package.json")))["scripts"]["start"]
    args = shlex.split(script)
    return args[args.index("--bundle") + 2:]


def sway(*a):
    return subprocess.run(["swaymsg", *a], capture_output=True, text=True, timeout=5).stdout


def view_of(pid):
    stack = [json.loads(sway("-t", "get_tree"))]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid:
            return n
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return {}


def settle(a):
    time.sleep(0.6)
    a.inspect.idle(5)
    time.sleep(0.3)


def faults(tree, w, h):
    """What is drawn where it should not be: outside the window (outside every list), or across a
    list's width (inside one). A node of no size shows nothing and is left out."""
    out = []

    def visit(n, scroll):
        b = n.get("bounds") or [0, 0, 0, 0]
        if b[2] > 0 and b[3] > 0:
            label = n.get("id") or n.get("label") or n.get("role")
            if scroll is None:
                if b[0] < -0.5 or b[1] < -0.5 or b[0] + b[2] > w + 0.5 or b[1] + b[3] > h + 0.5:
                    out.append([label, b])
            elif b[0] < scroll[0] - 0.5 or b[0] + b[2] > scroll[0] + scroll[2] + 0.5:
                out.append([label, b, "across the list", scroll])
        inner = b if n.get("role") in SCROLLS else scroll
        for c in n.get("children", []):
            visit(c, inner)

    visit(tree, None)
    return out


def overlaps(tree, ids):
    """The parts named that are drawn, and any two of them that overlap."""
    parts = [(id, (find(tree, id) or {}).get("bounds")) for id in ids]
    shown = [(id, b) for id, b in parts if b and b[2] > 0 and b[3] > 0]
    cross = lambda a, b: a[0] + a[2] > b[0] + 0.5 and b[0] + b[2] > a[0] + 0.5 and a[1] + a[3] > b[1] + 0.5 and b[1] + b[3] > a[1] + 0.5
    over = [[x, y] for i, (x, a) in enumerate(shown) for y, b in shown[i + 1:] if cross(a, b)]
    return over, len(shown)


def width(tree, id):
    return ((find(tree, id) or {}).get("bounds") or [0, 0, 0, 0])[2]


def declared_minimum(folder, bundle, size, args, n):
    """The minimum the window states to the compositor, from the Wayland client's own log."""
    a = App(bundle=bundle, size=size, n=n, cwd=folder, env={"WAYLAND_DEBUG": "client"}, args=args)
    try:
        a.wait_first_frame()
    finally:
        a.stop()
    sent = re.findall(r"xdg_toplevel[@#]\d+\.set_min_size\((\d+), (\d+)\)", open(a.err_path, errors="replace").read())
    return [tuple(map(int, s)) for s in sent]


def run(name, apart, title, keeps):
    """`apart`: the controls that must all be drawn, none over another; `title`: the window's
    title, as wide at every size as when it opens; `keeps`: (id, least width) for parts that must
    keep their room."""
    folder = os.path.join(KIT, "apps", "prototypes", name)
    decl = json.load(open(os.path.join(folder, "package.json")))["kit"]
    bundle = os.path.join(folder, "dist", "app.mjs")
    args = start_args(folder)
    minimum = tuple(decl["minSize"])
    sent = declared_minimum(folder, bundle, None, args, 1)
    check(f"prototype-windows.{name}.states-minimum", sent and sent[-1] == minimum, {"set_min_size": sent, "declared": minimum})

    a = App(bundle=bundle, size=None, n=0, cwd=folder, args=args)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        v = view_of(a.p.pid)
        tree = a.tree()
        frame = find(tree, name) or {}
        w, h = decl["size"]
        check(f"prototype-windows.{name}.opens", v.get("app_id") == decl["id"] and v.get("name") == decl["name"]
              and frame.get("role") == "window" and frame.get("bounds") == [0, 0, w, h] and find(tree, f"{name}-close") is None,
              {"app id": v.get("app_id"), "title": v.get("name"), "frame": [frame.get("role"), frame.get("bounds")],
               "drawn lights": find(tree, f"{name}-close") is not None})
        title_w = width(tree, title)
        crit = f"[pid={a.p.pid}]"
        sway(crit, "floating", "enable")
        for label, cmd in (("minimum", ("resize", "set", "width", str(minimum[0]), "px", "height", str(minimum[1]), "px")),
                           ("middle", ("resize", "set", "width", str(MIDDLE[0]), "px", "height", str(MIDDLE[1]), "px")),
                           ("full-screen", ("fullscreen", "enable"))):
            sway(crit, *cmd)
            settle(a)
            r = window_rect(a.p.pid)
            tree = a.tree()
            frame = (find(tree, name) or {}).get("bounds")
            bad = faults(tree, r["width"], r["height"])
            over, count = overlaps(tree, apart)
            room = {id: width(tree, id) for id, _ in keeps}
            check(f"prototype-windows.{name}.{label}.fills", frame == [0, 0, r["width"], r["height"]], {"window": [r["width"], r["height"]], "frame": frame})
            check(f"prototype-windows.{name}.{label}.nothing-outside", not bad, {"faults": len(bad), "first": bad[:4]})
            check(f"prototype-windows.{name}.{label}.controls-apart", count == len(apart) and not over, {"drawn": f"{count} of {len(apart)}", "overlapping": over})
            check(f"prototype-windows.{name}.{label}.room", abs(width(tree, title) - title_w) < 0.5 and all(room[id] >= least for id, least in keeps),
                  {"title": [width(tree, title), title_w], "widths": room, "least": dict(keeps)})
        sway(crit, "fullscreen", "disable")
    finally:
        a.stop()


def main():
    # Files: the toolbar's items; the table's Name column keeps room for a name beside its icon,
    # the sidebar its width.
    run("files", ["files-navigation", "files-title", "files-view", "files-new-folder", "files-share", "files-search", "files-table-header"],
        "files-title", [("files-table-h-name", 160), ("files-sidebar", 200)])
    # Messages: New Message, the search, the list, the conversation's name, the field and Send; the
    # thread keeps at least 320 (a bubble's line, inside the thread's insets, under its widest),
    # the list its width.
    run("messages", ["messages-compose", "messages-search", "messages-list", "messages-header-title", "messages-field", "messages-send"],
        "messages-header-title", [("messages-thread", 320), ("messages-list", 280)])
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
