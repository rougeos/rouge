#!/usr/bin/env python3
"""The prototypes' flows with real pointer and keyboard input in a headless session, read back
through our inspect interface (test/app/*.tsx are the apps). Uses the components' helpers
(packages/components/test/behaviour.py).

    apps/prototypes/test/behaviour.sh     # builds the apps, starts a session, runs this

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures.
"""
import json, math, os, re, statistics, subprocess, sys, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
# A regular text field's line (packages/components/src/scale.ts, `line`).
FIELD_LINE = float(re.search(r"regular: \{[^}]*\bline: ([\d.]+)", open(os.path.join(KIT, "packages", "components", "src", "scale.ts")).read()).group(1))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, Others, bar_grab, blurred, find, centre, pointer, window_rect, send_input  # noqa: E402
from checks import check, not_judged, failures  # noqa: E402
from driving import key, typed, click, modclick, chord, wait_for  # noqa: E402
from waits import ran_out, wait_until  # noqa: E402
from reading import node, walk, focused, in_view, bounds, item_rows, MENU_ROW, out  # noqa: E402
import rings  # noqa: E402


def first_row(a, table):
    """The first row of `table` shown, by its test id."""
    for n in walk(node(a, table)):
        if n.get("role") in ("row", "option") and str(n.get("id", "")).startswith(f"{table}-") and "-h-" not in str(n.get("id")):
            return n["id"]
    return None


def double_click(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer("click")
    pointer("click")
    time.sleep(0.4)


class Answered:
    """Input to the app `a`, each followed by a wait until the app has answered it and is at rest: for
    an input whose effect the check reads next. The helpers of tests/lib/driving.py wait a fixed
    0.25 to 0.3 s instead, and stay for an input after which something must not happen (nothing
    opens, moves or is sent): only time can say that, and the longer wait is the stronger check.

    How it knows that the input has arrived: the display system sends an app its input and the word
    that a frame is on the screen on one connection, in order. So once a frame asked for after the
    input is shown (`present`), the input was read before it. `idle` then waits for the app's answer
    and for motion to end, and a second frame that holds no newer batch says that nothing followed.
    A pointer that only moves is no input `idle` waits for: wait for what it shows (`wait_for`)."""

    def __init__(self, a):
        self.a = a

    def settle(self):
        start, last = time.monotonic(), self.a.inspect.present().get("batch")
        while True:
            self.a.inspect.idle(5)
            now = self.a.inspect.present().get("batch")
            if now == last:
                return
            last = now
            if time.monotonic() - start > 10:
                return ran_out("prototypes.answered", 10, "the app goes on committing")

    def _keyboard(self, *args):
        subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), *args], check=True, timeout=10)
        self.settle()

    def key(self, *names):
        self._keyboard("key", *names)

    def chord(self, mod, k):
        self.key(f"{mod}+{k}")

    def typed(self, text):
        self._keyboard("type", text)

    def click(self, id, count=1):
        x, y = centre(self.a, id)
        pointer("move", int(x), int(y))
        for _ in range(count):
            pointer("click")
        self.settle()

    def double_click(self, id):
        self.click(id, count=2)


def files_checks(a):
    """The Files prototype (files/files.tsx)."""
    do = Answered(a)
    states = lambda id: node(a, id).get("states") or []

    def record_frames(act):
        # Every frame drawn while `act` runs and settles, with each list's offset as drawn.
        a.inspect.call("lists", record=True)
        act()
        a.inspect.idle(5)
        time.sleep(0.3)
        return a.inspect.call("lists", record=False)["frames"]

    def title():
        t = node(a, "files-title")
        texts = [n.get("label") for n in walk(t) if n.get("label")] if t else []
        heads = [n.get("label") for n in walk(t) if n.get("role") == "heading"] if t else []
        head = heads[0] if heads else None
        rest = [x for x in texts if x != head]
        return head, (rest[-1] if rest else None)

    def rows():
        # The rows the table has built (those in view and a few beyond), in order.
        lst = node(a, "files-table-list")
        return [n.get("label") or "" for n in walk(lst) if n.get("role") == "row"] if lst else []

    def wait(pred, tries=12):
        for _ in range(tries):
            v = pred()
            if v:
                return v
            time.sleep(0.15)
        return pred()

    # The window as it opens: Documents, sorted by name, nothing selected.
    head, sub = title()
    check("files.opens-documents", head == "Documents" and sub == "28 items" and node(a, "files-table").get("role") == "grid"
          and node(a, "files-table").get("label") == "Documents" and "selected" in states("files-sidebar-documents"),
          [head, sub, node(a, "files-table").get("label"), states("files-sidebar-documents")])
    check("files.a11y-toolbar", node(a, "files-back").get("role") == "button" and "disabled" in states("files-back")
          and "disabled" in states("files-forward") and "disabled" in states("files-share") and "disabled" in states("files-view-icons")
          and "disabled" not in states("files-view-list") and "checked" in states("files-view-list"),
          [states("files-back"), states("files-forward"), states("files-share"), states("files-view-icons"), states("files-view-list")])
    # Back and Forward joined in one shape (T184): a group named Navigation that holds the two
    # buttons, each with its own name, Back first.
    nav = node(a, "files-navigation")
    members = [(n.get("id"), n.get("role"), n.get("label")) for n in walk(nav) if n.get("role") == "button"] if nav else []
    check("files.a11y-navigation-group", nav is not None and nav.get("role") == "group" and nav.get("label") == "Navigation"
          and members == [("files-back", "button", "Back"), ("files-forward", "button", "Forward")],
          {"group": nav and [nav.get("role"), nav.get("label")], "members": members})
    # The view switcher: the disabled segments are skipped by the arrow keys.
    a.action("files-view-list", "focus")
    key("Right")
    f1 = focused(a)
    key("Left")
    check("files.view-arrows-skip-disabled", "files-view-list" in f1 and "files-view-list" in focused(a), [f1, focused(a)])
    status = [n.get("label") for n in walk(node(a, "files-status")) if n.get("label")]
    check("files.status-bar", any(x == "28 items, 182.4 GB available" for x in status), status)

    # A place in the sidebar shows its folder.
    do.click("files-sidebar-pictures")
    head, sub = title()
    r = rows()
    check("files.sidebar-place", head == "Pictures" and sub == "9 items" and len(r) == 9 and r[0].startswith("Birthday.jpg"),
          [head, sub, len(r), r[:2]])
    check("files.path-bar", [n.get("label") for n in walk(node(a, "files-path")) if n.get("role") == "button"] == ["System Disk", "Users", "sam", "Pictures"],
          [n.get("label") for n in walk(node(a, "files-path")) if n.get("role") == "button"])

    # A selection: the subtitle and the status bar follow it.
    ids = [n.get("id") for n in walk(node(a, "files-table-list")) if n.get("role") == "row"]
    do.click(ids[0])
    modclick(a, ids[2], "shift")
    head, sub = title()
    status = [n.get("label") for n in walk(node(a, "files-status")) if n.get("label")]
    check("files.subtitle-follows-selection", sub == "3 of 9 selected" and "3 of 9 selected, 182.4 GB available" in status
          and "disabled" not in states("files-share"), [sub, status, states("files-share")])

    # A double press on a folder opens it, the table keeping the focus.
    double_click(a, "files-table-20")
    head, sub = wait(lambda: title() if title()[0] == "Camera Roll" else None) or title()
    r = rows()
    check("files.double-press-opens", head == "Camera Roll" and sub == "10,000 items" and r and r[0].startswith("IMG_0001.jpg")
          and "files-table" in focused(a) and "disabled" not in states("files-back"),
          [head, sub, r[:1], focused(a), states("files-back")])
    # The shortcut modifier with Up: the enclosing folder, with the folder we came from selected.
    do.chord("ctrl", "Up")
    head, sub = title()
    check("files.cmd-up-enclosing", head == "Pictures" and sub == "1 of 9 selected" and "selected" in states("files-table-20")
          and "files-table" in focused(a), [head, sub, states("files-table-20"), focused(a)])
    # With Down: opens the selected folder.
    do.chord("ctrl", "Down")
    head, sub = title()
    check("files.cmd-down-opens", head == "Camera Roll", [head, sub])
    # Select a photo far down, then Back and Forward: each folder keeps its selection.
    do.typed("img_5")
    head, sub = title()
    sel_photo = sub
    check("files.type-select-far-down", "selected" in states("files-table-105000"), states("files-table-105000"))
    do.click("files-back")
    head, sub = title()
    check("files.back-keeps-selection", head == "Pictures" and sub == "1 of 9 selected" and "selected" in states("files-table-20")
          and "disabled" not in states("files-forward"), [head, sub, states("files-forward")])
    # Both enabled now (T184). A press held on Back shows on Back only: Back's inside changes and
    # Forward's does not. Forward is read 3 pt clear of its edges, since the separator beside a
    # pressed member is hidden (T157). The pointer is then dragged off, so that nothing navigates.
    import tempfile
    nb, bb, fb = bounds(a, "files-navigation"), bounds(a, "files-back"), bounds(a, "files-forward")
    r = [int(nb[0]) - 2, int(nb[1]) - 2, int(nb[2]) + 4, int(nb[3]) + 4]
    d = tempfile.mkdtemp(prefix="kit-t184-")
    a.inspect.call("snapshot", path=os.path.join(d, "rest.png"), rect=r)
    x, y = centre(a, "files-back")
    pointer("move", int(x), int(y))
    pointer("down")
    time.sleep(0.25)
    a.inspect.idle(5)
    a.inspect.call("snapshot", path=os.path.join(d, "down.png"), rect=r)
    pointer("move", int(x), int(y) + 200)
    time.sleep(0.1)
    pointer("up")
    time.sleep(0.3)
    rest, down = Image.open(os.path.join(d, "rest.png")).convert("RGB"), Image.open(os.path.join(d, "down.png")).convert("RGB")
    sx, sy = rest.width / r[2], rest.height / r[3]

    def changed(box):
        # The largest change of a channel over the box's inside, 3 pt in from each edge.
        x0, y0 = int((box[0] + 3 - r[0]) * sx), int((box[1] + 3 - r[1]) * sy)
        x1, y1 = int((box[0] + box[2] - 3 - r[0]) * sx), int((box[1] + box[3] - 3 - r[1]) * sy)
        return max(max(abs(p - q) for p, q in zip(down.getpixel((X, Y)), rest.getpixel((X, Y)))) for X in range(x0, x1) for Y in range(y0, y1))
    on_back, on_forward = changed(bb), changed(fb)
    check("files.navigation-press-on-member-only", on_back >= 4 and on_forward <= 1 and title()[0] == "Pictures",
          {"Back's largest change": on_back, "Forward's": on_forward, "title": title()[0]})
    # Each is its own Tab stop: Back, Forward, then the view switcher (the title takes no focus),
    # and Shift-Tab walks back. The table then has the focus again, with the same selection.
    a.action("files-back", "focus")
    order = [focused(a)]
    for k in ("Tab", "Tab", "shift+Tab", "shift+Tab"):
        do.key(k)
        order.append(focused(a))
    check("files.navigation-focus-order", "files-back" in order[0] and "files-forward" in order[1]
          and any((i or "").startswith("files-view") for i in order[2]) and "files-forward" in order[3] and "files-back" in order[4], order)
    do.click("files-table-20")
    do.click("files-forward")
    head, sub = title()
    seen = in_view(a, "files-table-list", "files-table-105000")
    check("files.forward-keeps-selection-in-view", head == "Camera Roll" and sub == sel_photo == "1 of 10,000 selected"
          and "selected" in states("files-table-105000") and seen[0], [head, sub, sel_photo, seen[1]])
    # The window's shortcuts, whatever has the focus: back (the shortcut modifier with [).
    do.chord("ctrl", "bracketleft")
    head, sub = title()
    check("files.cmd-bracket-back", head == "Pictures", [head, sub])
    do.chord("ctrl", "bracketright")
    check("files.cmd-bracket-forward", title()[0] == "Camera Roll", title())
    # Another folder from far down this one: every frame drawing it shows its top (the table is
    # not built again; its start is shown with the new rows, in the same frame).
    a.inspect.call("scroll", id="files-table-list", y=120000)
    time.sleep(0.4)
    frames = record_frames(lambda: click(a, "files-sidebar-documents"))
    offs = [round(l["offset"]) for f in frames for l in f.get("lists") or [] if l.get("id") == "files-table-list"]
    old = offs[0] if offs else None
    stray = [o for o in offs if o not in (0, old)]
    check("files.new-folder-at-top-same-frame", title()[0] == "Documents" and old and old > 1000 and offs[-1] == 0 and not stray,
          {"title": title()[0], "offsets": sorted(set(offs))[:8], "frames": len(offs)})
    do.click("files-back")
    do.chord("ctrl", "bracketleft")

    # Sorting by a header: the database sorts, the header says so.
    do.click("files-table-h-name")
    r = rows()
    check("files.sort-name-descending", r and r[0].startswith("Wallpapers") and "descending" in states("files-table-h-name"),
          [r[:2], states("files-table-h-name")])
    do.click("files-table-h-size")
    r = rows()
    # Ascending by size: the folders (no size) first, then the smallest file.
    check("files.sort-size-ascending", r and r[0].split(" ")[0] in ("Camera", "Screenshots", "Wallpapers") and r[3].startswith("Concert.jpg")
          and "ascending" in states("files-table-h-size"), [r[:4], states("files-table-h-size")])
    do.click("files-table-h-name")

    # The search field filters the folder as you type, in one pass.
    do.click("files-search")
    do.typed("sn")
    head, sub = title()
    r = rows()
    check("files.search-filters", r == [x for x in r if "sn" in x.lower().split(" ")[0]] and len(r) == 1 and r[0].startswith("Snow Day.jpg")
          and sub == "1 item", [r, sub])
    do.typed("x")
    r = rows()
    empty = node(a, "files-table-empty")
    check("files.search-no-matches", not r and empty.get("label") == "No Matches", [r, empty.get("label")])
    do.key("Escape")
    head, sub = title()
    # The selection hidden by the filter (Camera Roll, kept from before) shows again.
    check("files.search-cleared", sub == "1 of 9 selected" and len(rows()) == 9 and "selected" in states("files-table-20"), [sub, len(rows())])

    # New folder: a row inserted through the database; the table follows and selects it.
    do.click("files-new-folder")
    head, sub = title()
    r = rows()
    check("files.new-folder", "untitled folder" in [x.split(" Today")[0] for x in r] and sub == "1 of 10 selected",
          [sub, [x for x in r if x.startswith("untitled")]])
    do.click("files-new-folder")
    head, sub = title()
    check("files.new-folder-again", any(x.startswith("untitled folder 2") for x in rows()) and sub == "1 of 11 selected", [sub, len(rows())])

    # The path bar: a double press opens a folder on the way.
    do.double_click("files-path-7")
    head, sub = title()
    check("files.path-bar-opens", head == "sam" and sub == "7 items", [head, sub])
    # A single press does not.
    click(a, "files-path-1")
    check("files.path-bar-single-press", title()[0] == "sam", title())

    # Commands (T094): ask the inspect interface what a shortcut does here, without sending
    # keys, then press it. Shift+Mod+N is New Folder, which can run.
    doc = a.inspect.call("commands") or {}
    cmds = doc.get("commands") or []
    by_key = [c for c in cmds if "Shift+Mod+N" in (c.get("shortcuts") or [])]
    head, sub = title()
    do.key("ctrl+shift+n")
    head2, sub2 = title()
    check("files.commands-inspect-then-press", len(by_key) == 1 and by_key[0].get("id") == "file.newFolder" and by_key[0].get("isEnabled")
          and not doc.get("errors") and head2 == "sam" and sub == "7 items" and sub2 == "1 of 8 selected"
          and any(x.startswith("untitled folder") for x in rows()),
          {"by Shift+Mod+N": by_key, "errors": doc.get("errors"), "before": sub, "after": sub2})
    # A focused list claims only the chords it names: Mod+Up with the sidebar focused reaches the
    # window's Enclosing Folder (it used to be taken by the sidebar as a plain Up).
    do.click("files-sidebar-pictures")
    in_sidebar = any((i or "").startswith("files-sidebar") for i in focused(a))
    do.chord("ctrl", "Up")
    head, sub = title()
    check("files.commands-mod-up-in-sidebar", in_sidebar and head == "sam" and any((i or "").startswith("files-sidebar") for i in focused(a)),
          {"sidebar focused first": in_sidebar, "title": [head, sub], "focused": focused(a)})
    # A field keeps its own keys and passes chords on: Mod+[ while typing in the search field goes Back.
    do.click("files-search")
    do.chord("ctrl", "bracketleft")
    check("files.commands-chord-from-field", title()[0] == "Pictures" and any((i or "").startswith("files-search") for i in focused(a)),
          {"title": title(), "focused": focused(a)})
    # The sidebar and the table are two panels, each a focus scope (D220): the table handles Select
    # All. The focus in the search field leaves the sidebar the current panel (it had the focus
    # last), where nothing claims Select All; a press in the table makes the table current.
    def select_all():
        d = a.inspect.call("commands") or {}
        return d.get("focus"), next((c.get("isEnabled") for c in d.get("commands") or [] if c.get("id") == "edit.selectAll"), None), d.get("errors")
    in_sidebar = select_all()
    do.click("files-table-20")
    in_table = wait_for(lambda: (lambda r: r if r[0] == ["table"] else None)(select_all())) or select_all()
    check("files.commands-select-all-follows-panel", in_sidebar[:2] == (["sidebar"], False) and in_table[:2] == (["table"], True)
          and not in_sidebar[2] and not in_table[2], {"search field focused": in_sidebar, "table pressed": in_table})


