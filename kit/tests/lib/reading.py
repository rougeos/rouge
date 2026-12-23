"""Reading what an app shows, from the tree its inspect interface gives (kitapp.App.tree)."""
import time

from kitapp import find


def out(a, name):
    # The output's name is "out-<name>=<value>" (never empty, so it does not fall back to its text).
    n = find(a.tree(), f"out-{name}")
    label = n and n.get("label")
    return label[len(f"out-{name}="):] if label and label.startswith(f"out-{name}=") else label


def node(a, id):
    return find(a.tree(), id) or {}


def walk(n, acc=None):
    acc = [] if acc is None else acc
    acc.append(n)
    for c in n.get("children", []):
        walk(c, acc)
    return acc


def focused(a):
    return [n.get("id") for n in walk(a.tree()) if "focused" in (n.get("states") or [])]


def bounds(a, id):
    return (find(a.tree(), id) or {}).get("bounds")


def in_view(a, list_id, row_id):
    for _ in range(10):
        if bounds(a, row_id):
            break
        time.sleep(0.15)
    lb, rb = bounds(a, list_id), bounds(a, row_id)
    return bool(lb and rb and rb[1] >= lb[1] - 0.5 and rb[1] + rb[3] <= lb[1] + lb[3] + 0.5), [lb, rb]


MENU_ROW = 24  # a menu row: the regular control's height (scale.ts; menu-entry.ts MENU_SIZE)


def item_rows(a):
    """Every open menu-like surface in the window (a menu, context menu, submenu, menu bar menu,
    or a select's list) and the height of each of its rows."""
    out = {}
    for n in walk(a.tree()):
        role, id = n.get("role"), str(n.get("id", ""))
        if role == "menu" or (role == "listbox" and id.endswith("-list")):
            out[id] = [(c.get("id"), (c.get("bounds") or [0, 0, 0, None])[3]) for c in walk(n) if c.get("role") in ("menuitem", "option")]
    return out


def text_in(n, text):
    """The bounds of the text `text` drawn inside `n` (its own text node), or None."""
    for c in walk(n or {}):
        if c is not n and c.get("label") == text and c.get("bounds") and c.get("role") not in ("option", "menuitem", "button", "listbox", "menu"):
            return c["bounds"]
    return None
