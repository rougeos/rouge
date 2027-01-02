"""Driving a file dialog that a test entry opens one after another (T3071, T3241): the entry writes
what it asked and was answered, one line of JSON each, to `events` in the check's folder."""
import json
import time
from pathlib import Path

from driving import click, key, wait_for
from kitapp import find
from reading import focused


def events(root):
    path = Path(root) / "events"
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def browse(app, root, turn):
    """The dialog of this turn, compact, opened out with Browse: the keyboard is on the list."""
    wait_for(lambda: {"asked": turn} in events(root), tries=20)
    wait_for(lambda: find(app.tree(), "file-dialog-browse"), tries=20)
    app.inspect.idle(5)
    click(app, "file-dialog-browse")
    wait_for(lambda: focused(app) == ["file-dialog-table"], tries=20)
    app.inspect.idle(5)
    # A press that confirms is refused in a window's first half second on the screen.
    time.sleep(0.8)


def press(app, name):
    key(name)
    app.inspect.idle(5)


def closed(root, turn):
    wait_for(lambda: len([e for e in events(root) if "result" in e]) > turn, tries=20)
    return len([e for e in events(root) if "result" in e]) > turn
