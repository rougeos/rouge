"""Focus rings come from the keyboard only (the owner, 2026-12-16): "focus rings should never
appear on click (except for text inputs), they should only appear through keyboard selection".

Checked on drawn frames: the frame recorder (KIT_WATCH_DRAWN set, read through the inspect
request `lists`) lists, per frame, the elements the frame shows as keyboard-focused. A pointer
press and release on each focusable thing, after a key was the last input (so the press has to
switch to the pointer at once), must leave no frame with one, during the press or after it,
whatever the press opened (a menu, a dialog) or wherever focus went. Text fields are exempt:
they show their focus however it came. Used by behaviour.py."""
import os
import subprocess
import time

from kitapp import centre, find, pointer
import interrupted

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
FIELD_ROLES = ("textbox", "searchbox", "combobox")


def key(*names):
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", *names], check=True, timeout=10)
    time.sleep(0.25)


def rings(frames, since=None):
    """The keyboard-focused elements the frames show, other than text fields, from `since` (ms)."""
    out = []
    for f in frames:
        if since is not None and f["at"] < since:
            continue
        for e in f.get("focusVisible") or []:
            if e.get("role") not in FIELD_ROLES:
                out.append({"at": round(f["at"] - (since or 0)), "id": e.get("id"), "role": e.get("role"), "label": e.get("label")})
    return out


def recorded(a, act, settle=0.5):
    """The frames drawn and the buttons taken while `act` runs and for `settle` seconds after."""
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    r = a.inspect.call("lists", record=False)
    return r.get("drawn") or [], r.get("buttons") or []


def shades(a, act, id, settle=0.5):
    """The fills `id` is drawn with, one after the other, in the frames drawn from `act` on: a color
    that shows between two others is a flash. `id` is named in `KIT_WATCH_DRAWN`."""
    seen = []
    for f in recorded(a, act, settle)[0]:
        n = f["nodes"].get(id)
        fill = n and (n["shown"] or n["fill"])
        if n and (not seen or seen[-1] != fill):
            seen.append(fill)
    return seen


def press_at(a, x, y, hold=0.12, drag_off=False, key_first=True):
    """Tab first (the keyboard is the last input, a ring may be up), then a pointer press and
    release at (x, y), or one dragged 120 pt down before the release. The rings shown from the
    button going down on, and the number of frames."""
    if key_first:
        key("Tab")
        time.sleep(0.2)
    pointer("move", int(x), int(y))
    time.sleep(0.15)

    def act():
        interrupted.send("down")
        time.sleep(hold)
        if drag_off:
            pointer("move", int(x), int(y) + 120)
            time.sleep(0.1)
        interrupted.send("up")
    frames, buttons = recorded(a, act)
    down = next((b["at"] for b in buttons if b["down"]), None)
    if down is None:
        # No press reached the window: a frame count of zero, so the check fails.
        return [], 0
    return rings(frames, down), len(frames)


def press(a, id, **kw):
    x, y = centre(a, id)
    return press_at(a, x, y, **kw)


def no_ring_on_press(a, check, ids, then=None):
    """Each id pressed after a key: no frame shows a ring. `then(id)` puts things back (closes
    what the press opened)."""
    for id in ids:
        seen, n = press(a, id)
        check(f"ring.no-ring-on-press.{id}", n > 0 and not seen, {"frames": n, "rings": seen[:3], "at": [round(v) for v in centre(a, id)]})
        if then:
            then(id)


def drag_off(a, check, id):
    seen, n = press(a, id, drag_off=True)
    check(f"ring.no-ring-press-dragged-off.{id}", n > 0 and not seen, {"frames": n, "rings": seen[:3]})


def keyboard_after_click(a, check, id, arrow, want):
    """A click on `id`, then an arrow key: the keyboard drives from that key on, so a ring shows
    (on `want`, the focused element's id)."""
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.3)
    frames, _ = recorded(a, lambda: key(arrow), settle=0.4)
    seen = rings(frames)
    check(f"ring.key-after-click.{id}", any(r["id"] == want for r in seen), {"rings": seen[-2:], "frames": len(frames)})


