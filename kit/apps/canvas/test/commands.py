"""Focus scopes (T094, D220): the canvas's Focus scopes example (examples/tsx/panelCommands.tsx)
in a window of its own (test/app/panelCommands.tsx), driven with real pointer and keyboard input
and read through the inspect interface (the tree, and the `commands` document the window
publishes). Two lists side by side, Drafts and Archive, each a focus scope with its own handlers of
one Delete and one Select All; the menu bar above is built from the declarations.

- commands.first-panel-at-start: as the window opens, the first list takes the focus
  (`shouldAutoFocus`), so its panel is the current one and Delete is enabled in the published
  document, before any click; no conflict is reported though both panels handle Delete.
- commands.delete-key-in-focused-panel: a click on a row of the second list, then the Delete key:
  that row goes, the first list keeps all its rows and its selection.
- commands.menu-select-all-in-focused-panel: Edit > Select All from the menu bar selects every row
  of the second list (the focus was in it last) and nothing in the first.
- commands.menu-delete-in-focused-panel: Edit > Delete then empties the second list; the first is
  untouched.
- commands.back-to-first-panel: a click in the first list, then Delete: its row goes, and the
  second list stays empty.
- commands.menu-item-by-number: each item of the published menus has a number, the same from the
  window's opening on. Run from outside by it (the `menuitem` request, as the desktop's bar will),
  Select All selects every row of the panel the focus is in and Delete empties it.
- commands.menu-item-by-number-runs-nothing: neither the number of a menu, nor one that no item
  has, nor that of Delete once there is nothing to delete does anything.
- commands.inactive-window-panel-current: a window that opens behind another (it never has the
  keyboard) still makes its first panel current, so its menu is right when it becomes active.

Run inside a headless session (tests/lib/session.sh), from kit/, after building the app
(packages/components/test/behaviour.sh, part `commands`):

    python3 apps/canvas/test/commands.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, blurred  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import focused, node, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "panelCommands.mjs")
DRAFTS = ["d1", "d2", "d3", "d4"]
ARCHIVE = ["a1", "a2", "a3", "a4"]


def rows(a, panel):
    """The row ids a list draws, in order (`d1`… for panels-drafts)."""
    lst = node(a, f"panels-{panel}")
    prefix = f"panels-{panel}-"
    return [str(n["id"])[len(prefix):] for n in walk(lst) if str(n.get("id", "")).startswith(prefix)
            and n.get("role") == "option"] if lst else []


def selected(a, panel):
    lst = node(a, f"panels-{panel}")
    prefix = f"panels-{panel}-"
    return [str(n["id"])[len(prefix):] for n in walk(lst) if str(n.get("id", "")).startswith(prefix)
            and n.get("role") == "option" and "selected" in (n.get("states") or [])] if lst else []


def doc(a):
    return a.inspect.call("commands") or {}


def command(d, id):
    return next((c for c in d.get("commands") or [] if c.get("id") == id), {})


def in_panel(a, panel):
    return any(str(i or "").startswith(f"panels-{panel}") for i in focused(a))


def numbers(d):
    """The number of each item of the published menu bar, by its command, and of each menu, by its title."""
    return {it.get("id") or it["title"]: it["number"] for m in d.get("menus") or [] for it in [m, *m["items"]]}


def start(a):
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    time.sleep(0.3)


def menu(a, item):
    """Edit > `item` from the menu bar, by the item's value (the command's id)."""
    click(a, "panels-bar-edit")
    opened = wait_for(lambda: node(a, f"panels-bar-edit-menu-{item}"))
    click(a, f"panels-bar-edit-menu-{item}")
    time.sleep(0.3)
    return bool(opened)


def by_number(a, at_start):
    """Runs the menu bar's items from outside, with the focus in the first list, which has rows."""
    n = numbers(doc(a))
    left = rows(a, "drafts")
    # With a row selected Delete can run: a wrong number would take the row away.
    click(a, "panels-drafts-d2")
    wait_for(lambda: selected(a, "drafts") == ["d2"] and command(doc(a), "edit.delete").get("isEnabled"))
    a.inspect.call("menuitem", number=n["Edit"])
    a.inspect.call("menuitem", number=max(n.values()) + 1000)
    time.sleep(0.3)
    untouched = {"rows": rows(a, "drafts"), "selected": selected(a, "drafts")}
    a.inspect.call("menuitem", number=n["edit.selectAll"])
    every = wait_for(lambda: selected(a, "drafts") == left)
    chosen = selected(a, "drafts")
    a.inspect.call("menuitem", number=n["edit.delete"])
    empty = wait_for(lambda: rows(a, "drafts") == [])
    check("commands.menu-item-by-number", len(left) > 1 and bool(every) and bool(empty) and n == at_start == numbers(doc(a)) and len(set(n.values())) == 3,
          {"numbers": n, "at start": at_start, "rows": left, "selected": chosen, "rows after Delete": rows(a, "drafts")})
    disabled = command(doc(a), "edit.delete").get("isEnabled") is False
    a.inspect.call("menuitem", number=n["edit.delete"])
    time.sleep(0.3)
    check("commands.menu-item-by-number-runs-nothing", untouched == {"rows": left, "selected": ["d2"]} and disabled and not doc(a).get("errors"),
          {"after a menu's number and no item's": untouched, "Delete is disabled": disabled, "errors": doc(a).get("errors")})


