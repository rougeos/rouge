"""Reading what an app shows, from the tree its inspect interface gives (kitapp.App.tree)."""
import time

from kitapp import find
from waits import ran_out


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


def is_menu_row(tree, id):
    """Whether a press on `id` chooses it from an open menu or a select's list, which then leaves:
    an enabled menu item that opens no submenu, or an option of the one listbox that is all the
    tree holds (a select's list is modal; a List's rows are options too, and stay)."""
    def path(n):
        if n.get("id") == id:
            return [n]
        for c in n.get("children", []):
            found = path(c)
            if found:
                return [n, *found]
        return None

    way = path(tree)
    if not way:
        return False
    states, role = way[-1].get("states") or [], str(way[-1].get("role"))
    if {"disabled", "expanded", "collapsed"} & set(states):
        return False
    if role.startswith("menuitem"):
        return True
    box = next((n for n in reversed(way) if n.get("role") == "listbox"), None)
    if role != "option" or not box:
        return False
    held = {n["id"] for n in [*way, *walk(box)] if n.get("id")}
    return all(n["id"] in held for n in walk(tree) if n.get("id"))


def chosen(a, id, limit=5):
    """After a press or a key that chose the menu row `id` (`is_menu_row`): wait until it has gone.
    The row blinks first, on a timer, and only then does the menu leave and the choice run: `idle`
    waits for neither. Until then the tree holds the menu alone."""
    end = time.monotonic() + limit
    while find(a.tree(), id):
        if time.monotonic() > end:
            ran_out("menu.chosen", limit, f"the menu row {id} is still there")
            return
        time.sleep(0.02)
