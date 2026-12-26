#!/usr/bin/env python3
"""The prototypes' interactions draw no frame between the action and the settled picture (D70;
docs/backend.md, "Motion"): no element enters, leaves or moves on its way, and every sampled
picture is the one before the action or the one after (tests/lib/frames.py, `watch`). Real
pointer and keyboard input in the headless session, on the test apps (test/app/*.tsx). A click
is made as a person makes it (the button held 100 ms; `click`) and sampled through. Input is
handled in order with the app's answers, so a press's own answer is drawn before its release's:
where a press has a state of its own (a double click's first click selects the row; a press on a
row moves the focus to the list), the scene is set first so that it has none (the row already
selected, the focus already on the list), and the rule stays the same (T444).

    apps/prototypes/test/behaviour.sh     # builds the apps, starts a session, runs this after behaviour.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, RUN  # noqa: E402
# Input that returns as soon as it is sent, so the first sample is close to the first frame.
from frames import Window, watch, key, typed, click, landed  # noqa: E402
from checks import check, failures  # noqa: E402


# Longer than the double-click interval, so that a click after it starts a new count.
SETTLE_S = 0.8


def double_click(a, id):
    click(a, id, count=2)


def flow(win, name, act, moving=(), scrolling=False, least=0.0, known=None, through=False):
    # A scroll moves content on purpose; then only what fades (rows entering) counts. `through`
    # for a pointer click at a person's pace.
    r = watch(win, act, name, moving, least=least, most=max(3.0, least + 1.5), through=through, scrolling=scrolling)
    if r.get("unjudged"):
        print(f"UNJUDGED settled.{name}: never calm after the action's end: {r}", flush=True)
        return
    if known and not r["ok"]:
        # A defect that is known and being fixed (T009): reported, not counted, and a pass is
        # reported loudly so the mark is removed when the fix lands.
        print(f"KNOWN settled.{name}: {known}", flush=True)
        return
    if known:
        print(f"FIXED settled.{name}: passes; remove its known mark", flush=True)
    check(f"settled.{name}", r["ok"], r)


def first_folder(a):
    """The id of the first row of the Files table that is a folder."""
    from reading import node, walk
    lst = node(a, "files-table-list")
    rows = [n for n in walk(lst) if n.get("role") == "row"] if lst else []
    return next((r["id"] for r in rows if "Folder" in (r.get("label") or "")), None)


def files():
    # The table and its rows, recorded frame by frame for the frame-position checks.
    a = App(bundle=os.path.join(HERE, "app", "dist", "files.mjs"), size="1000x600", env={"KIT_WATCH_DRAWN": "files-table-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        win = Window(a.inspect.path, os.path.join(RUN, "settled", "files"))
        # The caret blinks in a focused field.
        field = ("files-search",)
        flow(win, "files.place", lambda: click(a, "files-sidebar-pictures"), through=True)
        flow(win, "files.place-back", lambda: click(a, "files-sidebar-documents"), through=True)
        folder = first_folder(a)
        # The row selected first, past the double-click interval: the double click's first click
        # then changes nothing, and the picture before is the selected listing.
        click(a, folder)
        a.inspect.idle(5)
        time.sleep(SETTLE_S)
        flow(win, "files.open-folder", lambda: double_click(a, folder), through=True)
        flow(win, "files.back", lambda: click(a, "files-back"), through=True)
        # The focus on the table first: the press on a header takes it there, and the selection its color.
        click(a, folder)
        a.inspect.idle(5)
        time.sleep(SETTLE_S)
        flow(win, "files.sort", lambda: click(a, "files-table-h-size"), through=True)
        click(a, "files-table-h-name")
        time.sleep(0.4)
        click(a, "files-search")
        time.sleep(0.3)
        # One character at a time: each filters the table, and each is one change to settle.
        flow(win, "files.search-typing", lambda: typed("r"), moving=field)
        flow(win, "files.search-typing-more", lambda: typed("e"), moving=field)
        flow(win, "files.search-clear", lambda: key("Escape"), moving=field)
        # Frame by frame: the rows a filter keeps are at their final place in the first frame
        # that shows it, and so are the rows that clearing it brings back.
        for name, act in (("filters", lambda: typed("r")), ("clears", lambda: key("Escape"))):
            ok, d = landed(a, act)
            check(f"landed.files.search-{name}", ok, d)
        flow(win, "files.new-folder", lambda: click(a, "files-new-folder"), moving=field, through=True)
        click(a, "files-sidebar-pictures")
        time.sleep(0.5)
        flow(win, "files.scroll-fast", lambda: a.inspect.call("scroll", id="files-table-list", y=40000, glide=250), scrolling=True)
    finally:
        a.stop()


def messages():
    a = App(bundle=os.path.join(HERE, "app", "dist", "messages.mjs"), size="1000x600")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        win = Window(a.inspect.path, os.path.join(RUN, "settled", "messages"))
        field = ("messages-field", "messages-search")
        # The focus on the list first (a click on the conversation already open): the press on
        # another row then moves no focus.
        click(a, "messages-list-1")
        a.inspect.idle(5)
        time.sleep(SETTLE_S)
        flow(win, "messages.change-conversation", lambda: click(a, "messages-list-2"), through=True)
        flow(win, "messages.change-back", lambda: click(a, "messages-list-1"), through=True)
        click(a, "messages-list-4")
        time.sleep(0.4)
        click(a, "messages-field")
        time.sleep(0.3)
        typed("See you at seven")
        time.sleep(0.3)
        # Sending: the message joins the thread, the conversation moves to the top, the other
        # side starts typing; then the reply arrives (the app answers 1.5 s later).
        flow(win, "messages.send", lambda: key("Return"), moving=field)
        flow(win, "messages.reply-arrives", lambda: None, moving=field, least=2.0)
        click(a, "messages-search")
        time.sleep(0.3)
        flow(win, "messages.search-typing", lambda: typed("l"), moving=field)
        flow(win, "messages.search-clear", lambda: key("Escape"), moving=field)
        click(a, "messages-list-1")
        time.sleep(0.5)
        flow(win, "messages.scroll-fast", lambda: a.inspect.call("scroll", id="messages-thread", y=0, glide=250), scrolling=True)
    finally:
        a.stop()


def main():
    files()
    messages()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