def dialog_modality(a, check, opener, dlg):
    """A dialog opened by a click shows no ring in it, and the focus it hands back when a click
    closes it shows none either; closed by Escape, the hand-back shows the ring."""
    seen, n = press(a, opener)
    check(f"ring.dialog-opened-by-click.{dlg}", n > 0 and not seen, {"frames": n, "rings": seen[:3]})
    seen, n = press(a, f"{dlg}-cancel", key_first=False)
    check(f"ring.dialog-closed-by-click.{dlg}", n > 0 and not seen and not find(a.tree(), dlg), {"frames": n, "rings": seen[:3]})
    # By the keyboard: Tab back onto the opener, Space opens, Escape closes; focus goes back to
    # the opener with its ring. (Opened by a click and closed with Escape, the renderer hands
    # focus back without a ring: it counts Tab and the arrows as the keyboard driving, not
    # Escape.)
    a.action(opener, "focus")
    key("shift+Tab")
    key("Tab")
    key("space")
    time.sleep(0.4)
    opened = bool(find(a.tree(), dlg))
    frames, _ = recorded(a, lambda: key("Escape"), settle=0.5)
    seen = rings(frames)
    check(f"ring.dialog-by-keys-rings-opener-on-close.{dlg}", opened and not find(a.tree(), dlg) and any(r["id"] == opener for r in seen),
          {"opened": opened, "rings": seen[-2:], "frames": len(frames)})


def _walk(n):
    yield n
    for c in n.get("children") or []:
        yield from _walk(c)


def shown_rows(a, table):
    """The ids of `table`'s enabled rows wholly in view (below its header, inside its edge), in
    order: a row built but scrolled out of view keeps bounds outside the window."""
    t = find(a.tree(), table)
    if not t:
        return []
    h = find(t, f"{table}-header")
    top = h["bounds"][1] + h["bounds"][3] if h else t["bounds"][1]
    bottom = t["bounds"][1] + t["bounds"][3]
    out = []
    for n in _walk(t):
        b = n.get("bounds")
        if (n.get("role") in ("row", "option") and n.get("id") and n is not h and b and b[1] >= top and b[1] + b[3] <= bottom
                and "disabled" not in (n.get("states") or [])):
            out.append(n["id"])
    return out


def ring_on_row(a, check, list_id, name):
    """With the list focused from the keyboard, its ring is drawn on the keyboard's row (the
    selected one, or the cursor's) and nowhere else: the list's picture has ring-coloured pixels
    (the accent at half strength: yellow) only on that row's edge."""
    from PIL import Image
    import tempfile
    lst = find(a.tree(), list_id)
    rows = [n for n in _walk(lst) if "selected" in (n.get("states") or []) and n.get("id")] if lst else []
    if not rows:
        check(f"ring.on-row.{name}", False, "no selected row")
        return
    row = rows[-1]
    p = os.path.join(tempfile.mkdtemp(), "list.png")
    a.inspect.call("snapshot", path=p, id=list_id)
    im = Image.open(p).convert("RGB")
    lb, rb = lst["bounds"], row["bounds"]
    s = im.width / lb[2]
    x0, y0 = (rb[0] - lb[0]) * s - 1, (rb[1] - lb[1]) * s - 1
    x1, y1 = x0 + rb[2] * s + 2, y0 + rb[3] * s + 2
    on = off = 0
    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b = px[x, y]
            if r - b > 60 and g - b > 30:
                if x0 <= x <= x1 and y0 <= y <= y1:
                    on += 1
                else:
                    off += 1
    # The ring runs round the row: at least its two long edges' worth of pixels.
    check(f"ring.on-row.{name}", on >= rb[2] * s and off == 0, {"row": row["id"], "on_row": on, "elsewhere": off})
