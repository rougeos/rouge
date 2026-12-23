#!/usr/bin/env python3
"""How a closed menu leaves (T760; docs/overlays.md, "Leaving"), with the session's real pointer and
keyboard, read from drawn frames of test/app/menuExit.tsx (the backend's frame recorder,
KIT_WATCH_DRAWN, read through the inspect request `lists`).

- `menu-exit.fades.<what>`: a menu closed by a choice, by Escape, by a press outside and by the
  window losing the focus, a select and a context menu closed by a choice, a menu with its submenu,
  and a menu whose choice opens a dialog: whole in the first frame that draws it; once closed, gone from the tree at once while
  frames still draw it leaving, less and less opaque, shrinking toward 96%; then not drawn.
  Printed: how long after its first leaving frame it is at half strength, and gone.
- `menu-exit.stays`: a select's list, closed by the choice of another row, is drawn where it was open
  until it is gone, though the button's word and the row the next list lies by have changed. The next
  list is opened too, and has to lie elsewhere.
- `menu-exit.joined`: a menu and its submenu that leave together overlap in every frame.
- `menu-exit.press-behind`: a row over a button is pressed, then the same place again at once: the
  second press reaches the button, while the menu is still drawn.
- `menu-exit.keys-at-once`: a context menu closed by Escape, a letter typed as soon as the menu is
  out of the tree: it goes to the field that had the focus, while the menu is still drawn.
- `menu-exit.second-right-click`: a context menu closed by a press elsewhere, and opened there at
  once: the second opens whole, while the first was still leaving.
- `menu-exit.replaced.pointer`, `.keys`: along a menu bar, no frame draws two menus; `.submenu`: a
  submenu the pointer opened, taken over by the keyboard, leaves nothing fading under the new one.
- `menu-exit.under.same-batch`, `.next-batch`: an overlay that leaves is drawn under the one that
  opens in its batch, or in a later one, and goes on fading beside it (a picture of two plain
  overlays, the first with a slow fade).
- `menu-exit.with-its-page`: an overlay removed with the element it is in goes at once, where the
  same one removed by itself fades.
- `menu-exit.popover`: a popover fades in as it grows from 96%, about the same middle from its
  first frame to its last, and leaves as a menu does.
- `menu-exit.reduced`: with reduced motion a menu fades where it is, at its size.
- `menu-exit.settled`: 0.6 s after a menu has closed, the window's picture is the one from before any
  had opened, byte for byte.

UNJUDGED, not a pass: the machine drew too few frames of the fade to see what is asked.

    python3 menu_exit.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, blurred, find, pointer, window_rect  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "menu-exit")
MENU, SUBMENU = "menu-menu", "menu-menu-more-menu"
WATCH = [MENU, SUBMENU, "ctx-menu", "sel-list", "pop", "bar-file-menu", "bar-edit-menu", "ask-menu", "plain-red", "plain-paged"]
# Seen at all: drawn at more than this share of its strength.
SEEN = 0.02
failures = []


def check(name, ok, seen):
    print(f"{'PASS' if ok else 'FAIL'} {name}" + ("" if ok else f": {json.dumps(seen)}"), flush=True)
    if not ok:
        failures.append(name)


def unjudged(name, why, seen):
    print(f"UNJUDGED {name}: not judged ({why}) {json.dumps(seen)}", flush=True)


def wait(pred, timeout=3.0):
    end = time.time() + timeout
    while time.time() < end:
        v = pred()
        if v:
            return v
        time.sleep(0.005)
    return pred()


class Window:
    """The app, its elements' places from when nothing was open (an open menu has the tree to
    itself), and the pointer in the window's points."""

    def __init__(self, a):
        self.a = a
        tree = a.tree()
        self.places = {id: find(tree, id)["bounds"] for id in ("menu", "ask", "sel", "pop-trigger", "count", "ctx-target", "name", "bar-file", "bar-edit", "plain-at")}

    def has(self, id):
        return find(self.a.tree(), id) is not None

    def out(self, name):
        label = (find(self.a.tree(), f"out-{name}") or {}).get("label") or ""
        return label.split("=", 1)[1] if "=" in label else None

    def middle(self, id):
        b = self.places.get(id) or wait(lambda: find(self.a.tree(), id))["bounds"]
        return b[0] + b[2] / 2, b[1] + b[3] / 2

    def move(self, x, y):
        o = window_rect(self.a.p.pid)
        pointer("move", int(o["x"] + x), int(o["y"] + y))

    def click(self, id):
        self.move(*self.middle(id))
        pointer("click")

    def right_click(self, x, y):
        self.move(x, y)
        pointer("rclick")

    def key(self, *args):
        subprocess.run(["wtype", *args], check=True, timeout=10)

    def settle(self):
        self.a.inspect.idle(5)
        time.sleep(0.3)

    def record(self, act, after=0.7):
        """The frames drawn while `act` runs and for `after` seconds, a list of (ms, {id: node}),
        the last one settled; and when the window took each press of the pointer."""
        self.a.inspect.call("lists", record=True)
        time.sleep(0.03)
        act()
        time.sleep(after)
        self.a.inspect.idle(5)
        self.a.inspect.present()
        run = self.a.inspect.call("lists", record=False)
        return [(f["at"], f["nodes"]) for f in run.get("drawn") or []], [b["at"] for b in run.get("buttons") or [] if b["down"]]

    def picture(self, name):
        from PIL import Image
        path = os.path.join(OUT, name)
        self.a.inspect.call("snapshot", path=path)
        return Image.open(path).convert("RGB")