def messages_checks(a):
    """The Messages prototype (messages/messages.tsx)."""
    do = Answered(a)
    states = lambda id: node(a, id).get("states") or []

    def thread():
        lst = node(a, "messages-thread")
        return [n for n in walk(lst) if n.get("role") == "listitem"] if lst else []

    def options():
        lst = node(a, "messages-list")
        return [n for n in walk(lst) if n.get("role") == "option"] if lst else []

    def header():
        # The content's header (unified layout): its title, or None with no conversation open.
        t = node(a, "messages-header-title")
        return t.get("label") if t else None

    def lists_now(key):
        cur = a.inspect.call("lists") or {}
        return next((l for l in cur.get("lists") or [] if l.get("id") == key), None)

    def record_frames(act, settle=0.6):
        a.inspect.call("lists", record=True)
        act()
        time.sleep(settle)
        a.inspect.idle(5)
        return a.inspect.call("lists", record=False)["frames"]

    # The long conversation is open at its end; the roles and names.
    rows = thread()
    ok, seen = in_view(a, "messages-thread", rows[-1]["id"]) if rows else (False, None)
    check("messages.opens-at-end", bool(rows) and rows[-1]["id"] == "messages-m-600" and ok, [rows[-1]["id"] if rows else None, seen])
    lst, first, field, send = node(a, "messages-list"), node(a, "messages-list-1"), node(a, "messages-field"), node(a, "messages-send")
    check("messages.a11y", lst.get("role") == "listbox" and lst.get("label") == "Conversations" and first.get("role") == "option"
          and first.get("label") == "Maya Okafor" and "selected" in states("messages-list-1")
          and rows and rows[-1].get("label", "").split(": ")[0] in ("Maya Okafor", "You")
          and field.get("role") == "textbox" and field.get("label") == "Message" and send.get("role") == "button" and "disabled" in states("messages-send"),
          [lst.get("role"), lst.get("label"), first.get("label"), states("messages-list-1"), rows[-1].get("label") if rows else None,
           field.get("role"), field.get("label"), states("messages-send")])
    # Unread counts are announced with the name; opening the conversation reads it, and its
    # thread is at its end from its first frame (no frame elsewhere).
    check("messages.unread-announced", node(a, "messages-list-2").get("label") == "Theo Lindqvist, 2 unread", node(a, "messages-list-2").get("label"))
    # The thread is rebuilt for each conversation: every frame drawn of the new one is at its end,
    # at one place.
    def thread_frames(frames):
        return [l for f in frames for l in f.get("lists") or [] if l.get("id") == "messages-thread"]
    frames = record_frames(lambda: click(a, "messages-list-2"))
    th = thread_frames(frames)
    new = [l for l in th if th and l.get("list") == th[-1].get("list")]
    places = sorted({(round(l["offset"]), round(l["max"])) for l in new})
    rows = thread()
    ok, _ = in_view(a, "messages-thread", rows[-1]["id"]) if rows else (False, None)
    check("messages.open-at-end-first-frame", len(new) > 0 and len(places) == 1 and ok and all(l["offset"] >= l["max"] - 1 for l in new),
          {"frames": len(new), "places": places[:4]})
    check("messages.open-reads", node(a, "messages-list-2").get("label") == "Theo Lindqvist" and "selected" in states("messages-list-2"),
          node(a, "messages-list-2").get("label"))
    # Sending: the thread and the conversation list follow.
    do.click("messages-list-4")
    do.click("messages-field")
    do.typed("See you at seven")
    check("messages.send-enabled", "disabled" not in states("messages-send"), states("messages-send"))
    do.key("Return")
    rows, opts = thread(), options()
    ok, _ = in_view(a, "messages-thread", rows[-1]["id"]) if rows else (False, None)
    check("messages.send-adds-and-reorders", rows and rows[-1].get("label") == "You: See you at seven" and ok
          and opts and opts[0].get("id") == "messages-list-4" and "disabled" in states("messages-send"),
          [rows[-1].get("label") if rows else None, ok, [o.get("id") for o in opts[:3]], states("messages-send")])
    replied = lambda: (thread() or [{}])[-1].get("label", "").startswith("Jonah Becker: ")
    wait_until("prototypes.reply", replied, timeout=6)
    do.settle()
    rows = thread()
    check("messages.reply-arrives", rows and rows[-1].get("label", "").startswith("Jonah Becker: ")
          and node(a, "messages-list-4").get("label") == "Jonah Becker" and header() == "Jonah Becker",
          [rows[-1].get("label") if rows else None, node(a, "messages-list-4").get("label"), header()])
    # Scrolled up in the long conversation, a reply arriving leaves the view where it is: the same
    # messages in the same places.
    def in_sight():
        lb = bounds(a, "messages-thread")
        return sorted((r["id"], round(r["bounds"][1])) for r in thread() if r.get("bounds") and lb
                      and r["bounds"][1] >= lb[1] and r["bounds"][1] + r["bounds"][3] <= lb[1] + lb[3])
    do.click("messages-list-1")
    do.click("messages-field")
    do.typed("One more thing")
    key("Return")
    a.inspect.call("scroll", id="messages-thread", y=2000)
    time.sleep(0.5)
    seen_before = in_sight()
    time.sleep(2.0)
    seen_after = in_sight()
    check("messages.reply-keeps-place-when-scrolled-up", seen_before and seen_before == seen_after,
          {"before": seen_before[:3], "after": seen_after[:3]})
    # Return in an empty field sends nothing.
    before = len([o for o in options()])
    key("Return")
    check("messages.empty-return-sends-nothing", "disabled" in states("messages-send") and len(options()) == before, states("messages-send"))
    # The search filters the conversations by name and by what was said.
    do.click("messages-search")
    do.typed("lindqvist")
    ids = [o.get("id") for o in options()]
    check("messages.search-by-name", ids == ["messages-list-2"], ids)
    do.key("Escape")
    do.typed("oranges")
    ids = [o.get("id") for o in options()]
    check("messages.search-by-message", 0 < len(ids) < 16 and "messages-list-1" in ids, ids)
    do.key("Escape")
    do.typed("zebra")
    empty = node(a, "messages-list-empty")
    check("messages.search-no-matches", not options() and empty.get("label") == "No Matches", [len(options()), empty.get("label")])
    do.key("Escape")
    check("messages.search-cleared", len(options()) == 16, len(options()))
    # The compose field grows a line for each line of text; Shift+Return and Option+Return start a
    # line, Return sends. The thread's end stays in view in every frame as the field grows.
    do.click("messages-list-5")
    do.click("messages-field")
    h0 = bounds(a, "messages-field")[3]

    def drawn_during(act, settle=0.4):
        # Every frame drawn while `act` runs and settles, with the watched nodes as drawn.
        a.inspect.call("lists", record=True)
        act()
        time.sleep(settle)
        a.inspect.idle(5)
        return [f.get("nodes") or {} for f in a.inspect.call("lists", record=False).get("drawn") or []]

    def row_rects(n):
        return [r["rect"] for k, r in n.items() if k.startswith("messages-m-") and r.get("rect") and (r.get("opacity") or 0) > 0]

    def gaps(frames):
        # In each frame: the field's top less the bottom of the last row drawn above it.
        out = []
        for n in frames:
            f, rows = n.get("messages-field"), row_rects(n)
            if f and f.get("rect") and rows:
                out.append(round(f["rect"][1] - max(r[1] + r[3] for r in rows), 2))
        return out

    def gap_now():
        rows = thread()
        last = rows[-1]["bounds"] if rows else [0, 0, 0, 0]
        return round(bounds(a, "messages-field")[1] - (last[1] + last[3]), 2)

    def heights(frames):
        return sorted({round(n["messages-field"]["rect"][3]) for n in frames if (n.get("messages-field") or {}).get("rect")})

    def same(gs, g):
        return bool(gs) and all(abs(x - g) < 0.5 for x in gs)

    # At the end: the last row keeps its distance from the field in every frame, the first
    # included, as the field grows a line and shrinks back.
    do.typed("Two lines")
    g0 = gap_now()
    grow = drawn_during(lambda: key("shift+Return"))
    h1 = bounds(a, "messages-field")[3]
    shrink = drawn_during(lambda: key("BackSpace"))
    # At one line the field is as tall as a text input of its size (regular, 24 pt: scale.ts; the
    # search field beside it is large since T158, so it is no longer the reference), then a line
    # (a field's line, scale.ts `line`: 16 pt since T207) taller.
    hs = 24
    check("messages.field-grows", abs(h0 - hs) < 0.5 and abs(h1 - h0 - FIELD_LINE) < 0.5, [h0, h1, hs])
    check("messages.end-in-view-as-field-grows", same(gaps(grow), g0) and round(h1) in heights(grow),
          {"before": g0, "gaps": gaps(grow)[:8], "heights": heights(grow), "frames": len(grow)})
    check("messages.end-in-view-as-field-shrinks", same(gaps(shrink), g0) and round(h0) in heights(shrink),
          {"before": g0, "gaps": gaps(shrink)[:8], "heights": heights(shrink), "frames": len(shrink)})

    # Scrolled up: the rows in view do not move as the field grows or shrinks.
    a.inspect.call("scroll", id="messages-thread", y=200)
    a.inspect.idle(5)
    time.sleep(0.3)

    def tops(frames):
        # Each row's tops over the frames it is drawn in.
        seen = {}
        for n in frames:
            for k, r in n.items():
                if k.startswith("messages-m-") and r.get("rect") and (r.get("opacity") or 0) > 0:
                    seen.setdefault(k, set()).add(round(r["rect"][1], 1))
        return seen

    up_grow = drawn_during(lambda: key("shift+Return"))
    up_shrink = drawn_during(lambda: key("BackSpace"))
    seen = tops(up_grow + up_shrink)
    moved = {k: sorted(v) for k, v in seen.items() if len(v) > 1}
    check("messages.scrolled-up-rows-stay-as-field-changes", bool(seen) and not moved and round(h1) in heights(up_grow),
          {"moved": dict(list(moved.items())[:4]), "rows": len(seen), "frames": [len(up_grow), len(up_shrink)], "heights": heights(up_grow)})

    # Back at the end, a window resize keeps the last row's distance from the field.
    a.inspect.call("scroll", id="messages-thread", y=10 ** 7)
    a.inspect.idle(5)
    time.sleep(0.3)
    g1 = gap_now()
    shorter = drawn_during(lambda: a.action("test-resize"), settle=0.8)
    taller = drawn_during(lambda: a.action("test-resize"), settle=0.8)
    check("messages.end-in-view-as-window-resizes", same(gaps(shorter), g1) and same(gaps(taller), g1) and len(heights(shorter)) > 0,
          {"before": g1, "shorter": gaps(shorter)[:8], "taller": gaps(taller)[:8], "frames": [len(shorter), len(taller)]})
    # The field holds "Two lines"; on to two lines of text.
    do.key("ctrl+End")
    do.key("shift+Return")
    do.typed("in one message")
    h1 = bounds(a, "messages-field")[3]
    do.key("shift+Return")
    do.typed("and a third")
    h2 = bounds(a, "messages-field")[3]
    check("messages.field-grows-again", abs(h2 - h1 - FIELD_LINE) < 0.5, [h1, h2])
    do.key("Return")
    rows = thread()
    last = rows[-1] if rows else {}
    ok, _ = in_view(a, "messages-thread", last.get("id")) if rows else (False, None)
    h3 = bounds(a, "messages-field")[3]
    check("messages.return-sends-lines", last.get("label") == "You: Two lines\nin one message\nand a third" and ok and abs(h3 - h0) < 0.5
          and (last.get("bounds") or [0, 0, 0, 0])[3] >= 3 * 18,
          [last.get("label"), ok, h3, last.get("bounds")])

    # Past its fifth line the field stops growing and scrolls inside its box: the box stays five
    # lines tall and clips the text, and the caret's line is inside the box in every frame drawn
    # while typing, the frame of each key included (the renderer follows the caret in the frame
    # of the edit). `visible` is the part of the field its box leaves visible.
    do.typed("One")
    for word in ["Two", "Three", "Four", "Five"]:
        do.key("shift+Return")
        do.typed(word)
    h5 = bounds(a, "messages-field")[3]

    def past_end():
        key("shift+Return")
        typed("Six")
        key("shift+Return")
        typed("Seven")

    past = [n["messages-field"] for n in drawn_during(past_end) if (n.get("messages-field") or {}).get("rect")]
    outside, overflowing = [], 0
    for f in past:
        v, c, r = f.get("visible"), f.get("caret"), f["rect"]
        if not v or not c:
            continue
        overflowing += r[3] > v[3] + 0.5
        # The box: five lines tall, wherever the text inside it has scrolled.
        if abs(v[3] - h5) > 0.5 or c[1] < v[1] - 0.5 or c[1] + c[3] > v[1] + v[3] + 0.5:
            outside.append({"caret": [round(x, 1) for x in c], "visible": [round(x, 1) for x in v], "field": [round(x, 1) for x in r]})
    check("messages.caret-in-view-past-fifth-line", abs(h5 - h0 - 4 * FIELD_LINE) < 0.5 and overflowing > 0 and past and not outside,
          {"five lines": h5, "frames": len(past), "overflowing": overflowing, "outside": outside[:4]})
    do.key("Return")
    header_checks(a)
    compose_checks(a)


def knob_at(a, list_id, to):
    """The scroll bar's knob of `list_id` at rest at its top (`to` "top") or its end ("end"), read
    from a picture of its strip just after a wheel scroll shows it: (top, bottom) in points from
    the list's top, or None (tests/lib/scroll_bar.py reads it)."""
    import scroll_bar as sb
    b = bounds(a, list_id)
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
    time.sleep(0.15)
    # At the end, then a notch away and back: the bar shows on the wheel's frames.
    a.inspect.call("scroll", id=list_id, y=0 if to == "top" else 10 ** 7)
    a.inspect.idle(5)
    away, back = (30, -300) if to == "top" else (-30, 300)
    pointer("scroll", away)
    time.sleep(0.1)
    pointer("scroll", back)
    a.inspect.idle(5)
    time.sleep(0.1)

    class Shots:
        n = 0
        run = os.path.join(KIT, "tests", "results")

        def call(self, op, **kw):
            return a.inspect.call(op, **kw)
    _, _, alpha, s = sb.Canvas.strip(Shots(), b, darker_only=True)
    k = sb.knob(alpha, s, floor=0.1)
    time.sleep(1.2)  # the bar fades before the next reading
    return (k["top"], round(k["top"] + k["len"], 2)) if k else None


def compose_checks(a):
    """New Message (T153): the toolbar's icon button at the top end of the sidebar, in the row of
    the window's lights: its centre on the lights' centre line (within half a point), its end
    edge at the side pane's content inset, where the search field below ends; named New Message
    (its tooltip too); in the tree after the lights and before the search field, so Tab reaches
    it there."""
    do = Answered(a)
    cb, zb, sb_ = bounds(a, "messages-compose"), bounds(a, "messages-close"), bounds(a, "messages-search")
    n = node(a, "messages-compose")
    check("messages.compose-level-with-lights", cb is not None and zb is not None and abs((cb[1] + cb[3] / 2) - (zb[1] + zb[3] / 2)) <= 0.5,
          {"compose": cb, "close": zb})
    check("messages.compose-at-sidebar-end", cb is not None and sb_ is not None and abs((cb[0] + cb[2]) - (sb_[0] + sb_[2])) <= 0.5
          and abs(cb[3] - 28) < 0.5, {"compose": cb, "search": sb_})
    # As much room under the button, to the search field, as above it, to the window's top (T163).
    wb = bounds(a, "messages")
    above, below = (cb[1] - wb[1], sb_[1] - (cb[1] + cb[3])) if cb and sb_ and wb else (None, None)
    check("messages.compose-even-space", above is not None and abs(above - below) <= 0.5, {"above": above, "below": below})
    order = [x.get("id") for x in walk(a.tree()) if x.get("id") in ("messages-close", "messages-compose", "messages-search")]
    check("messages.compose-named-and-in-order", n is not None and n.get("role") == "button" and n.get("label") == "New Message"
          and order == ["messages-close", "messages-compose", "messages-search"], {"role": n and n.get("role"), "label": n and n.get("label"), "order": order})
    # From the keyboard: Shift-Tab from the search field reaches it, Tab goes back.
    do.click("messages-search")
    do.key("shift+Tab")
    back = focused(a)
    do.key("Tab")
    fwd = focused(a)
    check("messages.compose-by-keyboard", "messages-compose" in back and "messages-compose" not in fwd
          and any((i or "").startswith("messages-search") for i in fwd), {"after shift-Tab": back, "after Tab": fwd})


def header_pixels(a, hb, tb):
    """The header on the pixels, light and dark (T150): with nothing under it (the thread at its
    top) it is the card's colour exactly, white in light and window-content (#040404) in dark; with
    messages scrolled under it, their shapes show through, blurred. Read on the header's stretch
    between the name and the scroll bar's strip, from 1 pt below the card's top edge (its
    hairline is the card's). At rest the blur still reaches the window's chrome above the card
    (the renderer's backdrop reads 3 sigma past the element's box), which tints the header's top
    by up to 3 of 255, measured, fading out 16 pt down: allowed here, and invisible; an exact
    match needs the backdrop's taps kept inside the element's clip (T150's log)."""
    import scroll_bar as sb
    rect = [tb[0] + tb[2] + 24, hb[1] + 1, hb[0] + hb[2] - (tb[0] + tb[2] + 24) - 24, hb[3] - 2]
    path = os.path.join(KIT, "tests", "results", "messages-header.png")

    def read():
        a.inspect.call("snapshot", path=path, rect=rect)
        _, _, rows = sb.read_png(path)
        os.remove(path)
        return [p for r in rows for p in r]
    for dark, card in ((False, (255, 255, 255)), (True, (4, 4, 4))):
        mode = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        a.inspect.call("scroll", id="messages-thread", y=0)
        a.inspect.idle(5)
        time.sleep(1.5)  # the scroll bar fades
        rest = max(max(abs(p[k] - card[k]) for k in range(3)) for p in read())
        a.inspect.call("scroll", id="messages-thread", y=200)
        a.inspect.idle(5)
        time.sleep(1.5)
        px = read()
        shown = sum(1 for p in px if max(abs(p[k] - card[k]) for k in range(3)) >= 3) / len(px)
        check(f"messages.header-is-the-card-at-rest.{mode}", rest <= 3, {"largest difference from the card": rest, "card": card})
        check(f"messages.header-shows-what-is-under.{mode}", shown >= 0.1, {"share of pixels 3 or more from the card": round(shown, 3)})
    a.inspect.call("appearance", dark=False)
    a.inspect.idle(5)


def header_checks(a):
    """The content's header and the scroll bar's ends (T128): the thread runs to the window's top
    under a translucent header that carries the open conversation's name; the first message is
    fully visible under it at the top, messages scroll under it, and the scroll bar's knob at
    rest is level with the first row at the top and the last at the end, in the thread (whose
    top content inset is the header's height) and in the conversation list (a List, whose rows
    start 3 pt in: the general rule, that a bar follows its list's content inset)."""
    do = Answered(a)
    do.click("messages-list-2")
    on_two = node(a, "messages-header-title")
    do.click("messages-list-1")
    title = node(a, "messages-header-title")
    check("messages.header-names-the-conversation", on_two and on_two.get("label") == "Theo Lindqvist" and on_two.get("role") == "heading"
          and title and title.get("label") == "Maya Okafor", [on_two and on_two.get("label"), title and title.get("label")])
    # Its paint: the card's own colour at 80% (window-content, T061) over a 12 pt backdrop blur,
    # no line under it (T150), whatever the window's material.
    st = (a.inspect.call("node", id="messages-header") or {}).get("style") or {}
    fill = (st.get("fill") or "").lower()
    check("messages.header-is-the-content-at-80", fill == "#ffffffcc" and abs((st.get("backdropBlur") or 0) - 12) < 0.01
          and not st.get("borderBottom") and not st.get("borderWidth"),
          {k: st.get(k) for k in ("fill", "backdropBlur", "backdropSaturate", "borderBottom", "borderWidth")})

    def drawn(id):
        # As drawn (the header and the card are not in the accessibility tree).
        return (a.inspect.call("drawn", id=id) or {}).get("bounds")
    hb, lb, cb, wb = drawn("messages-header"), bounds(a, "messages-thread"), drawn("messages-content"), bounds(a, "messages")

    def rows_now():
        # In the order drawn, top to bottom.
        return sorted((r for r in walk(node(a, "messages-thread")) if r.get("role") == "listitem" and r.get("bounds")), key=lambda r: r["bounds"][1])
    # The card runs to the window's top (8 pt in, as at the end and the bottom); the header is at
    # the card's top, as wide as the card, its centre on the bar's centre line (22 pt from the
    # window's top: the lights' line, T163); the thread starts at the card's top.
    check("messages.content-to-the-top", abs(cb[1] - wb[1] - 8) < 0.5 and abs(hb[1] - cb[1]) < 0.5 and abs(hb[1] + hb[3] / 2 - wb[1] - 22) < 0.5
          and abs(hb[2] - cb[2]) < 0.5 and abs(lb[1] - cb[1]) < 0.5, {"window": wb, "card": cb, "header": hb, "thread": lb})
    # The name at the header's start, 16 pt in (the thread's own inset, where the incoming
    # bubbles start), vertically centred in the header (T150).
    tb = bounds(a, "messages-header-title")
    check("messages.header-title-at-start", tb is not None and abs(tb[0] - hb[0] - 16) < 0.5
          and abs((tb[1] + tb[3] / 2) - (hb[1] + hb[3] / 2)) < 0.5, {"title": tb, "header": hb})
    # The name, the New Message button and the window's lights on one centre line (owner, T163).
    zb, ob = bounds(a, "messages-close"), bounds(a, "messages-compose")
    mids = [round(r[1] + r[3] / 2, 2) for r in (zb, ob, tb) if r is not None]
    check("messages.name-button-lights-one-line", len(mids) == 3 and max(mids) - min(mids) <= 0.5, {"lights, button, name centres": mids})
    # At the top: the first message starts at the header's bottom, fully visible.
    a.inspect.call("scroll", id="messages-thread", y=0)
    do.settle()
    rows = rows_now()
    first = rows[0]["bounds"] if rows else None
    check("messages.first-message-below-header", first is not None and rows[0]["id"] == "messages-m-1" and abs(first[1] - (hb[1] + hb[3])) < 0.5,
          {"first": rows[0]["id"] if rows else None, "bounds": first, "header": hb})
    # Scrolled: messages pass under the header, which stays where it was.
    a.inspect.call("scroll", id="messages-thread", y=200)
    a.inspect.idle(5)
    time.sleep(0.3)
    under = [r["id"] for r in rows_now() if r["bounds"][1] < hb[1] + hb[3] - 1 and r["bounds"][1] + r["bounds"][3] > hb[1] + 1]
    check("messages.thread-scrolls-under-header", bool(under) and drawn("messages-header") == hb, {"under": under[:3], "header": drawn("messages-header")})
    header_pixels(a, hb, tb)
    # The knob, at the top and at the end of the thread, against its first and last rows.
    lt = lb[1]
    top = knob_at(a, "messages-thread", "top")
    rows = rows_now()
    first_top = rows[0]["bounds"][1] - lt if rows else None
    end = knob_at(a, "messages-thread", "end")
    rows = rows_now()
    check("messages.thread-bar-starts-with-first-row", top is not None and first_top is not None and abs(top[0] - first_top) <= 1,
          {"knob": top, "first_row_top": first_top, "header": hb[3]})
    # Nothing lies over the thread's bottom content inset (the field stands below it), so the
    # inset moves the bar's end nowhere (T2336).
    check("messages.thread-bar-ends-at-the-list", end is not None and abs(end[1] - lb[3]) <= 1.5, {"knob": end, "list": lb[3]})
    # The conversation list is the window's sidebar (List's isInSidebar, T691): its first row 3 pt
    # under its top, as in any List; its last row's bottom on the content card's bottom line, the
    # toolbar inset (8) above the list's own; and its bar 2 pt inside both, as the Sidebar's (T298).
    lb = bounds(a, "messages-list-list")
    top = knob_at(a, "messages-list-list", "top")
    opts = sorted((o for o in walk(node(a, "messages-list")) if o.get("role") == "option" and o.get("bounds")), key=lambda o: o["bounds"][1])
    first_top = opts[0]["bounds"][1] - lb[1] if opts else None
    end = knob_at(a, "messages-list-list", "end")
    opts = sorted((o for o in walk(node(a, "messages-list")) if o.get("role") == "option" and o.get("bounds")), key=lambda o: o["bounds"][1])
    last_end = opts[-1]["bounds"][1] + opts[-1]["bounds"][3] - lb[1] if opts else None
    card_end = cb[1] + cb[3] - lb[1]
    check("list.bar-starts-inside-the-list", top is not None and first_top is not None and abs(first_top - 3) < 0.5 and abs(top[0] - 2) <= 0.5,
          {"knob": top, "first_row_top": first_top})
    check("list.bar-ends-inside-the-card", end is not None and last_end is not None and abs(last_end - card_end) < 0.5 and abs(lb[3] - last_end - 8) < 0.5
          and abs(end[1] - (card_end - 2)) <= 0.5, {"knob": end, "last_row_end": last_end, "card_end": card_end, "list": lb[3]})
    a.inspect.call("scroll", id="messages-list-list", y=0)
    a.inspect.idle(5)


