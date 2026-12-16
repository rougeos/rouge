#!/usr/bin/env python3
"""Snapshots of the React list and the template list at the same offsets, for comparing them by
eye (development aid; written to tests/results/lists-*.png)."""
import os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, RESULTS, RUN, find  # noqa: E402

for tab, lid in (("big", "big-list"), ("template", "big-list-template")):
    a = App(tab=tab, size="800x600", db=os.path.join(RUN, "lists.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.probe({"op": "appearance", "dark": False})
        time.sleep(1.5)
        a.inspect.snapshot(os.path.join(RESULTS, f"lists-{tab}-top.png"))
        a.inspect.call("scroll", id=lid, y=140000)
        time.sleep(1.0)
        a.inspect.snapshot(os.path.join(RESULTS, f"lists-{tab}-5000.png"))
        row = find(a.tree(), "item-5003")
        print(tab, "item-5003:", row and {k: row.get(k) for k in ("role", "label", "bounds")})
        a.action("item-5003")
        time.sleep(0.6)
        a.inspect.snapshot(os.path.join(RESULTS, f"lists-{tab}-pressed.png"))
    finally:
        a.stop()