def drawn(frames, id):
    """The frames that draw `id`: (ms, its node)."""
    return [(t, f[id]) for t, f in frames if id in f]


def left(frames, id, is_reduced=False):
    """What the frames say of `id` leaving, and whether there are enough of them to say it."""
    going = [(t, n) for t, n in drawn(frames, id) if n["exiting"]]
    if not going:
        return {"ok": False, "judged": True, "frames": []}
    t0 = going[0][0]
    rows = [[round(t - t0), round(n["opacity"], 3), round(n["scale"], 4)] for t, n in going]
    pairs = list(zip(rows, rows[1:]))
    falls = all(b[1] <= a[1] + 0.001 for a, b in pairs)
    if is_reduced:
        size = all(abs(r[2] - 1) < 0.0005 for r in rows)
    else:
        # Smaller and smaller, and at the end near the 96% the standard's exit goes to.
        size = all(b[2] <= a[2] + 0.0005 for a, b in pairs) and 0.9595 <= rows[-1][2] <= 0.97
    is_gone = id not in frames[-1][1]
    return {"ok": falls and size and is_gone, "judged": len([r for r in rows if r[1] > SEEN]) >= 3, "falls": falls, "size": size, "gone at the end": is_gone,
            "half_ms": next((r[0] for r in rows if r[1] <= 0.5), None), "gone_ms": next((r[0] for r in rows if r[1] <= 0.05), None), "frames": rows}


def is_whole(frames, id):
    """Whether the first frame that draws `id` draws it whole."""
    first = drawn(frames, id)
    return bool(first) and first[0][1]["opacity"] > 0.999 and abs(first[0][1]["scale"] - 1) < 0.0005


def judge(name, ids, opened, closed, in_tree, is_reduced=False):
    whole = {id: is_whole(opened, id) for id in ids}
    seen = {id: left(closed, id, is_reduced) for id in ids}
    print(f"MEASURE {name}: " + json.dumps({id: [s.get("half_ms"), s.get("gone_ms")] for id, s in seen.items()}) + " [ms to half strength, to 5%]", flush=True)
    said = {"whole in the first frame": whole, "in the tree after the close": in_tree, "leaving": seen}
    if all(whole.values()) and not in_tree and not all(s["judged"] for s in seen.values()):
        unjudged(name, "too few frames of the fade", said)
    else:
        check(name, all(whole.values()) and not in_tree and all(s["ok"] for s in seen.values()), said)


def close(w, ids, act):
    """The frames from `act`, which closes the overlays `ids`, and whether the tree still held one
    once any was drawn leaving: the time a fade takes is over long before the wait ends."""
    left_tree = []

    def closing():
        act()
        t = time.time()
        wait(lambda: not any(w.has(i) for i in ids), 1)
        left_tree.append(round((time.time() - t) * 1000))
    frames, _ = w.record(closing)
    print(f"MEASURE menu-exit.closed: {ids[0]} out of the tree {left_tree[0]} ms after the input was sent", flush=True)
    return frames, any(w.has(i) for i in ids)