def messages():
    a = App(bundle=os.path.join(HERE, "app", "dist", "messages.mjs"), size="1000x600", env={"KIT_WATCH_DRAWN": "messages,messages-field,messages-m-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        messages_checks(a)
        # Focus rings come from the keyboard only (packages/components/test/rings.py).
        rings.no_ring_on_press(a, check, [x for x in ["messages-list-2", "messages-list-1"] if node(a, x)])
    finally:
        a.stop()


def files_layout_checks(a):
    """The window's top (T126): the toolbar's controls as far from the bar's top and bottom as the
    last one is from the window's end edge (the toolbar inset, 8), the lights centred on them, and
    the items after the title spaced by the toolbar's own gap (T184); the table filling the content card from its top, its header edge to edge, and a press on a corner
    header filling the cell up to the card's rounded corner and no further."""
    b = lambda id: bounds(a, id)
    win, back, search = b("files"), b("files-back"), b("files-search")
    close, table, header = b("files-close"), b("files-table"), b("files-table-header")
    hn, hk = b("files-table-h-name"), b("files-table-h-kind")
    if not all([win, back, search, close, table, header, hn, hk]):
        check("files.layout.found", False, [win, back, search, close, table, header, hn, hk])
        return
    # The content card has no role, so it is not in the tree: its edges are found on the window's
    # own rendering, scanning from inside the table outwards (up from its middle, and towards the
    # window's end edge) for the first pixel of the window's background (the bar's, right of the
    # search field). Read in dark: in light the card and the chrome are one white (T061), so only
    # the hairline would part them; in dark the card is #040404 on #181818.
    from PIL import Image
    import tempfile
    full = os.path.join(tempfile.mkdtemp(prefix="kit-t126-"), "window.png")
    a.inspect.call("appearance", dark=True)
    a.inspect.idle(5)
    a.inspect.call("snapshot", path=full, rect=[int(win[0]), int(win[1]), int(win[2]), int(win[3])])
    a.inspect.call("appearance", dark=False)
    a.inspect.idle(5)
    im = Image.open(full).convert("RGB")
    at = lambda X, Y: im.getpixel((int(X - int(win[0])), int(Y - int(win[1]))))
    d = lambda c, e: sum(abs(c[i] - e[i]) for i in range(3))
    bg = at(win[0] + win[2] - 4, back[1] + back[3] / 2)
    mx = table[0] + table[2] / 2
    # A pixel is the card's unless it is the background (the card's hairline, drawn on its first
    # device pixel at scale 1, is the card's).
    card_px = lambda c: d(c, bg) > 6
    y = table[1] + 6
    while y > win[1] and card_px(at(mx, y - 1)):
        y -= 1
    x = table[0] + table[2] - 10
    while x < win[0] + win[2] - 1 and card_px(at(x + 1, table[1] + 100)):
        x += 1
    card = [table[0], y, x + 1 - table[0], table[3]]
    top = back[1] - win[1]
    below = card[1] - (back[1] + back[3])
    side = win[0] + win[2] - (search[0] + search[2])
    same_row = all(abs(b(i)[1] - back[1]) < 0.01 and abs(b(i)[3] - back[3]) < 0.01 for i in ("files-forward", "files-view", "files-new-folder", "files-search"))
    check("files.layout.toolbar-spaces-equal", abs(top - 8) < 0.01 and abs(below - 8) < 0.01 and abs(side - 8) < 0.01 and same_row
          and abs(win[0] + win[2] - (card[0] + card[2]) - 8) < 0.01,
          {"above": top, "below": below, "end side": side, "card end inset": win[0] + win[2] - (card[0] + card[2]), "same row": same_row})
    # The items after the title (T184): the view switcher, New Folder, Share and the search field
    # are as far apart as the navigation is from the title, the toolbar's own gap.
    nav, head = b("files-navigation"), b("files-title")
    after = [b(i) for i in ("files-view", "files-new-folder", "files-share", "files-search")]
    if nav and head and all(after):
        ref = head[0] - (nav[0] + nav[2])
        gaps = [after[i + 1][0] - (after[i][0] + after[i][2]) for i in range(3)]
        check("files.layout.toolbar-gaps-equal", ref > 0 and all(abs(g - ref) < 0.01 for g in gaps),
              {"navigation to title": ref, "view to New Folder, to Share, to search": gaps})
    else:
        check("files.layout.toolbar-gaps-equal", False, [nav, head, after])
    cx, cy = close[0] + close[2] / 2 - win[0], close[1] + close[3] / 2 - win[1]
    mid = back[1] + back[3] / 2 - win[1]
    check("files.layout.lights-centred", abs(cy - mid) < 0.01 and abs(cx - cy) < 0.01, {"close centre": [cx, cy], "controls' centre": mid})
    check("files.layout.table-at-top", abs(table[1] - card[1]) < 0.01 and abs(header[1] - card[1]) < 0.01,
          {"card": card, "table": table, "header": header})
    check("files.layout.header-edge-to-edge", abs(hn[0] - table[0]) < 0.01 and abs(hk[0] + hk[2] - (card[0] + card[2])) < 0.01
          and abs(header[0] - card[0]) < 0.01 and abs(header[2] - card[2]) < 0.01, {"card": card, "name": hn, "kind": hk})

    # A press held on each top corner header: a picture of the corner from the window's own
    # rendering, the pointer then dragged off so that nothing sorts.
    o = window_rect(a.p.pid)
    d = tempfile.mkdtemp(prefix="kit-t126-")
    for name, cell, corner in (("name", hn, "start"), ("kind", hk, "end")):
        r = [int(cell[0]) - 4, int(cell[1]) - 4, int(cell[2]) + 8, int(cell[3]) + 8]
        rest_p = os.path.join(d, f"{name}-rest.png")
        a.inspect.call("snapshot", path=rest_p, rect=r)
        x, y = o["x"] + cell[0] + cell[2] / 2, o["y"] + cell[1] + cell[3] / 2
        pointer("move", int(x), int(y))
        pointer("down")
        time.sleep(0.25)
        a.inspect.idle(5)
        down_p = os.path.join(d, f"{name}-down.png")
        a.inspect.call("snapshot", path=down_p, rect=r)
        pointer("move", int(x), int(y) + 200)
        time.sleep(0.1)
        pointer("up")
        time.sleep(0.3)
        rest, down = Image.open(rest_p).convert("RGB"), Image.open(down_p).convert("RGB")
        sx, sy = rest.width / r[2], rest.height / r[3]
        px = lambda im, X, Y: im.getpixel((min(im.width - 1, int((X - r[0]) * sx)), min(im.height - 1, int((Y - r[1]) * sy))))
        diff = lambda c, e: max(abs(c[i] - e[i]) for i in range(3))
        # Inside the cell, by its edges: pressed (differs from rest) all round; just outside it, not.
        # On the card's sides the first pixel is the card's hairline, drawn over what the card
        # holds: the press is looked for on the pixel next to it.
        x0, x1, y0, y1 = cell[0], cell[0] + cell[2], cell[1], cell[1] + cell[3]
        inner = [((x0 + x1) / 2, y0 + 1.5), ((x0 + x1) / 2, y1 - 0.5), (x0 + (1.5 if corner == "start" else 0.5), (y0 + y1) / 2), (x1 - (1.5 if corner == "end" else 0.5), (y0 + y1) / 2)]
        outer = [((x0 + x1) / 2, y1 + 1.5)] + ([(x1 + 1.5, (y0 + y1) / 2)] if corner == "start" else [(x0 - 1.5, (y0 + y1) / 2)])
        pressed_in = [diff(px(down, X, Y), px(rest, X, Y)) for X, Y in inner]
        pressed_out = [diff(px(down, X, Y), px(rest, X, Y)) for X, Y in outer]
        check(f"files.layout.header-press-fills-cell.{name}", all(v >= 4 for v in pressed_in) and all(v <= 1 for v in pressed_out),
              {"inside, by each edge": pressed_in, "outside": pressed_out})
        # The corner: the outermost pixel of the card's rounded corner shows the window's background
        # (as at rest), while the pixel 10 pt along the top edge, under the hairline, is pressed.
        cxp = x0 + 0.5 if corner == "start" else x1 - 0.5
        along = x0 + 10 if corner == "start" else x1 - 10
        bg = px(rest, cxp, y0 - 2)
        check(f"files.layout.header-press-clipped-to-corner.{name}", diff(px(down, cxp, y0 + 0.5), bg) <= 3 and diff(px(down, along, y0 + 1.5), px(rest, along, y0 + 1.5)) >= 4,
              {"corner pixel pressed": px(down, cxp, y0 + 0.5), "window background": bg, "10 pt along, pressed": px(down, along, y0 + 1.5), "at rest": px(rest, along, y0 + 1.5)})
    check("files.layout.header-press-sorts-nothing", "ascending" in (node(a, "files-table-h-name").get("states") or []), node(a, "files-table-h-name").get("states"))


def files():
    a = App(bundle=os.path.join(HERE, "app", "dist", "files.mjs"), size="1000x600", env={"KIT_WATCH_DRAWN": "files"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        files_layout_checks(a)
        files_checks(a)
        rings.no_ring_on_press(a, check, [x for x in ["files-sidebar-documents", first_row(a, "files-table"), "files-table-h-name", "files-back", "files-path-1"] if x and node(a, x)])
    finally:
        a.stop()


def files_ink():
    """T523: in the Files window every column's text is the primary text token, the name's ink
    and Date Modified's, Size's and Kind's alike, in a row at rest and in a selected row without the
    focus; and the accent's ink in all of them in a selected row with it (T642); light and dark (owner, 2026-12-22: "Let's have the table content text be white, not grey (change base
    component)."; until then, T191, the other columns were in the lighter secondary ink, which
    this check held, and which run 51096458417 saw fail on the new table: every column 214 in
    dark at rest). Read from the window's pixels: a column's ink is its strongest difference from
    the row's ground (the row's own pixel before the first cell's text), the name measured after
    its icon. The columns are equal within 4% of the name, and the name within 10% of the token's
    own ink over that ground (black or white at 90%, design/theme.css; a glyph's strongest pixel
    is the token's color, give or take the text's rendering)."""
    import tempfile
    d = tempfile.mkdtemp(prefix="kit-t191-")
    a = App(bundle=os.path.join(HERE, "app", "dist", "files.mjs"), size="1000x600")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        do = Answered(a)
        diff = lambda c, e: max(abs(c[i] - e[i]) for i in range(3))
        heads = {c: bounds(a, f"files-table-h-{c}") for c in ("name", "modified", "size", "kind")}

        def inks(row, name, on_accent=False):
            do.settle()
            b = bounds(a, row)
            path = os.path.join(d, f"{name}.png")
            a.inspect.call("snapshot", path=path, rect=[int(b[0]), int(b[1]), int(b[2]), int(b[3])])
            im = Image.open(path).convert("RGB")
            sx = im.width / int(b[2])
            ground = im.getpixel((int(4 * sx), im.height // 2))
            # The primary token over this ground: black at 90% in light, white at 90% in dark. On the
            # accent, its own ink, #1a1a1a in both.
            ink, cover = (0x1a, 1) if on_accent else (255 if dark else 0, 0.9)
            out = {"token": round(max(abs(cover * (ink - g)) for g in ground[:3]))}
            for c, h in heads.items():
                x0 = h[0] + (18 + 26 if c == "name" else 8) - int(b[0])
                x1 = min(h[0] + h[2] - 8 - int(b[0]), int(b[2]) - 1)
                out[c] = max(diff(im.getpixel((int(x * sx), int(y * sx))), ground)
                             for x in range(max(0, int(x0)), int(x1)) for y in range(2, int(b[3]) - 2))
            return out

        primary = lambda v: (all(abs(v[c] - v["name"]) <= 0.04 * v["name"] for c in ("modified", "size", "kind"))
                             and abs(v["name"] - v["token"]) <= 0.1 * v["token"])
        rows = [n["id"] for n in walk(node(a, "files-table-list")) if n.get("role") == "row"]
        row = rows[3]
        for dark in (False, True):
            mode = "dark" if dark else "light"
            a.inspect.call("appearance", dark=dark)
            do.settle()
            rest = inks(row, f"{mode}-rest")
            check(f"files.primary-columns.{mode}.rest", primary(rest), rest)
            do.click(row)
            sel = inks(row, f"{mode}-selected", on_accent=True)
            check(f"files.primary-columns.{mode}.selected", "selected" in (node(a, row).get("states") or []) and primary(sel), sel)
            do.click("files-search")
            sel = inks(row, f"{mode}-selected-without-focus")
            check(f"files.primary-columns.{mode}.selected-without-focus", "selected" in (node(a, row).get("states") or []) and primary(sel), sel)
            modclick(a, row, "ctrl")
    finally:
        a.stop()


def desktop_messages_commands(a):
    """Messages' menus in the global bar come from its commands (messages/commands.ts, T468)."""
    do = Answered(a)
    bar, field = "desktop-bar-messages", "desktop-messages-field"
    disabled = lambda id: "disabled" in (node(a, id).get("states") or [])
    value = lambda: node(a, field).get("value") or ""
    said = lambda: [n.get("label") for n in walk(node(a, "desktop-messages-thread")) if n.get("role") == "listitem"]

    def item(menu, id):
        """Opens the menu and gives the row, and whether it can be pressed."""
        do.click(f"{bar}-{menu}")
        row = f"{bar}-{menu}-menu-{id}"
        return row, bool(node(a, row)) and not disabled(row)

    def shut():
        do.key("Escape")

    def pick(row, can):
        """Presses the row; one that cannot be pressed closes the menu instead, which would else stay
        open over the window and hide what the check reads next."""
        if can:
            do.click(row)
        else:
            shut()

    def send_state():
        """The command, its button and its menu item: whether each can run."""
        command = next((c.get("isEnabled") for c in (a.inspect.call("commands") or {}).get("commands") or []
                        if c.get("id") == "conversation.send"), None)
        button = not disabled("desktop-messages-send")
        in_menu = item("conversation", "conversation.send")[1]
        shut()
        return [command, button, in_menu]

    do.click(field)
    empty = send_state()
    do.typed("From the menu")
    full = send_state()
    row, can = item("conversation", "conversation.send")
    others = [i for i in ("markAsRead", "markAsUnread", "delete") if not disabled(f"{bar}-conversation-menu-conversation.{i}")]
    pick(row, can)
    by_menu = [value(), "You: From the menu" in said()]
    # The field's Return runs the same send.
    do.click(field)
    do.typed("By Return")
    do.key("Return")
    by_key = [value(), "You: By Return" in said()]
    check("desktop.commands.send-menu-follows-command", empty == [False] * 3 and full == [True] * 3 and not others
          and by_menu == ["", True] and by_key == ["", True] and send_state() == [False] * 3,
          {"empty": empty, "with text": full, "menu": by_menu, "return": by_key, "others enabled": others})

    # The desktop's own Select All: Mod+A and Edit > Select All select the field's text, and the item
    # can be pressed only when there is text.
    do.click(field)
    nothing = item("edit", "edit.selectAll")[1]
    shut()
    do.typed("to be replaced")
    do.key("ctrl+a")
    do.typed("by key")
    after_key = value()
    row, can = item("edit", "edit.selectAll")
    pick(row, can)
    do.typed("by menu")
    after_menu = value()
    check("desktop.commands.select-all-in-field", not nothing and can and after_key == "by key" and after_menu == "by menu",
          {"empty": nothing, "with text": can, "after the key": after_key, "after the item": after_menu})
    do.key("ctrl+a")
    do.key("BackSpace")


def desktop_checks(a):
    """The desktop shell prototype (desktop/desktop.tsx), both layouts."""
    do = Answered(a)
    exists = lambda id: bool(node(a, id))
    D = "desktop"

    def head(app):
        t = node(a, f"{D}-{app}-title")
        hs = [n.get("label") for n in walk(t) if n.get("role") == "heading"] if t else []
        return hs[0] if hs else None

    def app_name():
        n = node(a, f"{D}-app-name")
        return n.get("label") if n else None

    def covers():
        return [app for app in ("files", "messages") if exists(f"{D}-{app}-cover")]

    def settle():
        a.inspect.idle(5)
        time.sleep(0.3)

    # Layout A: the global menu bar and the dock. Messages focused and in front.
    check("desktop.bar.opens", app_name() == "Messages" and covers() == ["files"] and exists(f"{D}-bar-messages-conversation")
          and not exists(f"{D}-bar-files-go") and not exists(f"{D}-taskbar"), [app_name(), covers()])
    check("desktop.bar.a11y", node(a, f"{D}-menubar").get("role") == "group" and node(a, f"{D}-menubar").get("label") == "Menu Bar"
          and node(a, f"{D}-dock").get("role") == "toolbar" and node(a, f"{D}-dock-files").get("role") == "button"
          and node(a, f"{D}-dock-files").get("label") == "Files" and node(a, f"{D}-files-cover").get("label") == "Activate Files"
          and node(a, f"{D}-bar-messages-file").get("role") == "button",
          [node(a, f"{D}-menubar").get("role"), node(a, f"{D}-dock-files").get("label"), node(a, f"{D}-files-cover").get("label")])
    desktop_messages_commands(a)
    # A press on the unfocused window focuses it and does nothing else: the row under it is not
    # selected (the first press goes to the cover).
    files_head = head("files")
    click(a, f"{D}-files-cover")
    settle()
    check("desktop.bar.press-focuses-window", app_name() == "Files" and covers() == ["messages"] and exists(f"{D}-bar-files-go")
          and not exists(f"{D}-bar-messages-conversation") and head("files") == files_head,
          [app_name(), covers(), head("files"), files_head])
    # A press on the background focuses none: no app name or menus in the bar, both windows inactive.
    x, y = bounds(a, f"{D}-dock")[:2]
    pointer("move", int(x) - 200, int(y) - 40)
    pointer("click")
    do.settle()
    check("desktop.bar.background-focuses-none", app_name() is None and covers() == ["files", "messages"] and not exists(f"{D}-bar-files-file"),
          [app_name(), covers()])
    # The dock focuses an app.
    do.click(f"{D}-dock-messages")
    check("desktop.bar.dock-focuses", app_name() == "Messages" and covers() == ["files"], [app_name(), covers()])
    do.click(f"{D}-dock-files")
    # The global menus act on the focused app: Go > Downloads, then File > New Folder.
    do.click(f"{D}-bar-files-go")
    opened = exists(f"{D}-bar-files-go-menu")
    open_states = node(a, f"{D}-bar-files-go").get("states") or []
    do.click(f"{D}-bar-files-go-menu-go.place:downloads")
    check("desktop.bar.menu-go", opened and "expanded" in open_states and head("files") == "Downloads" and not exists(f"{D}-bar-files-go-menu"),
          [opened, open_states, head("files")])
    before = node(a, f"{D}-files-title")
    n_before = [n.get("label") for n in walk(before) if n.get("label")]
    do.click(f"{D}-bar-files-file")
    disabled = "disabled" in (node(a, f"{D}-bar-files-file-menu-file.newWindow").get("states") or [])
    do.click(f"{D}-bar-files-file-menu-file.newFolder")
    n_after = [n.get("label") for n in walk(node(a, f"{D}-files-title")) if n.get("label")]
    check("desktop.bar.menu-new-folder", disabled and n_after != n_before and any("untitled folder" in str(n.get("label", "")).lower()
          for n in walk(node(a, f"{D}-files-table-list"))), [disabled, n_before, n_after])
    # Edit > Select All runs in the panel that has the focus: the table, after a press on a row.
    # A row in view: the list draws rows above and below its viewport too.
    first = next((n.get("id") for n in walk(node(a, f"{D}-files-table-list")) if n.get("role") == "row"
                  and in_view(a, f"{D}-files-table-list", n.get("id"))[0]), None)
    if first:
        do.click(first)
    do.click(f"{D}-bar-files-edit")
    item = node(a, f"{D}-bar-files-edit-menu-edit.selectAll")
    enabled = bool(item) and "disabled" not in (item.get("states") or [])
    do.click(f"{D}-bar-files-edit-menu-edit.selectAll")
    rows_now = [n for n in walk(node(a, f"{D}-files-table-list")) if n.get("role") == "row"]
    check("desktop.bar.menu-select-all-in-table", enabled and rows_now and all("selected" in (n.get("states") or []) for n in rows_now),
          {"row pressed": first, "item": item and item.get("states"), "rows": len(rows_now),
           "selected": sum("selected" in (n.get("states") or []) for n in rows_now)})
    do.key("Escape")
    # The menu bar: with a menu open, the pointer on another title opens that one in its place
    # (no press), and Right moves on to the next; every row of every menu is the one menu size.
    titles = {t: centre(a, f"{D}-bar-files-{t}") for t in ("file", "edit", "view", "go", "window", "help")}
    bar_open = lambda: [t for t in titles if exists(f"{D}-bar-files-{t}-menu")]
    rows = {}
    x, y = titles["file"]
    pointer("move", int(x), int(y))
    pointer("click")
    do.settle()
    seen = [bar_open()]
    rows.update(item_rows(a))
    for t in ("edit", "view", "go"):
        x, y = titles[t]
        pointer("move", int(x), int(y))
        wait_for(lambda: bar_open() == [t])
        do.settle()
        seen.append(bar_open())
        rows.update(item_rows(a))
    pointer("move", 700, 600)
    do.key("Right")
    seen.append(bar_open())
    rows.update(item_rows(a))
    do.key("Escape")
    check("desktop.bar.menus-switch", seen == [["file"], ["edit"], ["view"], ["go"], ["window"]] and not bar_open(), seen)
    off = {k: [h for _, h in v if h is None or abs(h - MENU_ROW) > 0.1] for k, v in rows.items()}
    check("desktop.bar.one-item-size", len(rows) >= 5 and not any(off.values()), {"surfaces": sorted(rows), "off": {k: v for k, v in off.items() if v}})

    def no_hover_change(name, ids):
        # Each piece is painted the same in every frame while the pointer crosses them.
        a.inspect.call("lists", record=True)
        for id in ids:
            x, y = centre(a, id)
            pointer("move", int(x), int(y))
            time.sleep(0.15)
        pointer("move", 5, 450)
        settle()
        drawn = a.inspect.call("lists", record=False).get("drawn") or []
        changed = {}
        for id in ids:
            # `shown`: the fill with a pressed or hovered replacement applied, as the frame paints it.
            fills = {str(((f.get("nodes") or {}).get(id, {}).get("fill"), (f.get("nodes") or {}).get(id, {}).get("shown")))
                     for f in drawn if id in (f.get("nodes") or {})}
            if len(fills) > 1:
                changed[id] = sorted(fills)
        check(name, len(drawn) > 0 and not changed, [len(drawn), changed])

    # Nothing changes on hover in the dock or the menu bar.
    no_hover_change("desktop.bar.no-hover-change", [f"{D}-dock-files", f"{D}-dock-messages", f"{D}-bar-files-view", f"{D}-bar-files-help"])

    # Layout B: the menus in each window, the taskbar.
    a.action("test-layout")
    do.settle()
    check("desktop.task.opens", not exists(f"{D}-menubar") and exists(f"{D}-taskbar") and exists(f"{D}-window-files-go")
          and exists(f"{D}-window-messages-conversation") and covers() == ["files"]
          and "selected" in (node(a, f"{D}-taskbar-messages").get("states") or [])
          and "selected" not in (node(a, f"{D}-taskbar-files").get("states") or []),
          [covers(), node(a, f"{D}-taskbar-messages").get("states"), node(a, f"{D}-taskbar-files").get("states")])
    # The window controls at the end, close outermost.
    xs = {k: bounds(a, f"{D}-files-{k}")[0] for k in ("close", "minimize", "zoom")}
    fx = bounds(a, f"{D}-files")
    check("desktop.task.controls-at-end", xs["zoom"] < xs["minimize"] < xs["close"] and xs["close"] > fx[0] + fx[2] - 40, [xs, fx])
    # A press on an inactive window's menu title only focuses the window (the cover takes it).
    click(a, f"{D}-window-files-go")
    settle()
    check("desktop.task.first-press-focuses-only", covers() == ["messages"] and not exists(f"{D}-window-files-go-menu")
          and "selected" in (node(a, f"{D}-taskbar-files").get("states") or []), [covers(), exists(f"{D}-window-files-go-menu")])
    do.click(f"{D}-window-files-go")
    opened = exists(f"{D}-window-files-go-menu")
    do.click(f"{D}-window-files-go-menu-go.place:pictures")
    check("desktop.task.menu-in-window", opened and head("files") == "Pictures", [opened, head("files")])
    # Nothing changes on hover in the taskbar or the window's menu row.
    no_hover_change("desktop.task.no-hover-change", [f"{D}-taskbar-files", f"{D}-taskbar-messages", f"{D}-window-files-view", f"{D}-window-files-help"])
    # The taskbar focuses an app; the background focuses none.
    do.click(f"{D}-taskbar-messages")
    check("desktop.task.taskbar-focuses", covers() == ["files"] and "selected" in (node(a, f"{D}-taskbar-messages").get("states") or []), covers())
    x, y = bounds(a, f"{D}-taskbar")[:2]
    pointer("move", int(x) + 700, int(y) - 60)
    pointer("click")
    do.settle()
    check("desktop.task.background-focuses-none", covers() == ["files", "messages"]
          and not any("selected" in (node(a, f"{D}-taskbar-{p}").get("states") or []) for p in ("files", "messages")), covers())


def desktop():
    a = App(bundle=os.path.join(HERE, "app", "dist", "desktop.mjs"), size="1440x900",
            env={"KIT_WATCH_DRAWN": "desktop-dock-*,desktop-bar-*,desktop-taskbar-*,desktop-window-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        desktop_checks(a)
    finally:
        a.stop()


def materials_checks(a):
    """The Materials desktop example (materials/materialsDesktop.tsx): windows move by their title bars,
    with real pointer input; the window pressed comes to the front; a drag ends where the pointer
    took it, never past it, also when the app answers each move late (T115)."""
    from kitapp import window_rect

    def place(id):
        return bounds(a, f"mat-desk-{id}")

    def front():
        ids = [n.get("id") for n in walk(a.tree()) if n.get("id") in ("mat-desk-files-place", "mat-desk-messages-place")]
        return ids[-1][len("mat-desk-"):-len("-place")] if ids else None

    def settle():
        a.inspect.idle(5)
        time.sleep(0.3)

    def bar_point(id):
        # On the title bar's empty stretch, in screen pixels (scale 1): Files' middle; Messages'
        # end part, which Files (in front, where it starts) does not cover.
        b, o = place(id), window_rect(a.p.pid)
        # 4 pt down: above the toolbar's controls, inside the 8 pt toolbar inset (T126).
        return int(o["x"] + b[0] + b[2] * (0.5 if id == "files" else 0.85)), int(o["y"] + b[1] + 4)

    def raw(*cmd):
        send_input(" ".join(str(c) for c in cmd) + "\n")

    def drag(id, by, steps=12, pause=0.016):
        """Presses `id`'s title bar, moves by `by` in `steps`, releases; the frames drawn meanwhile."""
        x, y = bar_point(id)
        pointer("move", x, y)
        a.inspect.call("lists", record=True)
        raw("down")
        time.sleep(0.05)
        for i in range(1, steps + 1):
            raw("move", x + round(by[0] * i / steps), y + round(by[1] * i / steps))
            time.sleep(pause)
        time.sleep(0.05)
        raw("up")
        settle()
        return a.inspect.call("lists", record=False).get("drawn", [])

    def within(drawn, id, start, by):
        # Every frame's window between where it started and where the pointer took it, per axis.
        lo = [min(start[k], start[k] + by[k]) - 0.01 for k in (0, 1)]
        hi = [max(start[k], start[k] + by[k]) + 0.01 for k in (0, 1)]
        xs = [f["nodes"][f"mat-desk-{id}"]["rect"][:2] for f in drawn if f"mat-desk-{id}" in f.get("nodes", {})]
        bad = [r for r in xs if not (lo[0] <= r[0] <= hi[0] and lo[1] <= r[1] <= hi[1])]
        return bad, len(xs)

    check("materials.front-at-start", front() == "messages", front())
    # A press on the back window's title bar brings it to the front, and a press alone moves nothing.
    f0 = place("files")
    x, y = bar_point("files")
    pointer("move", x, y)
    pointer("click")
    settle()
    check("materials.press-to-front", front() == "files" and place("files")[:2] == f0[:2], [front(), f0, place("files")])
    # A drag: the window ends where the pointer took it, every frame on the way between.
    for name, by in (("drag", (150, 120)), ("drag-back", (-150, -120))):
        start = place("files")
        drawn = drag("files", by)
        end = place("files")
        bad, n = within(drawn, "files", start, by)
        check(f"materials.{name}-lands", end[0] == start[0] + by[0] and end[1] == start[1] + by[1], [start, by, end])
        check(f"materials.{name}-no-overshoot", n > 0 and not bad, [n, bad[:5]])
    # Dragged by its own title bar, the front window goes over the other: Messages back to front.
    start = place("messages")
    drag("messages", (-200, -60))
    check("materials.drag-other-to-front", front() == "messages" and place("messages")[0] == start[0] - 200, [front(), start, place("messages")])
    # The window recorded that drag itself (the `drags` request, docs/protocol.md, "Drag
    # delay"): every input shown by a frame (but the press and the release, when they change
    # nothing the app draws), with a delay and each stage of the trip.
    rec = a.inspect.call("drags")
    g = rec.get("last") or {}
    stages = g.get("stages") or {}
    check("materials.drag-recorded",
          g.get("inputs", 0) >= 12 and g.get("inputs") - 2 <= g.get("shown", 0) <= g.get("inputs") and (g.get("delay") or {}).get("median", 0) > 0
          and all(stages.get(k) for k in ("input-ui", "ui-received", "received-handled", "handled-committing", "committing-sent",
                                          "sent-submitted", "submitted-applied", "applied-encoded", "encoded-presented"))
          # One clock for every stage: the app's are not ahead of the backend's.
          and stages["sent-submitted"]["worst"] >= 0 and stages["ui-received"]["median"] >= 0
          # Each frame's own parts on the interface thread.
          and all((rec.get("frames") or {}).get(k) for k in ("interval", "busy", "update", "encode")) and (rec.get("frames") or {}).get("slowest"),
          {"inputs": g.get("inputs"), "shown": g.get("shown"), "delay": g.get("delay"), "stages": sorted(k for k, v in stages.items() if v),
           "sent-submitted": stages.get("sent-submitted"), "frames": sorted(k for k, v in (rec.get("frames") or {}).items() if v)})
    # The app answering each move 40 ms late: the window still lands where the pointer is, and
    # never past it (a drag placed from where it was last drawn would overshoot here).
    a.action("test-slow")
    settle()
    start = place("messages")
    by = (180, 90)
    drawn = drag("messages", by, steps=20, pause=0.008)
    # The app is still answering the moves after the release (20 moves, 40 ms each): wait for
    # the window to stop.
    end, until = place("messages"), time.time() + 5
    while time.time() < until:
        time.sleep(0.25)
        now = place("messages")
        if now == end:
            break
        end = now
    bad, n = within(drawn, "messages", start, by)
    check("materials.slow-lands", end[0] == start[0] + by[0] and end[1] == start[1] + by[1], [start, by, end])
    check("materials.slow-no-overshoot", n > 0 and not bad, [n, bad[:5]])
    # Still answering 40 ms late, 120 moves in two seconds: the moves the app has not reached are
    # merged (T119), so after the release the window is where the pointer left it within a few
    # answers. Unmerged, the app would have answered at most 50 of them by the release and would
    # still owe 70 (2.8 s): the bound, 1.2 s, leaves a loaded runner (whose frames and answers
    # are slower; 0.5 to 0.7 s seen on CI, 0.12 s on an idle machine) room on both sides.
    start = place("messages")
    x, y = bar_point("messages")
    pointer("move", x, y)
    raw("down")
    time.sleep(0.05)
    for i in range(1, 121):
        raw("move", x - (i * 3) // 2, y + (i % 2))
        time.sleep(1 / 60)
    raw("move", x - 180, y + 40)
    time.sleep(0.02)
    raw("up")
    t_up, target, end = time.time(), (start[0] - 180, start[1] + 40), None
    while time.time() < t_up + 5:
        end = place("messages")
        if end[0] == target[0] and end[1] == target[1]:
            break
        time.sleep(0.02)
    late = time.time() - t_up
    check("materials.slow-keeps-up", end[0] == target[0] and end[1] == target[1] and late <= 1.2,
          f"landed {end[:2]} (want {list(target)}) {late * 1000:.0f} ms after the release")
    # A cancel (Escape while pressed) is never merged away: the window goes back to its place.
    settle()
    start = place("messages")
    x, y = bar_point("messages")
    pointer("move", x, y)
    raw("down")
    time.sleep(0.05)
    for i in range(1, 21):
        raw("move", x + i * 4, y + i * 2)
        time.sleep(1 / 60)
    key("Escape")
    raw("up")
    time.sleep(0.2)
    end, until = place("messages"), time.time() + 5
    while time.time() < until and end[:2] != start[:2]:
        time.sleep(0.1)
        end = place("messages")
    check("materials.slow-cancel-restores", end[:2] == start[:2], [start, end])
    # Following the pointer (T135, docs/drags.md), still answering 40 ms late: each frame shows
    # the window at every move the interface thread had handled before the frame started, not
    # where the app had got to. Moves 4 pt right at 60 a second; the times are the window's own
    # (its record of the drag, `drags`, and of its frames, `lists`), so the input's trip to the
    # window is not counted.
    settle()
    start = place("messages")
    x, y = bar_point("messages")
    pointer("move", x, y)
    raw("down")
    time.sleep(0.1)
    a.inspect.call("lists", record=True)
    o = Others(os.getpgid(a.p.pid))
    # At 30 moves a second, so that a slow runner still draws several frames meanwhile.
    for i in range(1, 31):
        raw("move", x + 4 * i, y)
        time.sleep(1 / 30)
    time.sleep(0.1)
    o.stop()
    frames = a.inspect.call("lists", record=False)
    raw("up")
    time.sleep(0.2)
    rec = a.inspect.call("drags")
    moves = [m for m in rec.get("inputs", []) if m.get("phase") == "move"][-30:]
    # Each move's travel, in order, and when the interface thread handled it.
    handled = [(m["input"] + m["ui"], 4 * (k + 1)) for k, m in enumerate(moves)]
    behind, shown = [], 0
    for f in frames.get("drawn", []):
        r = f.get("nodes", {}).get("mat-desk-messages", {}).get("rect")
        # `at`: the frame has been built (its handlers, view and layout done); an input handled
        # more than 5 ms before (the update's time and more) was handled before it began.
        began = f.get("at", 0) - 5
        if not r:
            continue
        shown += 1
        due = [t for (w, t) in handled if w < began]
        if due and r[0] - start[0] < due[-1] - 0.01:
            behind.append([round(r[0] - start[0], 1), due[-1]])
    # A frame behind its moves, or moves lost, fail whatever the load. How many frames were drawn
    # in the second of moves is a timing: judged only with two cores free and the window's threads
    # waiting at most 15 ms a move for one (the rule of canvas.switch, tests/conformance/run.py);
    # a loaded arm64 runner drew 3 (run 50239108478).
    free = None if o.cores is None else round(o.cpus - o.cores, 2)
    wait = None if o.waited_ms is None else round(o.waited_ms / 30, 1)
    seen = {"moves": len(moves), "shown": shown, "behind": behind[:6], "free_cores": free, "wait_ms_per_move": wait}
    if len(moves) == 30 and not behind and shown < 4 and (free is None or free < 2 or wait is None or wait > 15):
        not_judged("materials.follow-first-frame", "too few frames on a loaded machine", seen)
    else:
        check("materials.follow-first-frame", len(moves) == 30 and shown >= 4 and not behind, seen)
    # The record says the same. What this guards: that the moves of a followed drag go through
    # the interface thread's own placement (`followed`), not only through the app, and that this
    # is the shorter way to the screen. Judged in proportions, so that a runner several times
    # slower still clears it: most of the gesture's moves (three in four of those the window
    # numbered; the slowest runner seen counted 29 of 30, where a fixed count of 30 failed) were
    # drawn by following, and their delay is at most three quarters of the trip through the app
    # (here the app answers 40 ms late, so following is about half: 230 against 467 ms on the
    # slowest runner seen, 53 against 101 on a quick one).
    last = rec.get("last") or {}
    st = last.get("stages") or {}
    fol, delay = st.get("input-followed") or {}, last.get("delay") or {}
    numbered = len(moves)
    check("materials.follow-recorded",
          numbered > 0 and fol.get("n", 0) >= 0.75 * numbered and fol.get("median", 1e9) <= 0.75 * delay.get("median", 0),
          {"moves numbered": numbered, "followed": fol, "delay": delay})
    end, until = place("messages"), time.time() + 5
    while time.time() < until and end[0] != start[0] + 120:
        time.sleep(0.1)
        end = place("messages")
    check("materials.follow-lands", end[0] == start[0] + 120 and end[1] == start[1], [start, end])
    # Pressed again at once, the app 40 ms late on each input. The window holds a press until the
    # app has answered what came before it (backend-rune's busy.rs, T444), so the second drag
    # starts from the app's own placement. No frame shows the window going back, and it lands
    # where the pointer took it over both drags.
    settle()
    start = place("messages")
    x, y = bar_point("messages")
    pointer("move", x, y)
    a.inspect.call("lists", record=True)
    raw("down")
    time.sleep(0.05)
    for i in range(1, 36):
        raw("move", x - 6 * i, y)
        time.sleep(1 / 60)
        if i == 20:
            raw("up")
            raw("down")
    raw("up")
    end, until = place("messages"), time.time() + 5
    while time.time() < until and end[0] != start[0] - 210:
        time.sleep(0.1)
        end = place("messages")
    settle()
    drawn = a.inspect.call("lists", record=False).get("drawn", [])
    shown = [(f["at"], f["nodes"]["mat-desk-messages"]["rect"][0]) for f in drawn if "mat-desk-messages" in f.get("nodes", {})]
    back = [(p, q) for (_, p), (_, q) in zip(shown, shown[1:]) if q > p + 0.01]
    # As in follow-first-frame, over both presses: each frame shows at least the travel of every
    # input handled before it began. Moves that reach the window in one frame are merged into the
    # last of them (those behind the held press are), so the n-th move handled has gone at least
    # n steps; a release has gone all of its press's.
    inputs = a.inspect.call("drags").get("inputs", [])
    downs = [i for i, m in enumerate(inputs) if m.get("phase") == "down"][-2:]
    inputs = inputs[downs[0]:] if len(downs) == 2 else []
    phases = "".join({"down": "D", "move": "m", "up": "U"}.get(m.get("phase"), "?") for m in inputs)
    both = re.fullmatch(r"D(m{1,20})U(D)(m{1,15})U", phases)
    travel, ups, handled = 0, [120, 210], []
    for m in inputs if both else []:
        travel = ups.pop(0) if m["phase"] == "up" else travel + (6 if m["phase"] == "move" else 0)
        handled.append((m["input"] + m["ui"], travel))
    behind = []
    for at, x in shown:
        due = [t for (w, t) in handled if w < at - 5]
        if due and start[0] - x < due[-1] - 0.01:
            behind.append([round(start[0] - x, 1), due[-1]])
    check("materials.follow-press-again",
          both is not None and len(shown) > 5 and not back and not behind
          and end[0] == start[0] - 210 and end[1] == start[1],
          {"start": start, "end": end, "phases": phases, "back": back[:5], "behind": behind[:5], "shown": [round(start[0] - x) for _, x in shown]})
    # Back where it was, clear of the rows of Files that the checks after this one press.
    drag("messages", (210, 0))
    until = time.time() + 5
    while time.time() < until and place("messages") != start:
        time.sleep(0.1)
    # An app that places the window elsewhere than the declaration said: `test-loose` drops the
    # declared limit below the menu bar, which the app still keeps. Dragged up past the bar, the
    # window ends where the app put it, and no frame shows it going back along x.
    a.action("test-loose")
    settle()
    start = place("messages")
    by = (120, -(start[1] + 100))
    drawn = drag("messages", by, steps=20, pause=0.016)
    end, until = place("messages"), time.time() + 5
    while time.time() < until:
        time.sleep(0.25)
        now = place("messages")
        if now == end:
            break
        end = now
    xs = [f["nodes"]["mat-desk-messages"]["rect"][0] for f in drawn if "mat-desk-messages" in f.get("nodes", {})]
    back = [(p, q) for p, q in zip(xs, xs[1:]) if q < p - 0.01]
    check("materials.follow-app-decides", end[0] == start[0] + 120 and end[1] == 28 and xs and not back,
          {"start": start, "end": end, "frames": len(xs), "back": back[:5]})
    a.action("test-loose")
    a.action("test-slow")
    settle()
    looks_checks(a, bar_point)


def looks_checks(a, bar_point):
    """T127's switches on the Materials desktop example: each starts where it was (the window
    material A, the selections Today), and each changes what is drawn when pressed, read from
    pictures of the parts it paints."""
    do = Answered(a)
    from collections import Counter
    shots = os.path.join(KIT, "tests", "results", "looks")
    os.makedirs(shots, exist_ok=True)

    def checked(id):
        return "checked" in (node(a, id).get("states") or [])

    def colour(id, name):
        """The most common colour of `id`'s picture: its fill, under its text."""
        p = os.path.join(shots, f"{name}.png")
        a.inspect.call("snapshot", path=p, id=id)
        im = Image.open(p).convert("RGB")
        return Counter(im.getdata()).most_common(1)[0][0]

    def mean(id, name):
        p = os.path.join(shots, f"{name}.png")
        a.inspect.call("snapshot", path=p, id=id)
        im = Image.open(p).convert("RGB")
        px = list(im.getdata())
        return tuple(round(sum(c[k] for c in px) / len(px)) for k in range(3))

    def pick(id):
        do.click(id)

    # The defaults: nothing already seen changes.
    check("looks.defaults", checked("mat-desk-chrome-material") and checked("mat-desk-looks-list-today") and checked("mat-desk-looks-sidebar-today"),
          [checked("mat-desk-chrome-material"), checked("mat-desk-looks-list-today"), checked("mat-desk-looks-sidebar-today")])
    # The window's chrome: opaque (the chrome tone, T061) paints Files' sidebar otherwise than the
    # material over the wallpaper; back to the material, as before.
    side = "mat-desk-files-sidebar"
    under_m = mean(side, "material")
    pick("mat-desk-chrome-opaque")
    under_o = mean(side, "opaque")
    pick("mat-desk-chrome-material")
    again = mean(side, "material-again")
    check("looks.material-switches", checked("mat-desk-chrome-material") and max(abs(under_o[k] - under_m[k]) for k in range(3)) >= 6
          and max(abs(again[k] - under_m[k]) for k in range(3)) <= 2,
          [under_m, under_o, again])
    # Files in front, so its window is active; then a row of its table pressed (the table has the focus).
    x, y = bar_point("files")
    pointer("move", x, y)
    pointer("click")
    do.settle()
    row = None
    for n in walk(node(a, "mat-desk-files-table")):
        if n.get("role") == "row" and str(n.get("id", "")).startswith("mat-desk-files-table-") and "header" not in str(n.get("id")):
            row = n["id"]
            break
    pick(row)
    today = colour(row, "row-today")
    # Today is a table's own look, the accent (#f0b100) while it has the focus (T642). The switch takes
    # the press, so the row is pressed again to give the table the focus back.
    pick("mat-desk-looks-list-accent")
    pick(row)
    accent = colour(row, "row-accent")
    # Gray: the same with the focus as without it.
    pick("mat-desk-looks-list-fill")
    pick(row)
    gray = colour(row, "row-gray")
    # Tint: a tint of the accent, focused or not.
    pick("mat-desk-looks-list-tint")
    tint = colour(row, "row-tint")
    # The switch has the focus, so Today is gray, until the row is pressed.
    pick("mat-desk-looks-list-today")
    away = colour(row, "row-today-away")
    pick(row)
    back = colour(row, "row-today-again")
    yellow = lambda c: c[0] - c[2]
    check("looks.selection-switches",
          abs(accent[0] - 0xf0) <= 6 and abs(accent[1] - 0xb1) <= 6 and accent[2] <= 8 and today == accent == back
          and yellow(gray) < 12 and away == gray and yellow(tint) > 40 and sum(tint) > sum(accent),
          {"today": today, "accent": accent, "gray": gray, "tint": tint, "today without the focus": away, "today again": back})
    # The sidebar's: Tint paints the selected place's row with the accent's tint; Today, as before.
    # (Means: the row is over the translucent chrome, whose pixels vary with what is behind.)
    place = next((n["id"] for n in walk(node(a, side)) if "selected" in (n.get("states") or []) and n.get("role") == "treeitem"), None)
    s_today = mean(place, "side-today")
    pick("mat-desk-looks-sidebar-tint")
    s_tint = mean(place, "side-tint")
    pick("mat-desk-looks-sidebar-today")
    s_back = mean(place, "side-today-again")
    check("looks.sidebar-switches", yellow(s_tint) > yellow(s_today) + 25 and max(abs(s_back[k] - s_today[k]) for k in range(3)) <= 2,
          {"today": s_today, "tint": s_tint, "today again": s_back})


def corners_checks(a):
    """The screen corners to try (T133, desktop/screen-corners.ts, materials/cornersDesktop.tsx): the
    switch is there and square by default (the desktop drawn as before: its corner pixels are the
    menu bar's and the wallpaper's). With a radius chosen, for each of the top bar's five fits:
    the four corner pixels are black; the bar's first and last items lie inside the screen's
    curve, clear of it by at least their own distance from the top edge (a floating strip's: by
    at least the strip's gap to the edge), and a strip's items clear its own rounded ends by their
    distance from its top. The capsule's ends are half its height. The black bar: the band is
    black edge to edge, and the area under it has rounded corners at its top too (the pixels just
    under the bar at the screen's sides are black). The curves are the renderer's continuous
    corners: a quarter superellipse of 1.25 r, exponent 2^1.5; once 1.25 r reaches half the
    shorter side, of that half side, exponent 2.1435."""
    do = Answered(a)
    import tempfile
    from PIL import Image
    W, H, BAR_H = 1200, 760, 28

    def shape(r, side=float("inf")):
        m = side / 2
        return (m, 2.14354693) if r >= m else (min(1.25 * r, m), 2 ** 1.5)

    def curve(c, steps=96):
        e, n = c
        return [(e - e * math.cos(k / steps * math.pi / 2) ** (2 / n), e - e * math.sin(k / steps * math.pi / 2) ** (2 / n)) for k in range(steps + 1)]

    def inside(c, x, y):
        e, n = c
        if x < 0 or y < 0:
            return False
        if x >= e or y >= e:
            return True
        return ((e - x) / e) ** n + ((e - y) / e) ** n <= 1

    def clear(c, x0, y0, x1, y1):
        # The rect (corner frame) against the curve: -1 when its corner is outside the shape.
        if not inside(c, x0, y0):
            return -1
        return min(math.hypot(max(x0 - px, 0, px - x1), max(y0 - py, 0, py - y1)) for px, py in curve(c))

    def ends():
        # The bar's first and last items, by their place in the bar (the inspect tree's children).
        items = [c for c in node(a, "mat-menubar").get("children", []) if (c.get("bounds") or [0, 0, 0, 0])[3] > 0]
        return items[0]["bounds"], items[-1]["bounds"]

    def picture():
        p = os.path.join(tempfile.mkdtemp(prefix="kit-corners-"), "screen.png")
        a.inspect.call("snapshot", path=p, rect=[0, 0, W, H])
        im = Image.open(p).convert("RGB")
        s = im.width / W
        return lambda x, y: im.getpixel((min(round(x * s), im.width - 1), min(round(y * s), im.height - 1)))

    def corner_pixels(px):
        return [px(0, 0), px(W, 0), px(0, H), px(W, H)]

    def settle():
        a.inspect.idle(5)
        time.sleep(0.3)

    black = lambda p: max(p) <= 8
    states = lambda id: node(a, id).get("states") or []
    check("corners.switch", node(a, "corners-radius").get("role") == "radiogroup" and node(a, "corners-radius").get("label") == "Screen corners"
          and [c.get("label") for c in node(a, "corners-radius").get("children", [])] == ["Square", "10", "16", "22"]
          and [c.get("label") for c in node(a, "corners-bar").get("children", [])] == ["Items clear the curve", "On the corner's center", "Floating strip", "Capsule", "Black bar"],
          [node(a, "corners-radius").get("label"), [c.get("label") for c in node(a, "corners-radius").get("children", [])],
           [c.get("label") for c in node(a, "corners-bar").get("children", [])]])
    px = corner_pixels(picture())
    first, last = ends()
    check("corners.default-square", "checked" in states("corners-radius-square") and not any(black(p) for p in px)
          and bounds(a, "mat-menubar") == [0.0, 0.0, 1200.0, 28.0] and first[0] == 16.0 and abs(W - (last[0] + last[2]) - 16) < 0.01,
          {"square": states("corners-radius-square"), "corners": px, "bar": bounds(a, "mat-menubar"), "first": first, "last": last})
    for radius in (10, 16, 22):
        a.action(f"corners-radius-r{radius}")
        for fit in ("clear", "centre", "float", "capsule", "black"):
            a.action(f"corners-bar-{fit}")
            do.settle()
            pic = picture()
            px = corner_pixels(pic)
            first, last = ends()
            bar = bounds(a, "mat-menubar")
            strip = fit in ("float", "capsule")
            # Each end item in its own corner's frame (the end one mirrored).
            f = (first[0], first[1], first[0] + first[2], first[1] + first[3])
            l = (W - last[0] - last[2], last[1], W - last[0], last[1] + last[3])
            need = (lambda rect: (bar[1] if strip else rect[1]) - 0.25)
            screen = shape(radius)
            cf, cl = clear(screen, *f), clear(screen, *l)
            seen = {"corners": px, "bar": bar, "first": [round(v, 1) for v in f], "clear": round(cf, 2), "last": [round(v, 1) for v in l], "clear_last": round(cl, 2)}
            ok = "checked" in states(f"corners-radius-r{radius}") and "checked" in states(f"corners-bar-{fit}") and all(black(p) for p in px) and cf >= need(f) and cl >= need(l)
            if strip:
                # Against the strip's own ends: its radius the screen's less the gap (float, at
                # most half its height) or half its height (capsule).
                sr = bar[3] / 2 if fit == "capsule" else min(max(radius - bar[1], 0), bar[3] / 2)
                own = shape(sr, bar[3])
                sf = clear(own, f[0] - bar[0], f[1] - bar[1], f[2] - bar[0], f[3] - bar[1])
                sl = clear(own, l[0] - bar[0], l[1] - bar[1], l[2] - bar[0], l[3] - bar[1])
                seen.update({"strip_radius": sr, "clear_strip": round(sf, 2), "clear_strip_last": round(sl, 2)})
                ok = ok and sf >= f[1] - bar[1] - 0.25 and sl >= l[1] - bar[1] - 0.25
                if fit == "capsule":
                    ok = ok and bar[3] == BAR_H and bar[1] >= 6
            if fit == "black":
                # The band: black at its middle and its ends; the area's top corners: black just
                # under the band at the screen's sides, the wallpaper further in.
                band = [pic(W / 2, 2), pic(1, BAR_H / 2), pic(W - 1, BAR_H / 2)]
                area = [pic(0.5, BAR_H + 0.5), pic(W - 0.5, BAR_H + 0.5)]
                inner = pic(1.25 * radius + 4, BAR_H + 1.25 * radius + 4)
                seen.update({"band": band, "area_top_corners": area, "inside": inner})
                ok = ok and bar == [0.0, 0.0, 1200.0, 28.0] and all(black(p) for p in band + area) and not black(inner)
            check(f"corners.r{radius}-{fit}", ok, seen)
    a.action("corners-bar-clear")
    a.action("corners-radius-square")
    do.settle()
    # The other switches hold across these (T127): a window material and the selection looks,
    # chosen, stay chosen through a new corner, the two newer top bars (the black bar moves the
    # window material's control off the band) and a new case, which draw the desktop again from
    # scratch; then everything back as it was.
    picked = ("mat-desk-chrome-opaque", "mat-desk-looks-list-tint", "mat-desk-looks-sidebar-accent")
    for id in picked:
        a.action(id)
    a.action("corners-radius-r16")
    settle()
    after_corner = [("checked" in states(id)) for id in picked]
    after_bars = []
    for fit in ("capsule", "black"):
        a.action(f"corners-bar-{fit}")
        settle()
        after_bars += [("checked" in states(id)) for id in picked]
    a.action("corners-bar-clear")
    a.action("corners-case-corners")
    settle()
    after_case = [("checked" in states(id)) for id in picked]
    a.action("corners-case-free")
    a.action("corners-radius-square")
    a.action("mat-desk-chrome-material")
    a.action("mat-desk-looks-list-today")
    a.action("mat-desk-looks-sidebar-today")
    settle()
    check("corners.switches-kept", all(after_corner) and all(after_bars) and all(after_case) and "checked" in states("mat-desk-chrome-material"),
          {"after a new corner": after_corner, "after the capsule and the black bar": after_bars, "after a new case": after_case})


def corners():
    a = App(bundle=os.path.join(HERE, "app", "dist", "corners.mjs"), size="1200x820")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        corners_checks(a)
    finally:
        a.stop()


def blur_keep():
    """The software painter keeps a backdrop blur's result while the pixels under it are unchanged
    (kit/patches/rune: the CPU blur keep, T135): the Materials desktop's windows dragged through
    a fixed sequence twice, with the keep off (RUNE_CPU_BLUR_KEEP=0) and on, a screenshot of the
    window mid-drag and after each drag. The shots must be byte-identical, and with the keep on
    the frames must cost less (the still window's blurs are not computed again while the other
    moves under nothing of theirs): a timing check, not judged on a busy machine."""
    from kitapp import screenshot, Others
    import filecmp, shutil, tempfile

    def raw(*c):
        send_input(" ".join(str(x) for x in c) + "\n")

    def run(keep, out):
        os.makedirs(out, exist_ok=True)
        a = App(bundle=os.path.join(HERE, "app", "dist", "materials.mjs"), size="1200x760", env={"RUNE_CPU_BLUR_KEEP": keep})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            time.sleep(0.5)
            o = Others(os.getpgid(a.p.pid))
            k = 0
            places = []  # both windows' bounds at each shot, from the tree
            moving = []  # shots whose frame was not shown (the window hid, or no answer)
            frames = []  # the frame each shot shows, and the last batch it holds (present)
            stuck = []  # drags that moved no window

            def shot():
                # The compositor's picture of a frame drawn after everything the window had done
                # (idle, then `present` inside kitapp.screenshot). Before T173 a fixed wait, then
                # a hold on the frame counter, stood in for it: on a loaded machine a frame takes
                # 270 to 800 ms, and a capture showed a frame from before the press, with the
                # tree already at the new places (run 50237974860).
                a.inspect.idle(5)
                # The app's answers to the input (the window raised, its place committed) come as
                # batches a little later: wait until it has committed nothing new for 0.1 s, read
                # from the batch each frame holds. `present` alone sees only what was applied.
                last, quiet_by = a.inspect.present().get("batch"), time.time() + 10
                while time.time() < quiet_by:
                    time.sleep(0.1)
                    now = a.inspect.present().get("batch")
                    if now == last:
                        break
                    last = now
                try:
                    got = screenshot(a, os.path.join(out, f"{k:02d}.png"))
                except Exception as e:  # noqa: BLE001
                    got = {"error": str(e)}
                frames.append(got)
                if got.get("discarded") or got.get("frame") is None:
                    moving.append(k)
                t = a.tree()
                places.append([find(t, f"mat-desk-{w}")["bounds"] for w in ("files", "messages")])
            # The back window (Files) moves under nothing; the front one (Messages) stays still
            # over the wallpaper and over Files, then moves itself. The fourth drag leaves Messages'
            # bar clear of Files, which is then in front: the fifth, and the long one, press it there.
            for id, by in (("files", (60, 40)), ("files", (-30, 90)), ("messages", (-120, -50)), ("files", (200, 60)), ("messages", (90, 120))):
                tree = a.tree()
                other = find(tree, f"mat-desk-{'messages' if id == 'files' else 'files'}")["bounds"]
                # Off the other window wherever it overlaps, in case it is in front.
                g = bar_grab(tree, f"mat-desk-{id}", avoid=[other]) or bar_grab(tree, f"mat-desk-{id}")
                w = window_rect(a.p.pid)
                x, y = int(w["x"] + g[0]), int(w["y"] + g[1])
                pointer("move", x, y)
                raw("down")
                time.sleep(0.1)
                for i in range(1, 21):
                    raw("move", x + round(by[0] * i / 20), y + round(by[1] * i / 20))
                    time.sleep(1 / 60)
                    if i == 10:
                        shot()
                        k += 1
                raw("up")
                shot()
                k += 1
                # A press that lands on something else moves nothing, and the rest would say little.
                if places[-1][("files", "messages").index(id)][:2] == find(tree, f"mat-desk-{id}")["bounds"][:2]:
                    stuck.append(f"{id} by {by}")
            o.stop()
            # The cost, on one long drag of Messages (in front, dragged last; over the still Files,
            # menu bar and dock): the drags above draw one or two frames each where a frame takes
            # 400 ms, and a drag's first frame computes every blur, kept or not. 16 frames after
            # the first, or 20 s, moving back and forth at 60 moves a second.
            seq0 = max([f["seq"] for f in (a.inspect.call("drags").get("frames") or {}).get("recent", [])] or [0])
            o = Others(os.getpgid(a.p.pid))
            g = bar_grab(a.tree(), "mat-desk-messages")
            w = window_rect(a.p.pid)
            x, y = int(w["x"] + g[0]), int(w["y"] + g[1])
            pointer("move", x, y)
            raw("down")
            time.sleep(0.1)
            end, i, drawn = time.time() + 20, 0, []
            while time.time() < end:
                i += 1
                raw("move", x + 4 * (i % 60 if i % 120 < 60 else 60 - i % 60), y)
                time.sleep(1 / 60)
                if i % 30 == 0:
                    drawn = [f for f in (a.inspect.call("drags").get("frames") or {}).get("recent", []) if f["seq"] > seq0]
                    if len(drawn) >= 17:
                        break
            raw("up")
            o.stop()
            a.inspect.idle(5)
            costs = sorted(f["encode"] for f in drawn[1:] if f.get("encode") is not None)
            encode = round(costs[len(costs) // 2], 1) if costs else None
            return k, encode, o, places, moving, frames, stuck
        finally:
            a.stop()

    tmp = tempfile.mkdtemp(prefix="blur-keep-")
    n0, off, o0, p0, m0, f0, s0 = run("0", os.path.join(tmp, "off"))
    n1, on, o1, p1, m1, f1, s1 = run("1", os.path.join(tmp, "on"))
    names = sorted(os.listdir(os.path.join(tmp, "off")))
    differ = [f for f in names if not filecmp.cmp(os.path.join(tmp, "off", f), os.path.join(tmp, "on", f), shallow=False)]
    seen = {"shots": len(names), "differ": differ}
    if differ:
        # How much and where, and the pictures kept beside the CI logs, so that a difference can
        # be told from a timing one without running it again.
        from PIL import Image, ImageChops
        logs = os.path.join(HERE, "..", "..", "..", "..", "build", "ci-logs")
        for f in differ:
            x, y = (Image.open(os.path.join(tmp, s, f)).convert("RGBA") for s in ("off", "on"))
            if x.size != y.size:
                seen[f] = {"sizes": [x.size, y.size]}
                continue
            d = ImageChops.difference(x, y)
            px = [max(p) for p in d.getdata()]
            k = int(f[:2])
            # Windows in other places mean the two drags ended differently, which is not the keep's.
            seen[f] = {"pixels": sum(1 for p in px if p), "box": d.getbbox(), "most": max(px),
                       "windows": p0[k] if p0[k] == p1[k] else {"off": p0[k], "on": p1[k]},
                       "frames": {"off": f0[k], "on": f1[k]}}
            if os.path.isdir(logs):
                for s in ("off", "on"):
                    shutil.copy(os.path.join(tmp, s, f), os.path.join(logs, f"blur-keep-{s}-{f}"))
    unsettled = sorted(set(m0) | set(m1))
    if unsettled:
        seen["not shown"] = unsettled
    # How each shot's frame was known to be on screen: "display" (the compositor said so) or
    # "sent" (handed over, then a short grace).
    seen["shown"] = sorted({str(f.get("shown")) for f in f0 + f1})
    judged = len(names) - len(unsettled)
    print(f"blur-keep.same-pixels: {judged} of {len(names)} shots judged", flush=True)
    if judged < len(names) / 2:
        print(f"NOTE blur-keep.same-pixels: fewer than half the shots were judged ({judged} of {len(names)}): no frame was shown for {unsettled}", flush=True)
    if n0 == n1 == len(names) == 10 and differ and all(int(f[:2]) in unsettled for f in differ):
        not_judged("blur-keep.same-pixels", "no frame was shown for those shots", seen)
    else:
        check("blur-keep.same-pixels", n0 == n1 == len(names) == 10 and not differ, seen)
    check("blur-keep.every-drag-moves", not s0 and not s1, {"moved nothing": [s0, s1]})
    seen = {"encode_ms_off": off, "encode_ms_on": on, "other_cores": [o0.cores, o1.cores], "cpus": o0.cpus}
    busy = max(o0.cores or 0, o1.cores or 0) > o0.cpus - 2
    if busy:
        not_judged("blur-keep.cheaper", "the machine is busy", seen)
    elif off is None or on is None:
        # Not the machine's doing: the long drag drew nothing, so the check does not do what it says.
        check("blur-keep.cheaper", False, {"no frames recorded": seen})
    else:
        check("blur-keep.cheaper", on <= 0.9 * off, seen)


def materials():
    a = App(bundle=os.path.join(HERE, "app", "dist", "materials.mjs"), size="1200x760",
            env={"KIT_WATCH_DRAWN": "mat-desk-files,mat-desk-messages"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        materials_checks(a)
    finally:
        a.stop()


def launcher_checks(a):
    """The quick launcher (launcher/, T143): the field has the focus when the launcher opens; the
    arrows and Return act on the rows shown; Escape clears, then closes; with the files 150 ms
    late, the rows above the selection do not move and Return opens the row that was on screen;
    the roles and names say a search field, a list of results and rows named by their text."""
    do = Answered(a)
    def options():
        r = node(a, "launcher-results")
        return [(n.get("id"), n.get("label"), "selected" in (n.get("states") or [])) for n in walk(r) if n.get("role") == "option"] if r else []

    def selected():
        return next((o[1] for o in options() if o[2]), None)

    def opened():
        return out(a, "opened")

    field = node(a, "launcher-field")
    check("launcher.focus-on-open", wait_for(lambda: "launcher-field" in focused(a)), focused(a))
    if "launcher-field" not in focused(a):
        a.inspect.act("launcher-field", "focus")
    check("launcher.field-role", field.get("role") == "textbox" and field.get("label") == "Search", [field.get("role"), field.get("label")])
    do.typed("re")
    rows = wait_for(lambda: len(options()) > 4 and options())
    names = [o[1] for o in rows or []]
    lst = node(a, "launcher-results")
    check("launcher.list-role", lst.get("role") == "listbox" and lst.get("label") == "Results", [lst.get("role"), lst.get("label")])
    check("launcher.rows-named", names[:4] == ["Recorder", "Remote Desktop Connection Manager for Teams and Classrooms", "Spreadsheets", "Screenshot"]
          and any(str(n).endswith(".pdf") or "." in str(n) for n in names[4:]), names[:8])
    check("launcher.first-selected", selected() == "Recorder", [selected()])
    do.key("Down")
    do.key("Down")
    check("launcher.arrows-move", wait_for(lambda: selected() == "Spreadsheets") and "launcher-field" in focused(a), [selected(), focused(a)])
    do.key("Up")
    check("launcher.up-moves", wait_for(lambda: selected() == "Remote Desktop Connection Manager for Teams and Classrooms"), [selected()])
    do.key("Down")
    do.key("Return")
    got = wait_for(lambda: opened() != "none" and opened())
    check("launcher.return-opens-shown", str(got).startswith("Spreadsheets|") and str(got).endswith("|3|open") and out(a, "open") == "no", [got, out(a, "open")])

    # A calculation: its row is named with the answer and the expression, and Return copies it.
    a.inspect.act("launcher-reopen")
    check("launcher.focus-on-reopen", wait_for(lambda: "launcher-field" in focused(a)), focused(a))
    do.typed("2+2*3")
    calc = wait_for(lambda: options() and options()[0])
    check("launcher.calculation-row", calc and calc[1] == "8, 2 + 2 × 3" and calc[2], calc)
    do.key("Return")
    got = wait_for(lambda: opened().startswith("8|") and opened())
    check("launcher.calculation-copies", str(got).endswith("|1|copy"), [opened()])

    # The field claims only the chords it names (docs/commands.md, "Keys"), and names the launcher's:
    # Command-Down and Command-Up move by section, Command-Return reveals the row on screen.
    a.inspect.act("launcher-reopen")
    wait_for(lambda: "launcher-field" in focused(a))
    do.typed("re")
    wait_for(lambda: len(options()) > 4 and options())
    do.key("ctrl+Down")
    to_files = wait_for(lambda: "." in str(selected() or "") and selected())
    do.key("ctrl+Up")
    back = wait_for(lambda: selected() == "Recorder" and selected())
    check("launcher.mod-arrows-move-by-section", bool(to_files) and back == "Recorder" and "launcher-field" in focused(a), [to_files, selected(), focused(a)])
    do.key("ctrl+Down")
    shown = wait_for(lambda: "." in str(selected() or "") and selected())
    do.key("ctrl+Return")
    got = wait_for(lambda: opened().endswith("|reveal") and opened())
    check("launcher.mod-return-reveals", bool(shown) and bool(got) and str(shown).split(",")[0] in str(got), [shown, opened()])

    # Escape clears the text and stays; a second Escape closes.
    a.inspect.act("launcher-reopen")
    wait_for(lambda: "launcher-field" in focused(a))
    do.typed("zzqx")
    check("launcher.no-results", wait_for(lambda: bool(node(a, "launcher-none"))), [options()])
    key("Escape")
    check("launcher.escape-clears", wait_for(lambda: node(a, "launcher-field").get("value", "") == "" and out(a, "open") == "yes")
          and not node(a, "launcher-none"), [node(a, "launcher-field").get("value"), out(a, "open")])
    do.key("Escape")
    check("launcher.escape-closes", wait_for(lambda: out(a, "open") == "no" and not node(a, "launcher")), [out(a, "open")])

    # The files late (1.5 s in the test app, so that the keys land first): the rows shown first keep their places and the selection, and
    # Return opens the row that was on screen.
    a.inspect.act("launcher-late-toggle")
    a.inspect.act("launcher-reopen")
    wait_for(lambda: "launcher-field" in focused(a))
    typed("re")
    key("Down")
    key("Down")
    early = wait_for(lambda: selected() == "Spreadsheets" and options())
    time.sleep(1.6)
    late = options()
    check("launcher.late-apps-first", early and len(early) == 6 and all("." not in o[1] for o in early), [o[1] for o in early or []])
    check("launcher.late-appends-below", early and len(late) > len(early) and [o[1] for o in late[:len(early)]] == [o[1] for o in early]
          and selected() == "Spreadsheets", [len(early or []), len(late), selected()])
    do.key("Return")
    got = wait_for(lambda: opened().startswith("Spreadsheets|") and opened())
    check("launcher.late-opens-shown", str(got).endswith("|3|open"), [opened()])


def launcher():
    a = App(bundle=os.path.join(HERE, "app", "dist", "launcher.mjs"), size="1000x700")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        launcher_checks(a)
    finally:
        a.stop()


def app_grid_checks(a):
    """The app grid launcher (app-grid/appLauncher.tsx, T204), candidate A with the everyday set:
    34 cells, 7 a row. Opening gives the keyboard a place (the first app selected, the launcher
    focused); the arrows move over rows and columns as drawn; Return opens the selected app; typing
    filters; Escape clears the text, then leaves; a group opens and Escape closes it first; the grid
    is a grid of rows of buttons named by their apps."""
    do = Answered(a)
    states = lambda id: node(a, id).get("states") or []
    sel = lambda: [n.get("id") for n in walk(node(a, "ag-grid")) if n.get("role") == "button" and "selected" in (n.get("states") or [])]

    def reopen():
        a.action("test-reopen")
        do.settle()

    grid = node(a, "ag-grid")
    rows = [n for n in walk(grid) if n.get("role") == "row"]
    cells = [n for n in walk(grid) if n.get("role") == "button"]
    names = [n.get("label") for n in cells]
    check("app-grid.a11y", grid.get("role") == "grid" and grid.get("label") == "Apps" and len(rows) == 5
          and [len([c for c in walk(r) if c.get("role") == "button"]) for r in rows] == [7, 7, 7, 7, 6]
          and names[:3] == ["Files", "Settings", "Browser"] and names[-1] == "Utilities, folder, 9 apps"
          and node(a, "ag").get("role") == "dialog" and node(a, "ag").get("label") == "Apps",
          {"grid": [grid.get("role"), grid.get("label")], "rows": len(rows), "names": names[:3] + names[-1:], "dialog": [node(a, "ag").get("role"), node(a, "ag").get("label")]})
    check("app-grid.opens-with-a-place", sel() == ["ag-grid-files"] and "ag-keys" in focused(a), [sel(), focused(a)])

    # Right, Down, Left, Up: across a row and down a column, as the picture lays them out (Videos is
    # under Settings, 7 a row).
    seen = []
    for k, want in (("Right", "ag-grid-settings"), ("Down", "ag-grid-videos"), ("Left", "ag-grid-notes"), ("Up", "ag-grid-files")):
        do.key(k)
        seen.append((k, sel()))
    check("app-grid.arrows", [s for _, s in seen] == [["ag-grid-settings"], ["ag-grid-videos"], ["ag-grid-notes"], ["ag-grid-files"]], seen)
    b0, b1, b2 = (node(a, i).get("bounds") or [0, 0, 0, 0] for i in ("ag-grid-settings", "ag-grid-videos", "ag-grid-notes"))
    check("app-grid.arrows-match-the-picture", abs(b0[0] - b1[0]) < 0.5 and b1[1] > b0[1] + b0[3] - 0.5 and abs(b2[1] - b1[1]) < 0.5 and b2[0] + b2[2] <= b1[0] + 0.5,
          {"settings": b0, "videos": b1, "notes": b2})
    for _ in range(5):
        key("Down")
    check("app-grid.down-stops-at-the-last-row", sel() == ["ag-grid-solitaire"], sel())

    # Return opens the selected app, and the launcher goes.
    do.key("Return")
    a.inspect.idle(5)
    check("app-grid.return-opens", out(a, "ag-opened") == "Solitaire Deluxe" and out(a, "ag-open") == "false" and not node(a, "ag"),
          [out(a, "ag-opened"), out(a, "ag-open")])

    # Typing filters in place, the first match selected; Return opens it.
    reopen()
    do.typed("ma")
    a.inspect.idle(5)
    names = [n.get("label") for n in walk(node(a, "ag-grid")) if n.get("role") == "button"]
    check("app-grid.typing-filters", names == ["Mail", "Maps"] and sel() == ["ag-grid-mail"] and node(a, "ag-search").get("value") == "ma",
          [names, sel(), node(a, "ag-search").get("value")])
    do.key("Right")
    do.key("Return")
    a.inspect.idle(5)
    check("app-grid.return-opens-filtered", out(a, "ag-opened") == "Maps", out(a, "ag-opened"))

    # Escape: the text first, then the launcher.
    reopen()
    do.typed("ca")
    key("Escape")
    a.inspect.idle(5)
    first = [node(a, "ag-search").get("value"), out(a, "ag-open"), sel()]
    do.key("Escape")
    a.inspect.idle(5)
    check("app-grid.escape-clears-then-leaves", first[0] in ("", None) and first[1] == "true" and first[2] == ["ag-grid-files"] and out(a, "ag-open") == "false",
          [first, out(a, "ag-open")])

    # A group: End reaches it, Return opens it with its first app selected, Escape closes it.
    reopen()
    do.key("End")
    do.key("Return")
    a.inspect.idle(5)
    f = node(a, "ag-folder")
    inner = [n.get("label") for n in walk(node(a, "ag-folder-grid")) if n.get("role") == "button" and "selected" in (n.get("states") or [])]
    check("app-grid.group-opens", f.get("role") == "group" and f.get("label") == "Utilities" and inner == ["Clock"], [f.get("role"), f.get("label"), inner])
    key("Escape")
    a.inspect.idle(5)
    check("app-grid.escape-closes-the-group-first", not node(a, "ag-folder") and out(a, "ag-open") == "true" and sel() == ["ag-grid-folder-utilities"],
          [bool(node(a, "ag-folder")), out(a, "ag-open"), sel()])
    do.key("Escape")
    a.inspect.idle(5)
    check("app-grid.escape-leaves", out(a, "ag-open") == "false", out(a, "ag-open"))

    # The pointer: a press on an app opens it; a press on the empty space around the grid leaves.
    reopen()
    do.click("ag-grid-maps")
    a.inspect.idle(5)
    check("app-grid.press-opens", out(a, "ag-opened") == "Maps" and out(a, "ag-open") == "false", [out(a, "ag-opened"), out(a, "ag-open")])
    reopen()
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + 24), int(o["y"] + 800))
    pointer("click")
    time.sleep(0.3)
    a.inspect.idle(5)
    check("app-grid.press-outside-leaves", out(a, "ag-open") == "false" and out(a, "ag-opened") == "Maps", [out(a, "ag-open"), out(a, "ag-opened")])


def app_grid():
    a = App(bundle=os.path.join(HERE, "app", "dist", "appGrid.mjs"), size="1200x860")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        app_grid_checks(a)
    finally:
        a.stop()


def notification_checks(a):
    """Notifications (desktop/notificationCard.tsx and notificationCenter.tsx, T203): a banner is
    announced (a polite status; a critical one an assertive alert) and named by its app and title,
    it arrives without taking the focus; its controls (the close control and its actions, as named
    buttons) are absent at rest and shown under the pointer and with the keyboard (the owner's
    choice of 2026-12-21: on hover, never behind a menu), and an action is done in one press; the
    center is a list that the keyboard reaches from the clock and leaves by Escape, where clearing
    one, a group and all removes what it says."""
    do = Answered(a)
    present = lambda id: bool(node(a, id))
    away = lambda: pointer("move", *(int(v) for v in centre(a, "notify-field")))
    # The field has the focus when the banners arrive (3 s after the window opened), the pointer
    # on the field, away from them.
    a.inspect.act("notify-field", "focus")
    away()
    time.sleep(0.2)
    had = focused(a)
    for _ in range(30):
        if node(a, "notify-banner-battery"):
            break
        time.sleep(0.2)
    time.sleep(0.3)
    check("notify.arrives-without-focus", bool(node(a, "notify-banner-message")) and had and focused(a) == had
          and all(str(i).startswith("notify-field") for i in had), [had, focused(a)])
    msg, crit = node(a, "notify-banner-message"), node(a, "notify-banner-battery")
    check("notify.banner.status", msg.get("role") == "status" and str(msg.get("label")).startswith("Messages: Ana Lima. Are we still on")
          and "live-polite" in (msg.get("states") or []) and "focusable" not in (msg.get("states") or []),
          [msg.get("role"), msg.get("label"), msg.get("states")])
    check("notify.critical.alert", crit.get("role") == "alert" and str(crit.get("label")).startswith("System: Battery low. 5% left")
          and "focusable" not in (crit.get("states") or []), [crit.get("role"), crit.get("label"), crit.get("states")])
    # At rest: no close control and no action on either banner.
    rest = {i: present(i) for i in ("notify-banner-message-close", "notify-banner-message-actions", "notify-banner-message-action-read",
                                    "notify-banner-battery-close", "notify-banner-battery-actions")}
    check("notify.controls.absent-at-rest", not any(rest.values()), rest)
    # Under the pointer: the close control and every action, as buttons (no menu).
    pointer("move", *(int(v) for v in centre(a, "notify-banner-message-open")))
    wait_for(lambda: present("notify-banner-message-actions"))
    msg = node(a, "notify-banner-message")
    buttons = {n.get("label") for n in walk(msg) if n.get("role") == "button"}
    want = {"Open Messages: Ana Lima", "Reply", "Mark as Read", "Close Ana Lima"}
    check("notify.controls.under-pointer", want <= buttons and all(buttons) and not present("notify-banner-battery-close")
          and not any(n.get("role") in ("menu", "menuitem") for n in walk(msg)), sorted(str(b) for b in buttons))
    away()
    gone = wait_for(lambda: not present("notify-banner-message-close") and not present("notify-banner-message-actions"))
    check("notify.controls.leave-with-pointer", bool(gone), {"close": present("notify-banner-message-close"), "actions": present("notify-banner-message-actions")})
    # With the keyboard, the pointer away: the focus in the banner shows them, and Tab walks them
    # without their going.
    a.inspect.act("notify-banner-message-open", "focus")
    shown = wait_for(lambda: present("notify-banner-message-action-read") and present("notify-banner-message-close"))
    key("Tab")
    time.sleep(0.2)
    on = focused(a)
    check("notify.controls.with-keyboard", bool(shown) and any(str(i).startswith("notify-banner-message-action") for i in on)
          and present("notify-banner-message-close") and present("notify-banner-message-action-read"), [bool(shown), on])
    # One press does the action: no menu, no second step.
    spot = centre(a, "notify-banner-message-action-read") or centre(a, "notify-banner-message-open")
    pointer("move", *(int(v) for v in spot))
    wait_for(lambda: present("notify-banner-message-action-read"))
    spot = centre(a, "notify-banner-message-action-read")
    if spot:
        pointer("move", *(int(v) for v in spot))
        time.sleep(0.15)
        pointer("click")
    done = wait_for(lambda: node(a, "notify-done").get("label") == "message: read")
    check("notify.action.one-press", bool(done) and not present("notify-banner-message"), [node(a, "notify-done").get("label"), present("notify-banner-message")])
    # The close control, reached under the pointer, dismisses the banner.
    pointer("move", *(int(v) for v in centre(a, "notify-banner-battery-open")))
    wait_for(lambda: present("notify-banner-battery-close"))
    do.click("notify-banner-battery-close")
    check("notify.banner.close", not node(a, "notify-banner-battery"), None)
    away()

    # The clock from the keyboard: the center opens with the focus inside it, as a list.
    a.inspect.act("notify-clock", "focus")
    do.settle()
    do.key("space")
    center = node(a, "notify-center")
    lst = node(a, "notify-center-list")
    items = [n for n in walk(lst) if n.get("role") == "listitem"] if lst else []
    inside = lambda: {n.get("id") for n in walk(node(a, "notify-center"))}
    check("notify.center.opens-focused", center.get("role") == "dialog" and center.get("label") == "Notification Center"
          and any(i in inside() for i in focused(a)), [center.get("role"), focused(a)])
    check("notify.center.list", lst.get("role") == "list" and len(items) >= 3 and all(n.get("label") for n in items),
          [(n.get("id"), n.get("label")) for n in items])
    # Tab walks it and stays inside.
    seen = []
    for _ in range(6):
        key("Tab")
        time.sleep(0.15)
        seen.append(focused(a))
    check("notify.center.tab-inside", all(f and all(i in inside() for i in f) for f in seen) and len({tuple(f) for f in seen}) > 2, seen)
    # Escape closes it and gives the focus back to the clock.
    do.key("Escape")
    check("notify.center.escape", not node(a, "notify-center") and "notify-clock" in focused(a), focused(a))

    # Clearing, with the center open again.
    do.key("space")
    labels = lambda: [n.get("label") for n in walk(node(a, "notify-center-list")) if n.get("role") == "listitem"]
    before = labels()
    do.click("notify-center-event-close")
    after = labels()
    check("notify.clear-one", "Calendar: Design review" in before and "Calendar: Design review" not in after and len(after) == len(before) - 1, [before, after])
    group = node(a, "notify-center-group-messages")
    do.click("notify-center-group-messages-clear")
    check("notify.clear-group", bool(group) and not node(a, "notify-center-group-messages")
          and not any(str(l).startswith("Messages:") for l in labels()), labels())
    do.click("notify-center-clear-all")
    said = [n.get("label") for n in walk(node(a, "notify-center")) if n.get("label")]
    check("notify.clear-all", not node(a, "notify-center-list") and "No Notifications" in said, [labels(), said])


def notifications():
    a = App(bundle=os.path.join(HERE, "app", "dist", "notifications.mjs"), size="1100x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        notification_checks(a)
    finally:
        a.stop()


# How a motion is judged (T553). The edge is on a spring with no bounce, the system's standard
# (kit/docs/motion.md: `motion-move` out, `motion-move-out` back): from rest at `start` to rest at `end`, its distance from `end` is
# (1 + ωτ)·e^(−ωτ) of the whole, τ after it starts, ω = 2π / seconds. The check judges each drawn
# frame's position against that curve, at the frame's own time, and nothing else.
#
# A frame's own time is not one number: its edge is computed when the frame starts, which is after
# the previous frame was recorded, and the frame is recorded when it has been drawn (the `drawn`
# list's `at`, the backend's rows.rs). So the moment a frame's position stands for lies between the
# previous frame's record and its own. On a loaded runner a frame that takes long to draw is
# recorded late, and the speeds read from neighbouring records rise and fall with the pacing alone:
# that failed this check three times in two days (the last, run 51116698218: a frame recorded
# 38.9 ms after the one before, its speed read 1050 pt/s and the next 1330, a rise of 27% that the
# motion did not have).
#
# So the verdict asks one question, in time and with no speed in it: is there a moment the design's
# spring starts (its duration read from the standard's own class) such that every frame's position is the curve's at some moment within that frame's own window?
# Each frame bounds the start between two values; the windows agree or they do not, and how far
# they disagree is in milliseconds. The duration is not fitted: the renderer moves the edge with
# ω = 2π / seconds exactly (its spring), so the design's value is the motion's, and what pacing
# does is already in the windows. A duration fitted freely would let a motion twice as slow pass
# (a seeded case below). A frame drawn late only widens its own window, so uneven pacing alone
# cannot fail the verdict: run 51116698218's frames, as far as its line gives them, need no slack
# at 0.45 s. What the motion itself does wrong cannot hide in a window: a position held for frames
# while the windows move on, a jump, a second push after the peak, a spring of another length,
# each needs some frame tens of milliseconds outside its window. EDGE_SLACK, 2 ms, is the clock's
# share, not pacing's. The curve is read down to a point from rest, the motion one can see: under
# a point the renderer's own arithmetic and its settling are not the analytic curve (the proof on
# the remote machine, 2026-12-22: in 7 of 20 pinned rounds the first frame and the frames under
# 0.1 pt could not both be within their windows, by 2.3 to 4.3 ms; from a point up, every round
# needs 0 ms). The end is judged apart: at rest, and a step of more than 2 pt that crosses into the
# last point is one the spring itself has made by that frame's record, so a motion that does not
# ease, or that jumps to rest, fails there. (Until 2026-12-26 any such step failed. A fade of 0.25 s
# makes it by itself when a frame takes 60 ms: run 51934131517 on x86_64, 3.34 to 0.92 in 65 ms.)
#
# Not a sleep, not a retry, not a looser bound: the frames are the same, read against time.
EDGE_SLACK = 2.0


def standard(name):
    """A standard motion's seconds, as its class declares them (packages/style/utilities.css): each
    is a spring with no bounce (D229), which is what `edge_verdict` judges."""
    src = open(os.path.join(KIT, "packages", "style", "utilities.css")).read()
    seconds, bounce = re.search(r"@utility %s \{ --ui-spring: ([0-9.]+) ([0-9.]+)(?: travel)?; \}" % re.escape(name), src).groups()
    assert float(bounce) == 0, f"{name} has a bounce of {bounce}: this verdict judges a spring with none (T553)"
    return float(seconds)


def spent(share):
    """How far along a spring with no bounce something is that has `share` of its way left: x = ωτ
    where (1 + x)·e^(−x) = share."""
    lo, hi = 0.0, 60.0
    for _ in range(60):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if (1 + mid) * math.exp(-mid) > share else (lo, mid)
    return (lo + hi) / 2


def edge_verdict(widths, end, seconds):
    """Whether an edge, seen as (time of the frame's record in ms, width) at each drawn frame,
    moves on a spring of `seconds` with no bounce and comes to rest at `end` (the comment above).
    None when it cannot be judged: fewer than eight frames moving (a runner too loaded to draw the
    motion)."""
    moving = [i for i in range(1, len(widths)) if abs(widths[i][1] - widths[i - 1][1]) > 0.01]
    seen = {"frames moving": len(moving), "end width": widths[-1][1] if widths else None}
    if len(moving) < 8:
        seen["why"] = "too few frames on a loaded machine"
        return None, seen
    first = moving[0] - 1
    t_start, dist = widths[first][0], abs(widths[first][1] - end)
    seen["path (ms, pt from rest)"] = [[round(t - t_start, 1), round(abs(w - end), 2)] for t, w in widths[first:moving[-1] + 1]]
    faults = []
    if abs(widths[-1][1] - end) >= 0.5:
        faults.append(f"stops {round(abs(widths[-1][1] - end), 2)} pt from rest")
    into = next((i for i in range(first + 1, len(widths)) if abs(widths[i][1] - end) < 1.0), None)
    step_in = abs(widths[into][1] - widths[into - 1][1]) if into else None

    # Each frame between start and rest: its window (the previous record, its own) and x.
    rows = [(widths[i - 1][0], widths[i][0], spent(abs(widths[i][1] - end) / dist), i) for i in range(first + 1, len(widths))
            if 1.0 <= abs(widths[i][1] - end) < dist - 1e-6]
    if len(rows) < 4:
        faults.append("fewer than four frames between start and rest")
        seen["faults"] = faults
        return False, seen

    # With k = 1/ω (ms), frame i puts the start in [a − x·k, b − x·k]: it lies between the latest
    # lower bound and the earliest upper one, or, where the first passes the second, nowhere.
    k = seconds * 1000 / (2 * math.pi)
    earliest, latest = max(a - x * k for a, b, x, _ in rows), min(b - x * k for a, b, x, _ in rows)
    t0 = (earliest + latest) / 2
    need = max(0.0, (earliest - latest) / 2)
    seen["spring"] = {"duration (s)": seconds, "starts (ms)": round(t0 - t_start, 1), "between": [round(earliest, 1), round(latest, 1)], "slack needed (ms)": round(need, 2),
                      "step into the last point (pt)": None if step_in is None else round(step_in, 2)}
    # The soonest the spring is as near rest as that step ends (a tenth of a point is rest).
    if step_in is not None and step_in > 2.0:
        early = earliest + spent(max(0.1, abs(widths[into][1] - end)) / dist) * k - widths[into][0]
        if early > EDGE_SLACK:
            faults.append(f"steps {round(step_in, 2)} pt into the last point from rest, {round(early)} ms before the spring")
    if need > EDGE_SLACK:
        off = sorted(((max(a - (t0 + x * k), (t0 + x * k) - b), i) for a, b, x, i in rows), reverse=True)[:3]
        faults.append(f"the {seconds} s spring passes no closer than {round(need, 1)} ms to every frame's own time; furthest off: "
                      + ", ".join(f"{round(abs(widths[i][1] - end), 1)} pt at {round(widths[i][0] - t_start)} ms, {round(o, 1)} ms out" for o, i in off))
    seen["faults"] = faults
    # The verdict's numbers first, so that a PASS line, cut at 300 characters, still shows them.
    return not faults, {key: seen[key] for key in ("faults", "spring", "frames moving", "end width", "path (ms, pt from rest)")}


def edge_verdict_checks():
    """The judgement itself, on frames made here as the renderer makes them (each computed when it
    starts and recorded when drawn, some drawn slowly): the 0.45 s spring at uneven times passes,
    and so do the frames of run 51116698218 as far as its line gives them; a stop, a jump, a second
    push, an end that does not ease and the same motion on a spring twice as long each fail. So for a
    fade of 0.25 s at 60 ms a frame: run 51934131517's own passes, and the same one that jumps to
    rest from its last 3 points fails."""
    start, end = 1440.0, 1080.0
    dist = start - end

    def spring(tau, seconds=0.45):
        w = 2 * math.pi / seconds
        return 1.0 if tau <= 0 else (1 + w * tau) * math.exp(-w * tau)

    def drawn(curve, period=1000 / 30, slow=25.0):
        # A fixed sequence (no randomness between runs): every third frame takes `slow` ms more.
        out, t, n = [(0.0, start)], 0.0, 0
        while n < 400:
            n += 1
            s = t + (n * 7 % 5)
            t = s + period * 0.5 + (n % 4) * 2 + (slow if n % 3 == 0 else 0)
            r = curve((s - 9.0) / 1000)
            r = 0.0 if r * dist < 0.01 else r
            out.append((t, end + r * dist))
            if r == 0:
                break
        return out + [(t + period, end)]

    def today():
        # Run 51116698218's line as far as it goes: its first eight steps (each speed by its
        # interval; the line was cut after the seventh interval, and the eighth, the 1330 pt/s
        # step, is put at 28 ms, inside the 25.6 to 38.9 ms the run shows), then the design's
        # spring drawn on from there every 28 ms, at the pace the rest of its line implies.
        speeds, known = [64, 76, 1189, 1201, 2050, 1694, 1050, 1330], [35.3, 25.7, 25.6, 37.0, 32.7, 31.0, 38.9, 28.0]
        out, t, w = [(0.0, start)], 0.0, start
        for s, i in zip(speeds, known):
            t, w = t + i, w - s * i / 1000
            out.append((t, w))
        # Where the 0.45 s spring is at that width, and on from there.
        tau = next(i / 1e5 for i in range(1, 10 ** 6) if spring(i / 1e5) * dist <= w - end)
        while True:
            t, tau = t + 28.0, tau + 0.028
            r = spring(tau)
            out.append((t, end + (0.0 if r * dist < 0.01 else r * dist)))
            if r * dist < 0.01:
                return out + [(t + 30, end)]

    t60 = next(i / 10000 for i in range(1, 100000) if spring(i / 10000) <= 0.4)
    v60 = (2 * math.pi / 0.45) ** 2 * t60 * math.exp(-2 * math.pi / 0.45 * t60)
    cases = {
        "a spring at uneven times": drawn(spring),
        "run 51116698218": today(),
        "held for three frames": drawn(lambda tau: spring(tau if tau < 0.15 else max(0.15, tau - 0.1))),
        "a 40 pt jump near the end": drawn(lambda tau: max(0.0, spring(tau) - 40 / dist) if spring(tau) * dist < 48 else spring(tau)),
        "a second push": drawn(lambda tau: 0.8 * spring(tau) + 0.2 * spring(tau - 0.2)),
        "straight to rest": drawn(lambda tau: spring(tau) if tau < t60 else max(0.0, 0.4 - v60 * (tau - t60))),
        "a spring twice as long": drawn(lambda tau: spring(tau, 0.9)),
    }
    results = {name: edge_verdict(frames, end, 0.45) for name, frames in cases.items()}
    fade = [(0.0, 100.0), (67.8, 89.57), (126.4, 34.29), (186.3, 11.41), (246.2, 3.34), (311.2, 0.92), (367.7, 0.22), (393.0, 0.06), (418.3, 0.03), (443.6, 0.02), (470.0, 0.0)]
    results["run 51934131517"] = edge_verdict(fade, 0, 0.25)
    results["its last 3 points in one step"] = edge_verdict(fade[:5] + [(t, 0.05 - i / 100) for i, (t, _) in enumerate(fade[5:10])] + fade[10:], 0, 0.25)
    want = {"a spring at uneven times": True, "run 51116698218": True, "held for three frames": False,
            "a 40 pt jump near the end": False, "a second push": False, "straight to rest": False,
            "a spring twice as long": False, "run 51934131517": True, "its last 3 points in one step": False}
    check("onblack.edge-judgement-itself", {n: v for n, (v, _) in results.items()} == want,
          {n: [v, s.get("spring", {}).get("slack needed (ms)"), (s.get("faults") or [""])[0][:90]] for n, (v, s) in results.items()})


# How far from 40 ms the content's start behind the edge's may read, in ms of the motion's own time:
# both are read in the same frames, so no frame's time or the machine's speed is in it.
DELAY_SLACK = 5.0

# The share of real time at which the column's coming and going, and what leaves as a notice
# arrives, are recorded (inspect `motion_scale`). At real time a hosted runner drew 4 to 7 frames of
# a fade of 0.25 s, under the 8 that `edge_verdict` needs, so five checks were never judged (T2600);
# at this scale each motion, and the wait before one, takes 3.3 times as long and has 3.3 times as
# many frames. A spring is judged over the time it takes on that clock (`standard(name) /
# ON_BLACK_SCALE`), with the same slack in wall time. Such a recording ends after the motion's own
# time, not at rest: the renderer asks for frames long after there is anything left to see.
ON_BLACK_SCALE = 0.3
# The column's going is slower still: a fade of 0.2 s cut to half still has its eight frames, and
# so is judged.
ON_BLACK_SCALE_CLOSING = 0.2


def fade_verdict(frames, end, seconds, blur):
    """Whether something drawn at each frame as (time, opacity, scale, blur) comes (`end` 1) or goes
    (`end` 0) on the standard's Appear with a blur: its opacity on a spring of `seconds` (judged as
    the edge is, in hundredths), its size between 96% and whole with it, and its blur, at most
    `blur` points when it is invisible, gone when it is whole. The blur is read to three quarters of
    a point: half a point is as near as the frames come to it on every motion measured (T203)."""
    verdict, seen = edge_verdict([(t, 100 * op) for t, op, _, _ in frames], 100 * end, seconds)
    if verdict is None:
        return verdict, seen
    scale = max(abs(sc - (0.96 + 0.04 * op)) for _, op, sc, _ in frames)
    blurred = max(abs(b - blur * (1 - op)) for _, op, _, b in frames if op > 0)
    seen = {"scale's largest error": round(scale, 4), "blur's largest error (pt)": round(blurred, 2), "widest blur (pt)": round(max(b for *_, b in frames), 1), **seen}
    return verdict and scale < 0.004 and blurred < 0.75, seen


def on_black_checks(a):
    """Notifications and controls on black (desktop/notificationsOnBlack.canvas.tsx, T203 and T225;
    D207, D210): the clock opens the column with the focus on its first tile and Escape gives it back
    to the clock; the column is a dialog holding the controls and a list; a notice's controls show
    under the pointer and with the keyboard only and move nothing; clearing one and all removes what
    it says; the rounded area is cropped, not moved, so the window partly under the crop is where it
    was; a press anywhere on the cropped desktop, a window's visible part included, closes the column
    and reaches nothing under it (the owner, 2026-12-21); the column is the bar's own black in light
    and dark, its content in the dark treatment in both; and everything moves on the standard (the
    owner, 2026-12-23: "Yes, let's use the standard motion."), what comes and goes with a blur
    (2026-12-26: "I do want the blur.")."""
    do = Answered(a)
    edge_verdict_checks()
    inside = lambda: {n.get("id") for n in walk(node(a, "ob-panel"))}
    is_open = lambda: bool(node(a, "ob-shield"))

    def record(act, slowed=None, scale=ON_BLACK_SCALE):
        """Each frame drawn while `act` runs and what it starts settles: (time, {id: node}). With
        `slowed`, on the clock slowed to `scale`, for so many seconds of it: all that is judged of the
        motion."""
        a.inspect.idle(5)
        if slowed:
            a.inspect.call("motion_scale", scale=scale)
        a.inspect.call("lists", record=True)
        act()
        # For the app to answer the press: from then on the motion is what is waited for.
        if slowed:
            time.sleep(slowed / scale + 0.4)
        else:
            time.sleep(0.15)
            a.inspect.idle(5)
        drawn = a.inspect.call("lists", record=False).get("drawn") or []
        if slowed:
            a.inspect.call("motion_scale", scale=None)
            a.inspect.idle(5)
        return [(f.get("at"), f.get("nodes") or {}) for f in drawn]

    def on_clock(name, scale=ON_BLACK_SCALE):
        return standard(name) / scale

    def fades(frames, id):
        """How `id` is drawn in each frame. One that leaves is taken away when the renderer's spring
        has settled, under a hundredth from nothing: the first frame without it is its last."""
        seen = [(t, n[id]["opacity"], n[id]["scale"], n[id]["blur"]) for t, n in frames if n.get(id)]
        gone = next((t for t, n in frames if seen and t > seen[-1][0] and not n.get(id)), None)
        return seen if gone is None or not seen else seen + [(gone, 0.0, 0.96, seen[-1][3])]

    def judge(name, verdict, seen):
        if verdict is None:
            not_judged(name, seen["why"], seen)
        else:
            check(name, verdict, seen)
    cover = node(a, "ob-messages-cover")
    before = list(cover.get("bounds") or [])
    a.inspect.act("ob-clock", "focus")
    do.settle()
    do.key("space")
    wait_for(lambda: node(a, "ob-panel"))
    panel = node(a, "ob-panel")
    check("onblack.opens-focused", panel.get("role") == "dialog" and panel.get("label") == "Controls and Notifications"
          and "ob-cc-wifi" in focused(a), [panel.get("role"), panel.get("label"), focused(a)])
    lst = node(a, "ob-panel-list")
    items = [n for n in walk(lst) if n.get("role") == "listitem"] if lst else []
    named = {str(n.get("label")).split(",")[0] for n in walk(panel) if n.get("role") in ("switch", "slider", "checkbox", "button")}
    check("onblack.roles", lst.get("role") == "list" and len(items) >= 3 and all(n.get("label") for n in items)
          and {"Wi-Fi", "Bluetooth", "Do Not Disturb", "Brightness", "Volume"} <= named,
          [lst.get("role"), len(items), sorted(str(n) for n in named)])
    clock = node(a, "ob-clock")
    check("onblack.clock-expanded", "expanded" in (clock.get("states") or []), clock.get("states"))
    do.key("Escape")
    closed = wait_for(lambda: not node(a, "ob-panel"), tries=20)
    check("onblack.escape", bool(closed) and not is_open() and "ob-clock" in focused(a), focused(a))

    do.key("space")
    wait_for(lambda: node(a, "ob-panel-list"))
    # A notice's controls: none at rest; under the pointer, and with the keyboard, its close control
    # and its two actions, laid over it, so that no notice moves or grows.
    o = window_rect(a.p.pid)
    aside = lambda: pointer("move", int(o["x"] + 300), int(o["y"] + 860))
    controls = lambda: [bool(node(a, f"ob-panel-event-{i}")) for i in ("close", "action-snooze", "action-join")]
    places = lambda: [n.get("bounds") for n in walk(node(a, "ob-panel-list")) if n.get("role") == "listitem"]
    aside()
    time.sleep(0.3)
    rest, at_rest = controls(), places()
    pointer("move", *(int(v) for v in centre(a, "ob-panel-event-open")))
    under = bool(wait_for(lambda: all(controls())))
    moved = places()
    check("onblack.notice-controls-under-the-pointer", rest == [False] * 3 and under and at_rest == moved and len(at_rest) >= 3,
          {"at rest": rest, "under the pointer": under, "notices before": at_rest, "after": moved})
    aside()
    gone = wait_for(lambda: not any(controls()))
    a.inspect.act("ob-panel-event-open", "focus")
    held = wait_for(lambda: all(controls()))
    check("onblack.notice-controls-with-the-keyboard", bool(gone) and bool(held) and places() == at_rest, {"gone with the pointer": bool(gone), "with the focus": bool(held)})

    labels = lambda: [n.get("label") for n in walk(node(a, "ob-panel-list")) if n.get("role") == "listitem"]
    was = labels()
    pointer("move", *(int(v) for v in centre(a, "ob-panel-event-open")))
    wait_for(lambda: all(controls()))
    size = node(a, "ob-panel-event").get("bounds") or [0, 0, 0, 0]
    frames = record(lambda: click(a, "ob-panel-event-close"))
    now = labels()
    check("onblack.clear-one", "Calendar: Design review" in was and "Calendar: Design review" not in now
          and len(now) == len(was) - 1, [was, now])
    # It leaves where it is, on Appear with its blur, and the next one follows on Resize.
    judge("onblack.a-cleared-notice-fades-and-blurs", *fade_verdict(fades(frames, "ob-panel-event"), 0, standard("motion-appear-out"), max(2, min(12, min(size[2:]) / 8))))
    tops = [(t, n["ob-panel-c-b2"]["rect"][1]) for t, n in frames if (n.get("ob-panel-c-b2") or {}).get("rect")]
    judge("onblack.the-rest-closes-the-gap", *edge_verdict(tops, size[1], standard("motion-resize")))

    # Cropped, not moved: the window behind keeps its place and size.
    after = list(node(a, "ob-messages-cover").get("bounds") or [])
    column = node(a, "ob-panel").get("bounds") or [0, 0, 0, 0]
    edge = column[0]
    check("onblack.not-moved", before and before == after and after[0] < edge < after[0] + after[2],
          [before, after, column])

    # The column on the pixels: the bar's black, exactly, in light and dark, in the column's start
    # margin (nothing is drawn there) and in the bar between its menus and its status; and its
    # content in the dark treatment in both (the heading's ink is light on the black).
    shots = os.path.join(KIT, "tests", "results", "on-black")
    os.makedirs(shots, exist_ok=True)

    def pixels(rect, name):
        path = os.path.join(shots, f"{name}.png")
        a.inspect.call("snapshot", path=path, rect=rect)
        return list(Image.open(path).convert("RGB").getdata())
    heading = next((n for n in walk(node(a, "ob-panel")) if n.get("role") == "heading"), {})
    hb = heading.get("bounds") or [0, 0, 0, 0]
    for dark in (False, True):
        mode = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        do.settle()
        margin = pixels([edge, column[1] + 40, 3, column[3] - 80], f"margin-{mode}")
        bar = pixels([720, 2, 40, 22], f"bar-{mode}")
        ink = pixels(hb, f"heading-{mode}")
        brightest = max(sum(p) / 3 for p in ink) if ink else 0
        check(f"onblack.column-is-the-bar-black.{mode}", set(margin) == {(0, 0, 0)} and set(bar) == {(0, 0, 0)},
              {"column": sorted(set(margin))[:4], "bar": sorted(set(bar))[:4]})
        check(f"onblack.dark-treatment.{mode}", brightest >= 200 and (sum(ink[0]) / 3 if ink else 255) < 40,
              {"heading's brightest ink": round(brightest), "its first pixel": ink[0] if ink else None})
    a.inspect.call("appearance", dark=False)
    a.inspect.idle(5)

    y = after[1] + after[3] - 40
    # Under the black, in the column's margin: the window takes nothing, the column stays.
    pointer("move", int(o["x"] + edge + 2), int(o["y"] + y))
    pointer("click")
    time.sleep(0.4)
    check("onblack.no-press-under-black", bool(node(a, "ob-messages-cover")) and is_open(),
          [bool(node(a, "ob-messages-cover")), is_open()])
    # On the window's visible part: the column closes, and the window gets nothing (it is not
    # focused nor brought to the front: its cover stays, and Files keeps the focus).
    app_was = node(a, "ob-app-name").get("label")
    pointer("move", int(o["x"] + edge - 60), int(o["y"] + y))
    pointer("click")
    closed = wait_for(lambda: not node(a, "ob-panel"), tries=20)
    check("onblack.press-on-window-closes", bool(closed) and bool(node(a, "ob-messages-cover"))
          and node(a, "ob-app-name").get("label") == app_was == "Files",
          {"column gone": bool(closed), "Messages' cover": bool(node(a, "ob-messages-cover")), "app": [app_was, node(a, "ob-app-name").get("label")]})

    # The motion, frame by frame, both ways: the edge travels on Move, and the content comes on
    # Appear with its blur, 40 ms behind the edge (the owner, 2026-12-23: "Let's move the delay to
    # 40ms."), and goes with it at once. Each
    # frame draws both at one moment of their own clock, so how far each is along its spring says
    # how long each has been moving, and the difference is the delay: exact whatever the frames'
    # times were. (Until T2600 it was read from when each start fell between two frames, which a
    # hosted runner's frames left too wide to tell 40 ms from none.) The column has just closed: its
    # own motion is let finish first.
    a.inspect.idle(5)
    width = lambda frames: [(t, n["ob-area"]["rect"][2]) for t, n in frames if (n.get("ob-area") or {}).get("rect")]
    opening = record(lambda: click(a, "ob-clock"), 1.6 * standard("motion-move"))
    edge_in, edge_seen = edge_verdict(width(opening), 1440 - 392, on_clock("motion-move"))
    judge("onblack.edge-opens-on-the-standard", edge_in, edge_seen)
    content_in, content_seen = fade_verdict(fades(opening, "ob-reveal"), 1, on_clock("motion-appear"), 12)
    judge("onblack.content-comes-with-its-blur", content_in, content_seen)
    # The notices come with the column, as a whole, with no entrance of their own inside its own: one
    # that has none is recorded as faded and as blurred as the column that holds it.
    pairs = [(n["ob-panel-c-b2"], n["ob-reveal"]) for _, n in opening if n.get("ob-panel-c-b2") and n.get("ob-reveal")]
    apart = max((abs(c["opacity"] - v["opacity"]) for v, c in pairs), default=None)
    softer = max((v["blur"] - c["blur"] for v, c in pairs), default=None)
    fading = sum(0.02 < c["opacity"] < 0.98 for _, c in pairs)
    seen = {"frames of the fade": fading, "most opacity apart from the column's": apart, "most blur beyond it (pt)": softer}
    if fading < 3:
        not_judged("onblack.notices-come-with-the-column", "under three frames of the fade were drawn", seen)
    else:
        check("onblack.notices-come-with-the-column", apart <= 0.01 and softer <= 0.1, seen)
    # In each frame that draws both on their way, how long the edge has been moving less how long
    # the content has: the delay, by each frame's own clock.
    delays = []
    for _, n in opening:
        area, content = n.get("ob-area") or {}, n.get("ob-reveal")
        if not area.get("rect") or not content:
            continue
        left, unseen = abs(area["rect"][2] - (1440 - 392)) / 392, 1 - content["opacity"]
        if 1 / 392 <= left < 0.999 and 0.01 <= unseen <= 0.99:
            delays.append((spent(left) * standard("motion-move") - spent(unseen) * standard("motion-appear")) * 1000 / (2 * math.pi))
    seen = {"the delay (ms), by the middle frame": round(statistics.median(delays), 1) if delays else None,
            "of so many frames": len(delays), "least and most": [round(min(delays), 1), round(max(delays), 1)] if delays else None}
    if len(delays) < 3:
        not_judged("onblack.content-starts-40-ms-behind", "under three frames draw both on their way", seen)
    else:
        check("onblack.content-starts-40-ms-behind", abs(statistics.median(delays) - 40) <= DELAY_SLACK, seen)
    closing = record(lambda: click(a, "ob-clock"), 1.6 * standard("motion-move-out"), ON_BLACK_SCALE_CLOSING)
    judge("onblack.edge-closes-on-the-standard", *edge_verdict(width(closing), 1440, on_clock("motion-move-out", ON_BLACK_SCALE_CLOSING)))
    judge("onblack.content-goes-with-its-blur", *fade_verdict(fades(closing, "ob-reveal"), 0, on_clock("motion-appear-out", ON_BLACK_SCALE_CLOSING), 12))

    # A banner comes and goes in its place, on Appear with its blur: it grows from its top end
    # corner by 4% of its 360 pt, and never travels in from the screen's edge.
    aside()
    coming = record(lambda: a.inspect.act("ob-post", "press"))
    banner = node(a, "banner-ob")
    going = record(lambda: a.inspect.act("banner-ob-open", "press"))
    at = banner.get("bounds") or [0, 0, 0, 0]
    blur = max(2, min(12, min(at[2:]) / 8))
    judge("onblack.banner-comes-with-its-blur", *fade_verdict(fades(coming, "banner-ob"), 1, standard("motion-appear"), blur))
    judge("onblack.banner-goes-with-its-blur", *fade_verdict(fades(going, "banner-ob"), 0, standard("motion-appear-out"), blur))
    starts = [n["banner-ob"]["rect"][0] for _, n in coming + going if (n.get("banner-ob") or {}).get("rect")]
    check("onblack.banner-stays-in-its-place", at[0] + at[2] == 1440 - 8 and len(starts) > 1 and at[0] - 0.5 <= min(starts) and max(starts) <= at[0] + 0.04 * at[2] + 0.5
          and not node(a, "banner-ob"), {"its place": at, "its start edge": [round(min(starts), 1), round(max(starts), 1)] if starts else None})

    do.click("ob-clock")
    wait_for(lambda: node(a, "ob-panel-clear-all"))
    do.click("ob-panel-clear-all")
    wait_for(lambda: not node(a, "ob-panel-list"))
    said = [n.get("label") for n in walk(node(a, "ob-panel")) if n.get("label")]
    check("onblack.clear-all", not node(a, "ob-panel-list") and "No Notifications" in said, said)
    # A press on the desktop's background, clear of both windows: the column closes.
    pointer("move", int(o["x"] + 300), int(o["y"] + after[1] + after[3] - 30))
    pointer("click")
    closed = wait_for(lambda: not node(a, "ob-panel"), tries=20)
    check("onblack.background-closes", bool(closed), None)
    # Opened empty, and a notice arrives: "No Notifications" leaves as anything does.
    do.settle()
    do.click("ob-clock")
    wait_for(lambda: node(a, "ob-panel-empty"))
    a.inspect.idle(5)
    arriving = record(lambda: a.inspect.act("ob-post", "press"), 1.6 * standard("motion-appear"))
    empty = next((n["ob-panel-empty"]["rect"] for _, n in arriving if n.get("ob-panel-empty")), [0, 0, 0, 0])
    between = lambda id: sum(0.02 < n[id]["opacity"] < 0.98 for _, n in arriving if n.get(id))
    if between("banner-ob") >= 3 and not between("ob-panel-empty"):
        # The banner posted with it was drawn coming in, so there were frames to show it leaving.
        check("onblack.empty-goes-with-its-blur", False, {"why": "gone at once", "frames of the banner's fade": between("banner-ob"), "its place": empty})
    else:
        judge("onblack.empty-goes-with-its-blur", *fade_verdict(fades(arriving, "ob-panel-empty"), 0, on_clock("motion-appear-out"), max(2, min(12, min(empty[2:]) / 8))))
    a.inspect.act("banner-ob-open", "press")
    do.key("Escape")
    wait_for(lambda: not node(a, "ob-panel"), tries=20)
    control_center_checks(a)


def control_center_checks(a):
    """The Control Center (desktop/quickControls.tsx, T203 stage two; D210) at the column's top: a
    tile toggles in one press and says so; turning Wi-Fi on passes through a busy state that moves
    nothing (the owner, 2026-12-22); a chevron opens its setting's menu, with what is chosen checked
    and the page in Settings, Escape closes the menu alone and returns to the chevron, and a choice
    reaches the tile; a bar moves by 5% with an arrow; Escape on the tiles closes the column, the
    focus back on the clock."""
    do = Answered(a)
    def states(i):
        return node(a, i).get("states") or []

    def value(i):
        try:
            return float(str(node(a, i).get("value")).rstrip("%"))
        except (TypeError, ValueError):
            return None
    a.inspect.act("ob-clock", "focus")
    do.settle()
    do.key("space")
    wait_for(lambda: node(a, "ob-cc-tiles"), tries=20)
    was = states("ob-cc-focus")
    a.inspect.act("ob-cc-focus", "press")
    now = wait_for(lambda: "checked" in states("ob-cc-focus"))
    check("cc.tile-toggles-in-one-press", "checked" not in was and bool(now) and node(a, "ob-cc-focus").get("label") == "Do Not Disturb",
          [was, states("ob-cc-focus"), node(a, "ob-cc-focus").get("label")])
    a.inspect.act("ob-cc-focus", "press")
    box = node(a, "ob-cc-wifi").get("bounds")
    a.inspect.act("ob-cc-wifi", "press")
    off = wait_for(lambda: node(a, "ob-cc-wifi").get("label") == "Wi-Fi" and "unchecked" in states("ob-cc-wifi"))
    a.inspect.act("ob-cc-wifi", "press")
    busy = wait_for(lambda: node(a, "ob-cc-wifi").get("label") == "Wi-Fi, Turning On…", tries=6)
    busy_box = node(a, "ob-cc-wifi").get("bounds")
    on_again = wait_for(lambda: node(a, "ob-cc-wifi").get("label") == "Wi-Fi, Home", tries=20)
    check("cc.radio-busy-then-on", bool(off) and bool(busy) and bool(on_again) and bool(box) and busy_box == box, [node(a, "ob-cc-wifi").get("label"), box, busy_box])
    menu = lambda: next((n for n in walk(a.tree()) if n.get("role") == "menu" and n.get("label") == "Bluetooth Options"), {})
    a.inspect.act("ob-cc-bluetooth-detail", "focus")
    do.settle()
    do.key("space")
    wait_for(menu)
    items = {n.get("label"): n.get("states") or [] for n in walk(menu()) if str(n.get("role")).startswith("menuitem")}
    check("cc.chevron-opens-its-menu", {"Turn Bluetooth Off", "Ana's Headphones", "Trackpad", "Bluetooth Settings…"} <= set(items)
          and "checked" in items["Ana's Headphones"] and "checked" not in items["Trackpad"] and bool(node(a, "ob-panel")), items)
    key("Escape")
    left = wait_for(lambda: not menu())
    time.sleep(0.3)
    check("cc.menu-escape-returns", bool(left) and bool(node(a, "ob-panel")) and "ob-cc-bluetooth-detail" in focused(a), focused(a))
    do.key("space")
    wait_for(menu)
    do.key("Home")
    do.key("Return")
    chosen = wait_for(lambda: node(a, "ob-cc-bluetooth").get("label") == "Bluetooth" and "unchecked" in states("ob-cc-bluetooth"))
    check("cc.menu-choice-reaches-the-tile", bool(chosen) and not menu(), node(a, "ob-cc-bluetooth").get("label"))
    a.inspect.act("ob-cc-volume", "focus")
    do.settle()
    v0 = value("ob-cc-volume")
    do.key("Right")
    v1 = value("ob-cc-volume")
    check("cc.bar-arrow-steps", v0 is not None and v1 is not None and abs((v1 - v0) - (0.05 if v0 <= 1 else 5)) < 0.011 * (1 if v0 <= 1 else 100),
          {"before": node(a, "ob-cc-volume").get("value") if v0 is None else v0, "after": v1})
    do.key("Escape")
    closed = wait_for(lambda: not node(a, "ob-panel"), tries=20)
    check("cc.escape-closes-to-the-clock", bool(closed) and "ob-clock" in focused(a), focused(a))


def on_black():
    a = App(bundle=os.path.join(HERE, "app", "dist", "notificationsOnBlack.mjs"), size="1440x900",
            env={"KIT_WATCH_DRAWN": "ob-area,ob-reveal,ob-panel-event,ob-panel-c-b2,ob-panel-empty,banner-ob"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        on_black_checks(a)
    finally:
        a.stop()


def appearance_checks(a):
    """A part of a window in the other appearance (the `appearance` prop, T225): a box marked
    `appearance="dark"` in a light window is drawn as the same box in a dark window, its switch and
    button included; and a select's list opened from inside it is a dark menu in a light window."""
    do = Answered(a)
    shots = os.path.join(KIT, "tests", "results", "appearance")
    os.makedirs(shots, exist_ok=True)

    def picture(id, name):
        path = os.path.join(shots, f"{name}.png")
        a.inspect.call("snapshot", path=path, id=id)
        return list(Image.open(path).convert("RGB").getdata())
    a.inspect.call("appearance", dark=False)
    do.settle()
    island = picture("appearance-island", "island-in-light")
    a.inspect.call("appearance", dark=True)
    do.settle()
    plain = picture("appearance-plain", "plain-in-dark")
    differ = [max(abs(p[k] - q[k]) for k in range(3)) for p, q in zip(island, plain)]
    check("appearance.dark-island-is-the-dark-window", len(island) == len(plain) and len(island) > 0 and max(differ) <= 2,
          {"pixels": [len(island), len(plain)], "largest difference": max(differ) if differ else None})
    a.inspect.call("appearance", dark=False)
    do.settle()
    do.click("appearance-island-select")
    lst = wait_for(lambda: node(a, "appearance-island-select-list"))
    px = picture("appearance-island-select-list", "island-menu-in-light") if lst else []
    mean = sum(sum(p) / 3 for p in px) / len(px) if px else None
    check("appearance.menu-from-the-island-is-dark", bool(lst) and mean is not None and mean < 110, {"mean": round(mean) if mean else None})
    key("Escape")


def appearance():
    a = App(bundle=os.path.join(HERE, "app", "dist", "appearance.mjs"), size="560x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        appearance_checks(a)
    finally:
        a.stop()


def focus_within_checks(a):
    """The focus entering and leaving a part of a window (the `onFocusWithin` prop, T203): one
    "+" when the keyboard enters the group, nothing while it moves between the group's buttons,
    one "-" when it leaves; nothing when the window loses the keyboard (the focus stays the
    window's, on the same button); and "-" to a group whose only focused button is removed."""
    def log():
        return node(a, "fw-log").get("label")

    def settle(want):
        return wait_for(lambda: log() == want, tries=16) or False
    a.inspect.act("fw-one", "focus")
    entered = settle("+")
    key("Tab")
    time.sleep(0.3)
    on_two = focused(a)
    check("focuswithin.enters-once", entered and log() == "+" and any(str(i) == "fw-two" for i in on_two), [log(), on_two])
    key("Tab")
    key("Tab")
    left = settle("+-")
    check("focuswithin.leaves-once", left and any(str(i) == "fw-outside" for i in focused(a)), [log(), focused(a)])
    a.inspect.act("fw-one", "focus")
    settle("+-+")
    # The window losing the keyboard is not the focus leaving the group: the button stays the
    # window's focused element and has the focus again when the window does, so nothing is sent
    # (as the focus event itself does).
    with blurred():
        time.sleep(0.6)
        during = log()
    time.sleep(0.6)
    check("focuswithin.window-blur-sends-nothing", during == "+-+" and log() == "+-+" and "fw-one" in focused(a), {"during": during, "after": log(), "focused": focused(a)})
    # The focused button removed: its group, which no longer holds the focus wherever the window
    # puts it next, hears that it left.
    lone = lambda: node(a, "fw-lone-log").get("label")
    a.inspect.act("fw-gone", "focus")
    wait_for(lambda: str(lone()).endswith("+"))
    before = lone()
    key("space")
    gone = wait_for(lambda: not node(a, "fw-gone"))
    time.sleep(0.4)
    check("focuswithin.focused-child-removed", bool(gone) and str(before).endswith("+") and lone() == f"{before}-", {"before": before, "after": lone(), "focused": focused(a)})


def focus_within():
    a = App(bundle=os.path.join(HERE, "app", "dist", "focusWithin.mjs"), size="480x240")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        focus_within_checks(a)
    finally:
        a.stop()


def lock_checks(a):
    """The lock screen (lock-screen/lockScreen.tsx, T205), candidate A with three people: the
    keyboard alone chooses a person, types, submits and goes back; the field is a secure field
    named for its person; a refusal is announced as a status; each person is a button named by
    their name; the background is not exposed and takes no press."""
    do = Answered(a)
    def field():
        return node(a, "lock-field")

    def named():
        return field().get("label")

    def wait_label(want, tries=16):
        for _ in range(tries):
            if named() == want:
                return True
            time.sleep(0.15)
        return False

    def message(want, tries=20):
        for _ in range(tries):
            m = node(a, "lock-message")
            if m.get("label") == want:
                return m
            time.sleep(0.15)
        return node(a, "lock-message")

    for _ in range(14):
        if "lock-field" in focused(a):
            break
        time.sleep(0.15)
    f = field()
    print("lock: the field as the tree has it:", json.dumps(f, ensure_ascii=False)[:300], "; focused at start:", focused(a), flush=True)
    check("lock.field-named", f.get("role") == "textbox" and named() == "Password for Ada Brennan", [f.get("role"), named()])
    people = {"ada": "Ada Brennan, signed in", "tomas": "Tomás Ruiz", "mei": "Mei Tanaka, signed in"}
    seen = {id: (node(a, f"lock-user-{id}").get("role"), node(a, f"lock-user-{id}").get("label")) for id in people}
    check("lock.users-are-buttons", all(seen[id] == ("button", label) for id, label in people.items()), seen)
    # The background: nothing of it in the tree, and a press on it changes nothing.
    check("lock.background-hidden", find(a.tree(), "lock-background") is None, None)
    o = window_rect(a.p.pid)
    before = (field().get("label"), [node(a, f"lock-user-{id}").get("states") for id in people])
    pointer("move", int(o["x"] + 120), int(o["y"] + 640))
    pointer("click")
    time.sleep(0.3)
    after = (field().get("label"), [node(a, f"lock-user-{id}").get("states") for id in people])
    check("lock.background-takes-no-press", before == after and not [i for i in focused(a) if i not in ("lock-field", None)], [before, after, focused(a)])
    # A press on the field gives it the keys (a window that has just opened may not have given its
    # first field the focus yet; printed above).
    do.click("lock-field")
    check("lock.field-focused", "lock-field" in focused(a), focused(a))
    # Right chooses the next person, with a fresh field focused.
    do.key("Right")
    check("lock.arrow-chooses", wait_label("Password for Tomás Ruiz") and "lock-field" in focused(a)
          and "selected" in (node(a, "lock-user-tomas").get("states") or []), [named(), focused(a), node(a, "lock-user-tomas").get("states")])
    # Typed text goes to the field and is not exposed: a secure field.
    typed("wrong")
    v = field().get("value") or ""
    check("lock.field-secure", "wrong" not in v, v)
    do.key("Return")
    m = message("Incorrect password. Try again.")
    # (That it is said is the lock's own check: apps/lock, heard.tsx.)
    check("lock.refusal-shown", m.get("label") == "Incorrect password. Try again.",
          [m.get("role"), m.get("label"), m.get("states")])
    # Escape with the field empty goes back: nobody chosen.
    do.key("Escape")
    states = [node(a, f"lock-user-{id}").get("states") or [] for id in people]
    check("lock.escape-goes-back", not any("selected" in s for s in states), states)
    # Left chooses again; the made-up password is accepted.
    do.key("Left")
    check("lock.back-and-choose", wait_label("Password for Ada Brennan"), named())
    do.typed("letmein")
    do.key("Return")
    ok = False
    for _ in range(20):
        u = node(a, "lock-unlocked")
        if u.get("label") == "Unlocked: Ada Brennan":
            ok = True
            break
        time.sleep(0.15)
    check("lock.accepted", ok, node(a, "lock-unlocked"))
    # A person is chosen by pressing their button too, and the field keeps the keys.
    a.inspect.act("lock-again", "press")
    do.settle()
    do.click("lock-user-mei")
    check("lock.press-chooses", wait_label("Password for Mei Tanaka"), named())
    # A press outside a field takes the keys from it (the framework's rule today: printed, not
    # judged; kit/design/lock-screen.md); a press on the field gives them back.
    print("lock: focused after a press on a person:", focused(a), flush=True)
    do.click("lock-field")
    do.typed("x")
    check("lock.typing-after-press", "lock-field" in focused(a) and "disabled" not in (node(a, "lock-submit").get("states") or []),
          [focused(a), node(a, "lock-submit").get("states")])


def lock():
    a = App(bundle=os.path.join(HERE, "app", "dist", "lock.mjs"), size="1440x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        lock_checks(a)
    finally:
        a.stop()


def liquid_checks(a):
    """The overlay that comes out of the black bar (desktop/liquidOverlay.tsx, T226): a change
    brings a status (a polite live region) named with the value, while the focus stays on the
    button that made it; nothing in it can take the focus; the pill rests centered, 8 pt under the
    28 pt bar, 232 by 44, its content inside it and moving with it; without a GPU it is the pill
    alone, nothing else drawn; a second change updates it in place; it is gone after its time (1 s
    after the last change in the test app, then 0.32 s going back)."""
    check("liquid.absent-before", not node(a, "liquid-pill"), node(a, "liquid-pill"))
    a.inspect.act("liquid-raise", "focus")
    time.sleep(0.2)
    key("space")
    n = wait_for(lambda: node(a, "liquid-pill"))
    check("liquid.status", bool(n) and n.get("role") == "status" and n.get("label") == "Volume, 63%" and "live-polite" in (n.get("states") or []),
          [n and n.get("role"), n and n.get("label"), n and n.get("states")])
    check("liquid.focus-stays", "liquid-raise" in focused(a), focused(a))
    check("liquid.not-focusable", bool(n) and not any("focusable" in (x.get("states") or []) for x in walk(n))
          and not any(x.get("role") not in ("none", "group", "text", "image") or x.get("label") for x in walk(n)[1:]),
          [(x.get("id"), x.get("role"), x.get("label"), x.get("states")) for x in walk(n)] if n else None)
    b = [round(v) for v in (bounds(a, "liquid-pill") or [0, 0, 0, 0])]
    check("liquid.rest-place", b == [384, 36, 232, 44], b)
    # The content moves with the pill (owner, 2026-12-21): at sampled moments the middle of its
    # ink (the white icon and the level's filled part) is within a point of the black pill's
    # middle down, and as far from it across each time, read from the window's pixels. Here,
    # with no GPU, the scene is not drawn and the pill stays at its place; on a GPU the scene
    # moves the pill with its content inside it (kit_core::liquid, the_pill_follows_the_offset).
    import tempfile
    d = tempfile.mkdtemp(prefix="kit-t226-")

    def middles(name):
        p = os.path.join(d, f"{name}.png")
        a.inspect.call("snapshot", path=p, rect=[360, 28, 280, 72])
        im = Image.open(p).convert("RGB")
        s = im.width / 280
        px = [(x, y, im.getpixel((x, y))) for y in range(im.height) for x in range(im.width)]
        dark = [(x, y) for x, y, c in px if max(c) < 40]
        if not dark:
            return None
        x0, x1 = min(q[0] for q in dark), max(q[0] for q in dark)
        y0, y1 = min(q[1] for q in dark), max(q[1] for q in dark)
        # White inside the pill, away from its ends' corners (where the ground shows).
        ink = [(x, y) for x, y, c in px if min(c) > 200 and x0 + 10 * s < x < x1 - 10 * s and y0 + 4 * s < y < y1 - 4 * s]
        mid = lambda pts: None if not pts else ((min(q[0] for q in pts) + max(q[0] for q in pts) + 1) / 2 / s, (min(q[1] for q in pts) + max(q[1] for q in pts) + 1) / 2 / s)
        pill, content = mid(dark), mid(ink)
        return None if not pill or not content else (round(content[0] - pill[0], 2), round(content[1] - pill[1], 2))
    seen = []
    for i in range(3):
        seen.append(middles(f"follow-{i}"))
        time.sleep(0.05)
    check("liquid.content-follows", all(m and abs(m[1]) < 1 and abs(m[0] - seen[0][0]) < 1 for m in seen), seen)
    # Where scenes are not drawn (no GPU here), the plain form: the pill at rest and nothing else
    # black below the bar (no neck, no bulge of the bar's edge), read from the window's pixels on
    # a column through the pill's straight part between the icon and the level (x 422): the
    # area's ground from the bar's edge (28) to the pill's top (36), black through the pill, the
    # ground again under it (80); and either side of the pill's ends.
    p = os.path.join(d, "plain.png")
    a.inspect.call("snapshot", path=p, rect=[380, 28, 240, 72])
    im = Image.open(p).convert("RGB")
    s = im.width / 240
    dark = lambda x, y: max(im.getpixel((int(x * s), int(y * s)))) < 40
    column = [dark(42, y) for y in range(0, 72)]
    edges = [dark(x, 22) for x in (3, 237)] + [dark(x, 22) for x in (8, 232)]
    check("liquid.plain-is-the-pill", column[1:7] == [False] * 6 and all(column[9:51]) and column[53:71] == [False] * 18 and edges == [False, False, True, True],
          ["".join("#" if v else "." for v in column), edges])
    # A second change while it is out (within its 1 s): the same status, its new value.
    key("space")
    check("liquid.updates-in-place", wait_for(lambda: (node(a, "liquid-pill") or {}).get("label") == "Volume, 69%"), node(a, "liquid-pill"))
    # Tab from the button goes on to the next button, never into the overlay.
    key("Tab")
    time.sleep(0.2)
    check("liquid.tab-skips", "liquid-after" in focused(a), focused(a))
    # 1 s after the last change it goes back (0.5 s), and is gone.
    time.sleep(1.0)
    check("liquid.gone-after", wait_for(lambda: not node(a, "liquid-pill")), node(a, "liquid-pill"))


def bind_start_checks(a):
    """A binding made after its shared value was set starts at that value (docs/protocol.md,
    "Bindings on the drawing thread"; the liquid's pill depends on it): the value is set to 40,
    then a red 20 pt square laid out at 900, 120 and bound to it (y) is added; it must be drawn at
    900, 160, read from the window's pixels, not at 120."""
    import tempfile
    a.inspect.act("liquid-probe-set", "press")
    a.inspect.idle(5)
    a.inspect.act("liquid-probe-add", "press")
    check("bind.added", wait_for(lambda: node(a, "liquid-probe")), node(a, "liquid-probe"))
    a.inspect.idle(5)
    time.sleep(0.2)
    p = os.path.join(tempfile.mkdtemp(prefix="kit-t226-"), "probe.png")
    a.inspect.call("snapshot", path=p, rect=[880, 100, 60, 100])
    im = Image.open(p).convert("RGB")
    s = im.width / 60
    rows = [y for y in range(im.height) if any(im.getpixel((x, y))[0] > 200 and im.getpixel((x, y))[1] < 80 for x in range(im.width))]
    top = (rows[0] / s + 100) if rows else None
    check("bind.starts-at-source", top is not None and abs(top - 160) < 1 and abs((rows[-1] + 1) / s + 100 - 180) < 1, [top, rows and (rows[-1] + 1) / s + 100])


def liquid():
    a = App(bundle=os.path.join(HERE, "app", "dist", "liquidOverlay.mjs"), size="1000x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        liquid_checks(a)
        bind_start_checks(a)
    finally:
        a.stop()


def now_playing_checks(a):
    """The now-playing indicator in the black bar (desktop/nowPlayingIndicator.tsx, T313), with the
    settled motion (NOW_PLAYING_GROW, the owner, 2026-12-21: "Ok. Let's ship it in the canvas like
    that."): the item is a button named with what is playing, centered in the bar; a press brings
    the panel out (a group named Now Playing; the item, faded out, leaves the tree) to its place,
    centered 8 pt under the 28 pt bar, 320 by 90; Next in the panel changes the track, and a quick
    second Next ends on the track after it with only its title in the panel; the pointer leaving
    lets it go back and the item returns, named with the last track; the pointer coming over the
    item brings it out again, its shape starting as a pill around the item (the bar's height, 6 pt
    each side) and coming to rest on its spring (0.3 s, a bounce of 0.15) with its last step under
    half a point and nothing past it by more than one. The shape itself has no role, so it is read
    in the drawn frames; the panel, which fills it at rest, is read in the tree."""
    do = Answered(a)
    rest = [340, 36, 320, 90]
    item = node(a, "np-item")
    ib = item.get("bounds") or [0, 0, 0, 0]
    check("np.item", item.get("role") == "button" and item.get("label") == "Now Playing: Salt and Cedar, The Long Field"
          and abs(ib[0] + ib[2] / 2 - 500) < 1 and ib[1] >= 0 and ib[1] + ib[3] <= 28 and not node(a, "np-expanded-panel"),
          [item.get("role"), item.get("label"), ib, bool(node(a, "np-expanded-panel"))])

    # A press (a keyboard, a touch) brings it out.
    a.inspect.act("np-item", "focus")
    do.settle()
    do.key("space")
    panel = wait_for(lambda: node(a, "np-expanded-panel"))
    check("np.press-opens", bool(panel) and panel.get("role") == "group" and panel.get("label") == "Now Playing",
          [panel and panel.get("role"), panel and panel.get("label")])
    do.settle()
    b = [round(v) for v in (bounds(a, "np-expanded-panel") or [0, 0, 0, 0])]
    check("np.rest-place", b == rest, b)

    # Next in the panel: the next track; two quick presses end on the one after, its title alone.
    texts = lambda: [n.get("label") for n in walk(node(a, "np-expanded-panel") or {}) if n.get("label")]
    do.click("np-expanded-panel-next")
    a.inspect.idle(5)
    check("np.next", "Tidewater" in texts() and "Salt and Cedar" not in texts(), texts())
    # The pointer is still over Next.
    pointer("click")
    time.sleep(0.05)
    pointer("click")
    a.inspect.idle(5)
    time.sleep(0.6)
    now = texts()
    check("np.quick-next-ends-on-the-last", "Orchard in March" in now and not any(t in now for t in ("Salt and Cedar", "Tidewater", "Night Ferry")), now)

    # The pointer leaving: it goes back (90 ms, then its spring), and the item is back, named with
    # the last track.
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + 500), int(o["y"] + 300))
    gone = wait_for(lambda: not node(a, "np-expanded-panel"))
    back = wait_for(lambda: (node(a, "np-item") or {}).get("label"))
    check("np.leaves", bool(gone) and back == "Now Playing: Orchard in March, Juno Hale", [bool(gone), back])

    # The pointer over the item, frame by frame: the shape starts as a pill around the item and
    # comes to rest at the panel's place.
    a.inspect.idle(5)
    time.sleep(0.3)
    ib = node(a, "np-item").get("bounds") or [0, 0, 0, 0]
    a.inspect.call("lists", record=True)
    pointer("move", int(o["x"] + ib[0] + ib[2] / 2), int(o["y"] + ib[1] + ib[3] / 2))
    time.sleep(0.9)
    a.inspect.idle(5)
    frames = [(f.get("at"), (f.get("nodes") or {}).get("np-expanded-shape")) for f in a.inspect.call("lists", record=False).get("drawn") or []]
    rects = [(t, n["rect"]) for t, n in frames if n and n.get("rect")]
    first = rects[0][1] if rects else None
    # The pill around the item: the Place that holds it is the item's width (its padding included).
    want_w = ib[2] + 12
    check("np.starts-as-a-pill-around-the-item", bool(first) and abs(first[2] - want_w) < 1.5 and abs(first[3] - 28) < 0.5 and abs(first[1]) < 0.5
          and abs(first[0] + first[2] / 2 - 500) < 1, {"first": first, "item": ib, "want width": want_w})
    last = rects[-1][1] if rects else None
    steps = [max(abs(r1[i] - r0[i]) for i in range(4)) for (_, r0), (_, r1) in zip(rects, rects[1:])]
    moving = [s for s in steps if s > 0.01]
    past = max((r[2] - rest[2] for _, r in rects), default=0), max((r[3] - rest[3] for _, r in rects), default=0)
    check("np.comes-to-rest", bool(last) and all(abs(last[i] - rest[i]) < 0.5 for i in range(4)) and len(moving) >= 4
          and moving[-1] <= 0.5 and max(past) <= 1.0,
          {"frames": len(rects), "moving": len(moving), "last steps (pt)": [round(s, 2) for s in moving[-6:]], "past rest (w, h)": [round(v, 2) for v in past], "last": last})
    pointer("move", int(o["x"] + 500), int(o["y"] + 300))
    wait_for(lambda: not node(a, "np-expanded-panel"))


def now_playing_change_checks(a):
    """A new track, frame by frame (T338; the owner, 2026-12-26: "The width of the element should
    animate. Right now the other elements around it jump, which is not what we want."): the item's
    width and its start (where the artwork is), the artist and the level each move to their new
    places over several frames. No step between two drawn frames is more than half of the way, and
    at least 4 frames show the part under way (between 5 and 95 % of it). A spring of 0.3 s goes at
    most an eighth of its way in a frame of 60 Hz, so half leaves room for a session that drops
    frames; a width taken at once is one step of the whole way, with no frame under way. Judged where
    a part has 8 pt to go or more, which each has in two changes at least."""
    parts = {"width": ("np-item", 2), "start": ("np-item", 0), "artist": ("np-text-artist", 0), "level": ("np-level", 0)}
    seen = {name: [] for name in parts}
    for _ in range(4):
        a.inspect.idle(5)
        a.inspect.call("lists", record=True)
        a.inspect.present()  # the frame before the change
        a.inspect.act("np-next", "press")
        time.sleep(1.0)
        a.inspect.idle(5)
        drawn = [f.get("nodes") or {} for f in a.inspect.call("lists", record=False).get("drawn") or []]
        for name, (id, side) in parts.items():
            v = [n[id]["rect"][side] for n in drawn if (n.get(id) or {}).get("rect")]
            way = v[-1] - v[0] if v else 0
            if abs(way) < 8:
                continue
            under_way = sum(0.05 < (x - v[0]) / way < 0.95 for x in v)
            seen[name].append({"way (pt)": round(way, 1), "largest step": round(max(abs(q - p) for p, q in zip(v, v[1:])) / abs(way), 2), "frames under way": under_way})
    for name, changes in seen.items():
        ok = len(changes) >= 2 and all(c["largest step"] <= 0.5 and c["frames under way"] >= 4 for c in changes)
        check(f"np.change.{name}-moves", ok, changes)


def now_playing():
    a = App(bundle=os.path.join(HERE, "app", "dist", "nowPlaying.mjs"), size="1000x400",
            env={"KIT_WATCH_DRAWN": "np-expanded-shape,np-item,np-text-artist,np-level"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        now_playing_checks(a)
        now_playing_change_checks(a)
    finally:
        a.stop()


def combined_checks(a):
    """The combined launcher (app-grid/combinedLauncher.tsx, T219) with the everyday set: 34 cells,
    5 a row, 20 a page. The field has the focus on open and on reopen and keeps it; nothing is
    selected until a key moves (Return opens nothing); Down enters the grid, the arrows move over
    it as drawn, Up from its top row gives the selection back; typing shows the quick launcher's
    results in place of the grid, their first row selected, Up and Down moving in them, Left and
    Right moving the caret; Return opens the row on screen; Escape clears the text, back to the
    grid, then closes; a group opens and Escape closes it first; a press outside leaves; the roles
    and names say a dialog, a search field, a grid of apps and a list of results."""
    do = Answered(a)
    sel = lambda: [n.get("id") for n in walk(node(a, "cl-grid")) if n.get("role") == "button" and "selected" in (n.get("states") or [])] if node(a, "cl-grid") else None
    has_field = lambda: "cl-field" in focused(a)

    def options():
        r = node(a, "cl-results")
        return [(n.get("id"), n.get("label"), "selected" in (n.get("states") or [])) for n in walk(r) if n.get("role") == "option"] if r else []

    def chosen():
        return next((o[1] for o in options() if o[2]), None)

    def reopen():
        a.action("test-reopen")
        do.settle()

    def settle():
        a.inspect.idle(5)
        time.sleep(0.1)

    check("combined.focus-on-open", wait_for(has_field), focused(a))
    d, field, grid = node(a, "cl"), node(a, "cl-field"), node(a, "cl-grid")
    cells = [n.get("label") for n in walk(grid) if n.get("role") == "button"]
    check("combined.a11y", d.get("role") == "dialog" and d.get("label") == "Launcher" and field.get("role") == "textbox" and field.get("label") == "Search"
          and grid.get("role") == "grid" and grid.get("label") == "Apps" and len(cells) == 20 and cells[:2] == ["Files", "Settings"],
          {"dialog": [d.get("role"), d.get("label")], "field": [field.get("role"), field.get("label")], "grid": [grid.get("role"), grid.get("label")], "cells": cells[:2]})
    check("combined.nothing-selected", sel() == [], sel())
    key("Return")
    settle()
    check("combined.return-on-nothing-opens-nothing", out(a, "cl-open") == "true" and out(a, "cl-opened") == "", [out(a, "cl-open"), out(a, "cl-opened")])

    # Down enters the grid; Right, Down, Up, Up: as drawn (Photos under Settings, 5 a row), then the field.
    seen = []
    for k in ("Down", "Right", "Down", "Up", "Up"):
        do.key(k)
        seen.append(sel())
    check("combined.arrows", seen == [["cl-grid-files"], ["cl-grid-settings"], ["cl-grid-photos"], ["cl-grid-settings"], []] and has_field(), [seen, focused(a)])
    b0, b1 = (node(a, i).get("bounds") or [0, 0, 0, 0] for i in ("cl-grid-settings", "cl-grid-photos"))
    check("combined.arrows-match-the-picture", abs(b0[0] - b1[0]) < 0.5 and b1[1] > b0[1] + b0[3] - 0.5, {"settings": b0, "photos": b1})
    do.key("Down")
    do.key("Return")
    check("combined.return-opens-selected", out(a, "cl-opened") == "Files|open" and out(a, "cl-open") == "false", [out(a, "cl-opened"), out(a, "cl-open")])

    # Typing: the results in place of the grid; one character finds apps only.
    reopen()
    check("combined.focus-on-reopen", wait_for(has_field), focused(a))
    typed("m")
    settle()
    one = options()
    check("combined.one-character-apps-only", len(one) > 0 and all(str(o[0]).startswith("cl-results-app-") for o in one) and not node(a, "cl-grid"),
          [o[0] for o in one])
    do.typed("a")
    rows = wait_for(lambda: len(options()) > 2 and options())
    names = [o[1] for o in rows or []]
    lst = node(a, "cl-results")
    check("combined.typing-shows-results", lst.get("role") == "listbox" and lst.get("label") == "Results" and names[:2] == ["Mail", "Maps"]
          and any("." in str(n) for n in names[2:]) and chosen() == "Mail", [lst.get("role"), lst.get("label"), names[:6], chosen()])
    key("Left")
    settle()
    check("combined.left-is-the-carets", chosen() == "Mail" and node(a, "cl-field").get("value") == "ma" and has_field(), [chosen(), node(a, "cl-field").get("value")])
    do.key("Down")
    check("combined.down-moves-in-results", chosen() == "Maps" and has_field(), [chosen(), focused(a)])
    do.key("Return")
    check("combined.return-opens-shown", out(a, "cl-opened") == "Maps|open" and out(a, "cl-open") == "false", [out(a, "cl-opened"), out(a, "cl-open")])

    # With text the field claims the quick launcher's chords: Command-Down and Command-Up move by
    # section, Command-Return reveals (the field claims only the chords it names).
    reopen()
    wait_for(has_field)
    do.typed("ma")
    wait_for(lambda: len(options()) > 2 and chosen() == "Mail")
    do.key("ctrl+Down")
    to_files = wait_for(lambda: "." in str(chosen() or "") and chosen())
    do.key("ctrl+Up")
    back = wait_for(lambda: chosen() == "Mail" and chosen())
    check("combined.mod-arrows-move-by-section", bool(to_files) and back == "Mail" and has_field(), [to_files, chosen(), focused(a)])
    # An app always opens; a file is revealed.
    do.key("ctrl+Down")
    shown = wait_for(lambda: "." in str(chosen() or "") and chosen())
    do.key("ctrl+Return")
    got = out(a, "cl-opened")
    check("combined.mod-return-reveals", bool(shown) and got.endswith("|reveal") and str(shown).split(",")[0] in got, [shown, got])

    # Escape: the text first (back to the grid, nothing selected), then the launcher.
    reopen()
    wait_for(has_field)
    do.typed("ca")
    key("Escape")
    settle()
    first = [node(a, "cl-field").get("value"), out(a, "cl-open"), sel(), bool(node(a, "cl-results"))]
    do.key("Escape")
    check("combined.escape-clears-then-closes", first[0] in ("", None) and first[1] == "true" and first[2] == [] and not first[3] and out(a, "cl-open") == "false",
          [first, out(a, "cl-open")])

    # A group: Page Down to the second page, End to the group, Return opens it, Escape closes it first.
    reopen()
    wait_for(has_field)
    do.key("Next")
    page2 = [n.get("label") for n in walk(node(a, "cl-grid")) if n.get("role") == "button"]
    do.key("End")
    at_end = sel()
    do.key("Return")
    f = node(a, "cl-folder")
    inner = [n.get("label") for n in walk(node(a, "cl-folder-grid")) if n.get("role") == "button" and "selected" in (n.get("states") or [])]
    check("combined.page-down-turns", len(page2) == 14 and at_end == ["cl-grid-folder-utilities"], [len(page2), at_end])
    check("combined.group-opens", f.get("role") == "group" and f.get("label") == "Utilities" and inner == ["Clock"], [f.get("role"), f.get("label"), inner])
    key("Escape")
    settle()
    check("combined.escape-closes-the-group-first", not node(a, "cl-folder") and out(a, "cl-open") == "true", [bool(node(a, "cl-folder")), out(a, "cl-open")])

    # The pointer: a press on an app opens it; a press outside the panel leaves.
    reopen()
    do.click("cl-grid-calendar")
    check("combined.press-opens", out(a, "cl-opened") == "Calendar|open" and out(a, "cl-open") == "false", [out(a, "cl-opened"), out(a, "cl-open")])
    reopen()
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + 24), int(o["y"] + 800))
    pointer("click")
    time.sleep(0.3)
    settle()
    check("combined.press-outside-leaves", out(a, "cl-open") == "false" and out(a, "cl-opened") == "Calendar|open", [out(a, "cl-open"), out(a, "cl-opened")])


def combined():
    a = App(bundle=os.path.join(HERE, "app", "dist", "combined.mjs"), size="1200x860")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        combined_checks(a)
    finally:
        a.stop()


def main():
    files()
    files_ink()
    messages()
    desktop()
    materials()
    blur_keep()
    corners()
    liquid()
    now_playing()
    app_grid()
    launcher()
    notifications()
    on_black()
    appearance()
    focus_within()
    lock()
    combined()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
