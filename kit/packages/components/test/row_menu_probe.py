import json, os, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from driving import click, key, wait_for
from kitapp import App, centre, pointer
from reading import focused
from row_menu import closed, opened, secondary_on


def record(a, name, act, ids):
    a.inspect.idle(5)
    a.inspect.call("lists", record=True)
    act()
    closed(a)
    time.sleep(0.8)
    a.inspect.idle(5)
    frames = (a.inspect.call("lists", record=False) or {}).get("drawn", [])
    runs = []
    for f in frames:
        n = f["nodes"]
        seen = json.dumps([[n[i]["fill"], n[i]["shown"]] if i in n else None for i in ids] + [[v["id"] for v in f["focusVisible"]]])
        if runs and runs[-1][1] == seen:
            runs[-1][0] += 1
        else:
            runs.append([1, seen])
    print(f"== {name}: {len(frames)} frames; nodes {ids}; focused after {focused(a)}")
    for c, s in runs:
        print(f"   {c:3d} x {s}")


def item(a, menu):
    def go():
        x, y = centre(a, f"{menu}-act")
        pointer("move", int(x), int(y))
        pointer("down"); time.sleep(0.1); pointer("up")
    return go


def main():
    for bundle, list_id, sel, other, setup in (("rowMenu", "t", "t-r1", "t-r5", None), ("rowMenuSidebar", "sb", "sb-home", "sb-projects", None),
                                               ("rowMenuSidebar", "sb", "sb-home", "sb-projects", "do-variant")):
        a = App(bundle=os.path.join(HERE, "app", "dist", bundle + ".mjs"), size="460x620", n=0, painter="cpu", cwd=KIT,
                env={"KIT_WATCH_DRAWN": "t,t-r*,sb,sb-home,sb-projects"})
        try:
            a.wait_first_frame(30); a.wait_sockets(); a.inspect.idle(5)
            if setup:
                a.inspect.act(setup); time.sleep(0.5)
            click(a, sel)
            ids = [list_id, sel, other]
            for target in (other, sel):
                for way in ("click", "return", "escape"):
                    act = {"click": item(a, "area-menu"), "return": lambda: (key("Down"), key("Return")), "escape": lambda: key("Escape")}[way]
                    secondary_on(a, target); opened(a); time.sleep(0.3)
                    record(a, f"{bundle} {setup} menu on {target}, {way}", act, ids)
        finally:
            a.stop()


main()