def stays(id, opened, closed, again):
    """The middle of `id` is the same in every frame that draws it, open or leaving. The choice made
    is another row, which the next list lies by (`again`): it lies elsewhere, or a list that followed
    its row would not have been seen to."""
    middle = lambda n: (n["rect"][0] + n["rect"][2] / 2, n["rect"][1] + n["rect"][3] / 2)  # noqa: E731
    leaving = len([1 for _, n in drawn(closed, id) if n["exiting"]])
    middles = [middle(n) for _, n in drawn(opened, id) + drawn(closed, id)]
    moved = max((abs(m[i] - middles[0][i]) for m in middles for i in (0, 1)), default=None)
    apart = [abs(middle(n)[1] - middles[0][1]) for _, n in drawn(again, id)[-1:] if middles]
    print(f"MEASURE menu-exit.stays: {leaving} leaving frames, moved by {moved} points at most; the next list lies {apart} points away", flush=True)
    check("menu-exit.stays", leaving > 0 and moved <= 0.5 and bool(apart) and apart[0] > 5,
          {"middles": [[round(v, 2) for v in m] for m in middles], "leaving frames": leaving, "the next list": apart})


def fades(w):
    x, y = w.places["ctx-target"][:2]
    cases = [
        ("choice", MENU, lambda: w.click("menu"), lambda: w.click(f"{MENU}-one")),
        ("escape", MENU, lambda: w.click("menu"), lambda: w.key("-k", "Escape")),
        ("press-outside", MENU, lambda: w.click("menu"), lambda: (w.move(700, 490), pointer("click"))),
        ("select", "sel-list", lambda: w.click("sel"), lambda: w.click("sel-list-small")),
        ("context", "ctx-menu", lambda: w.right_click(x + 20, y + 10), lambda: w.click("ctx-menu-two")),
    ]
    for name, id, open_, act in cases:
        w.settle()
        opened, _ = w.record(open_, 0.3)
        closed, in_tree = close(w, [id], act)
        judge(f"menu-exit.fades.{name}", [id], opened, closed, in_tree)
        if name == "select":
            # Small, the first row: the next list lies lower. By the last one it would lie higher,
            # where the window's edge holds it in place.
            w.settle()
            again, _ = w.record(open_, 0.3)
            w.key("-k", "Escape")
            wait(lambda: not w.has(id))
            stays(id, opened, closed, again)

    w.settle()
    opened, _ = w.record(lambda: w.click("menu"), 0.3)
    w.a.inspect.call("lists", record=True)
    with blurred():
        wait(lambda: not w.has(MENU), 2)
        in_tree = w.has(MENU)
        time.sleep(0.6)
        w.a.inspect.idle(5)
        w.a.inspect.present()
        run = w.a.inspect.call("lists", record=False)
    judge("menu-exit.fades.focus-lost", [MENU], opened, [(f["at"], f["nodes"]) for f in run["drawn"]], in_tree)


def submenu(w):
    w.settle()
    w.click("menu")
    both = [MENU, SUBMENU]
    opened, _ = w.record(lambda: w.move(*w.middle(f"{MENU}-more")), 0.6)
    closed, in_tree = close(w, both, lambda: w.click(f"{SUBMENU}-inner"))
    judge("menu-exit.fades.submenu", both, opened, closed, in_tree)
    lap = [round(f[MENU]["rect"][0] + f[MENU]["rect"][2] - f[SUBMENU]["rect"][0], 2) for _, f in closed if all(i in f and f[i]["opacity"] > SEEN for i in both)]
    print(f"MEASURE menu-exit.joined: the points the two share, frame by frame {lap}", flush=True)
    check("menu-exit.joined", bool(lap) and min(lap) > 0, lap)


def dialog(w):
    w.settle()
    opened, _ = w.record(lambda: w.click("ask"), 0.3)
    closed, in_tree = close(w, ["ask-menu"], lambda: w.click("ask-menu-one"))
    if not w.has("dlg"):
        check("menu-exit.fades.dialog", False, "the choice opened no dialog")
        return
    judge("menu-exit.fades.dialog", ["ask-menu"], opened, closed, in_tree)
    w.key("-k", "Escape")
    wait(lambda: not w.has("dlg"))


def seen_at(frames, id, at):
    """How strongly `id` is drawn leaving in the last frame before `at` or the first after it."""
    near = [n["opacity"] for t, n in drawn(frames, id) if n["exiting"] and abs(t - at) <= 40]
    return round(max(near), 3) if near else None