def panels_checks(a):
    at_start = numbers(doc(a))
    d = wait_for(lambda: (lambda x: x if x.get("focus") == ["drafts"] else None)(doc(a)), tries=20) or doc(a)
    check("commands.first-panel-at-start", in_panel(a, "drafts") and d.get("focus") == ["drafts"] and command(d, "edit.delete").get("isEnabled")
          and not d.get("errors"),
          {"focused": focused(a), "focus": d.get("focus"), "edit.delete": command(d, "edit.delete"), "errors": d.get("errors")})

    click(a, "panels-archive-a3")
    wait_for(lambda: in_panel(a, "archive") and selected(a, "archive") == ["a3"])
    key("Delete")
    gone = wait_for(lambda: "a3" not in rows(a, "archive"))
    check("commands.delete-key-in-focused-panel", bool(gone) and rows(a, "archive") == ["a1", "a2", "a4"] and rows(a, "drafts") == DRAFTS
          and selected(a, "drafts") == ["d2"] and doc(a).get("focus") == ["archive"],
          {"archive": rows(a, "archive"), "drafts": rows(a, "drafts"), "drafts selected": selected(a, "drafts"), "focus": doc(a).get("focus"), "errors": doc(a).get("errors")})

    opened = menu(a, "edit.selectAll")
    every = wait_for(lambda: selected(a, "archive") == ["a1", "a2", "a4"])
    check("commands.menu-select-all-in-focused-panel", opened and bool(every) and selected(a, "drafts") == ["d2"],
          {"menu opened": opened, "archive selected": selected(a, "archive"), "drafts selected": selected(a, "drafts"), "focused": focused(a)})

    opened = menu(a, "edit.delete")
    empty = wait_for(lambda: rows(a, "archive") == [])
    check("commands.menu-delete-in-focused-panel", opened and bool(empty) and rows(a, "drafts") == DRAFTS,
          {"menu opened": opened, "archive": rows(a, "archive"), "drafts": rows(a, "drafts")})

    click(a, "panels-drafts-d4")
    wait_for(lambda: in_panel(a, "drafts") and selected(a, "drafts") == ["d4"])
    key("Delete")
    gone = wait_for(lambda: "d4" not in rows(a, "drafts"))
    check("commands.back-to-first-panel", bool(gone) and rows(a, "drafts") == ["d1", "d2", "d3"] and rows(a, "archive") == [] and doc(a).get("focus") == ["drafts"],
          {"drafts": rows(a, "drafts"), "archive": rows(a, "archive"), "focus": doc(a).get("focus"), "errors": doc(a).get("errors")})

    by_number(a, at_start)


def main():
    a = App(bundle=BUNDLE, size="560x320")
    try:
        start(a)
        panels_checks(a)
    except Exception as e:
        check("commands.panels", False, {"error": str(e)[:800]})
    finally:
        a.stop()

    # Behind another window: the session's windows all lose the keyboard while it opens and stays.
    b = None
    try:
        with blurred():
            b = App(bundle=BUNDLE, size="560x320")
            start(b)
            d = wait_for(lambda: (lambda x: x if x.get("focus") == ["drafts"] else None)(doc(b)), tries=20) or doc(b)
            check("commands.inactive-window-panel-current", d.get("focus") == ["drafts"] and command(d, "edit.delete").get("isEnabled") and in_panel(b, "drafts"),
                  {"focus": d.get("focus"), "edit.delete": command(d, "edit.delete"), "focused": focused(b)})
    except Exception as e:
        check("commands.inactive-window-panel-current", False, {"error": str(e)[:800]})
    finally:
        if b:
            b.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