def behind(w):
    """The input that comes at once after a close."""
    # A row over the button behind, and the same place again.
    w.settle()
    before = int(w.out("presses"))
    w.click("menu")
    wait(lambda: w.has(MENU))
    time.sleep(0.2)
    w.move(*w.middle("count"))
    frames, downs = w.record(lambda: (pointer("click"), wait(lambda: not w.has(MENU), 1), pointer("click")))
    fading = seen_at(frames, MENU, downs[1]) if len(downs) == 2 else None
    said = {"presses of the button": int(w.out("presses")) - before, "picked": w.out("picked"), "presses the window took": len(downs), "the menu's strength at the second": fading}
    print(f"MEASURE menu-exit.press-behind: {json.dumps(said)}", flush=True)
    if fading is None or fading <= SEEN:
        unjudged("menu-exit.press-behind", "the second press came after the fade", said)
    else:
        check("menu-exit.press-behind", said["presses of the button"] == 1, said)

    # Escape, then a letter for the field that had the focus.
    w.settle()
    w.click("name")
    x, y = w.places["ctx-target"][:2]
    w.right_click(x + 20, y + 10)
    wait(lambda: w.has("ctx-menu"))
    time.sleep(0.2)
    typed = []

    def act():
        w.key("-k", "Escape")
        wait(lambda: not w.has("ctx-menu"), 1)
        w.key("q")
        typed.append(time.time() * 1000)
    frames, _ = w.record(act)
    fading = seen_at(frames, "ctx-menu", typed[0])
    said = {"the field": w.out("name"), "the menu's strength when the letter had been typed": fading}
    print(f"MEASURE menu-exit.keys-at-once: {json.dumps(said)}", flush=True)
    if w.out("name") == "q" and (fading is None or fading <= SEEN):
        unjudged("menu-exit.keys-at-once", "the letter came after the fade", said)
    else:
        check("menu-exit.keys-at-once", w.out("name") == "q", said)

    # A second right-click elsewhere: the first press there closes, the next opens.
    w.settle()
    w.right_click(x + 20, y + 10)
    wait(lambda: w.has("ctx-menu"))
    time.sleep(0.2)
    first = find(w.a.tree(), "ctx-menu")["bounds"]
    w.move(x + 230, y + 90)
    frames, downs = w.record(lambda: (pointer("rclick"), wait(lambda: not w.has("ctx-menu"), 1), pointer("rclick")), 0.5)
    second = (find(w.a.tree(), "ctx-menu") or {}).get("bounds")
    going = [t for t, n in drawn(frames, "ctx-menu") if n["exiting"]]
    came = [(t, n) for t, n in drawn(frames, "ctx-menu") if not n["exiting"] and abs(n["rect"][0] - first[0]) > 100]
    said = {"first": first, "second": second, "frames of the first leaving": len(going), "the second's first frame": came[0][1] if came else None}
    check("menu-exit.second-right-click", bool(second) and abs(second[0] - first[0]) > 100 and bool(going) and bool(came) and came[0][1]["opacity"] > 0.999, said)
    w.key("-k", "Escape")


def replaced(w):
    menus = ["bar-file-menu", "bar-edit-menu"]

    def both(frames):
        return [[round(t), *(round(f[i]["opacity"], 3) for i in menus)] for t, f in frames if all(i in f and f[i]["opacity"] > 0.001 for i in menus)]
    for name, act in (("pointer", lambda: w.move(*w.middle("bar-edit"))), ("keys", lambda: w.key("-k", "Right"))):
        w.settle()
        w.click("bar-file")
        wait(lambda: w.has(menus[0]))
        time.sleep(0.2)
        frames, _ = w.record(act, 0.4)
        said = {"frames with both": both(frames), "frames of the first": len(drawn(frames, menus[0])), "frames of the second": len(drawn(frames, menus[1])), "the second whole at first": is_whole(frames, menus[1])}
        check(f"menu-exit.replaced.{name}", not said["frames with both"] and said["frames of the second"] > 0 and said["the second whole at first"], said)
        w.key("-k", "Escape")

    w.settle()
    w.click("menu")
    w.move(*w.middle(f"{MENU}-more"))
    wait(lambda: w.has(SUBMENU))
    time.sleep(0.2)
    frames, _ = w.record(lambda: w.key("-k", "Right"), 0.4)
    going = [[round(t), round(n["opacity"], 3)] for t, n in drawn(frames, SUBMENU) if n["exiting"]]
    check("menu-exit.replaced.submenu", not going and bool(drawn(frames, SUBMENU)), {"frames of the old one leaving": going, "frames": len(frames)})
    w.key("-k", "Escape")


def under(w):
    x, y = w.places["plain-at"][:2]
    for name in ("same-batch", "next-batch"):
        w.settle()
        w.a.action("plain-old")
        wait(lambda: w.has("plain-red"))
        time.sleep(0.2)
        if name == "next-batch":
            w.a.action("plain-none")
            wait(lambda: not w.has("plain-red"))
        w.a.action("plain-new")
        wait(lambda: w.has("plain-blue"))
        time.sleep(0.2)
        im = w.picture(f"under-{name}.png")
        over, beside = im.getpixel((int(x + 30), int(y + 30))), im.getpixel((int(x + 100), int(y + 100)))
        # The blue one whole where it lies over the red one, which is still seen beside it.
        check(f"menu-exit.under.{name}", over[2] > 240 and over[0] < 15 and beside[0] - beside[2] > 40, {"over": over, "beside": beside})
        w.a.action("plain-none")
        time.sleep(3)


def with_its_page(w):
    going = {}
    for name, opener in (("plain-red", "plain-old"), ("plain-paged", "plain-page")):
        w.settle()
        w.a.action(opener)
        wait(lambda: w.has(name))
        time.sleep(0.2)
        frames, _ = w.record(lambda: w.a.action("plain-none"), 0.4)
        going[name] = len([1 for _, n in drawn(frames, name) if n["exiting"]])
        time.sleep(3)
    # The one closed by itself is seen leaving: the recorder would have seen the other too.
    check("menu-exit.with-its-page", going["plain-red"] > 0 and going["plain-paged"] == 0, {"frames of each leaving": going})


def popover(w):
    w.settle()
    opened, _ = w.record(lambda: w.click("pop-trigger"), 0.7)
    rows = [[round(t - drawn(opened, "pop")[0][0]), round(n["opacity"], 3), round(n["scale"], 4)] for t, n in drawn(opened, "pop")]
    middles = [(n["rect"][0] + n["rect"][2] / 2, n["rect"][1] + n["rect"][3] / 2) for _, n in drawn(opened, "pop")]
    grows = bool(rows) and rows[0][1] < 0.5 and rows[0][2] < 0.99 and rows[-1][1:] == [1.0, 1.0] and all(b[1] >= a[1] - 0.001 for a, b in zip(rows, rows[1:]))
    stays = bool(middles) and all(abs(m[i] - middles[-1][i]) <= 0.6 for m in middles for i in (0, 1))
    closed, in_tree = close(w, ["pop"], lambda: w.key("-k", "Escape"))
    out = left(closed, "pop")
    print(f"MEASURE menu-exit.popover: in {rows}, out {out['frames']}", flush=True)
    check("menu-exit.popover", grows and stays and not in_tree and out["ok"], {"grows": grows, "stays": stays, "middles": middles[:3] + middles[-1:], "in the tree": in_tree, "leaving": out})


def reduced(w):
    w.a.inspect.call("reduced_motion", on=True)
    try:
        w.settle()
        opened, _ = w.record(lambda: w.click("menu"), 0.3)
        closed, in_tree = close(w, [MENU], lambda: w.click(f"{MENU}-one"))
        judge("menu-exit.reduced", [MENU], opened, closed, in_tree, is_reduced=True)
    finally:
        w.a.inspect.call("reduced_motion", on=None)


def settled(w):
    """The first to run: nothing has opened before the first picture. The focus is on the menu's
    button in both, brought there and opened with the keys."""
    w.move(700, 490)
    for _ in range(20):
        if "focused" in (find(w.a.tree(), "menu").get("states") or []):
            break
        w.key("-k", "Tab")
        time.sleep(0.05)
    w.settle()
    before = w.picture("settled-before.png")
    w.key("-k", "space")
    has_opened = bool(wait(lambda: w.has(MENU)))
    time.sleep(0.2)
    w.key("-k", "Escape")
    has_closed = bool(wait(lambda: not w.has(MENU)))
    time.sleep(0.6)
    after = w.picture("settled-after.png")
    check("menu-exit.settled", has_opened and has_closed and before.tobytes() == after.tobytes(), {"opened": has_opened, "closed": has_closed})


def main():
    os.makedirs(OUT, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "menuExit.mjs"), size="760x520", env={"KIT_WATCH_DRAWN": ",".join(WATCH)})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.4)
        w = Window(a)
        for part in (settled, fades, submenu, dialog, behind, replaced, under, with_its_page, popover, reduced):
            part(w)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
