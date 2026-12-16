#!/usr/bin/env python3
"""A quick look at one list (development aid for tests/bench/lists.py): starts the demo on a tab,
prints the list state, scrolls once by id, prints a short recording's summary."""
import json, os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, RUN, find  # noqa: E402
import lists  # noqa: E402

tab = sys.argv[1] if len(sys.argv) > 1 else "big"
mode = sys.argv[2] if len(sys.argv) > 2 else "sync"
env = {"KIT_LIST_TRACE": "1"}
if mode != "sync":
    env["KIT_ROWS_SYNC"] = "0"
a = App(tab=tab, size="800x600", env=env, db=os.path.join(RUN, "lists.db"))
lid = lists.LIST[tab]
try:
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    print("tree has list:", bool(find(a.tree(), lid)))
    print("state:", json.dumps(a.inspect.call("lists"))[:400])
    a.inspect.call("lists", record=True)
    time.sleep(0.2)
    a.inspect.call("scroll", id=lid, y=100000)
    time.sleep(1.0)
    a.inspect.call("scroll", id=lid, y=150000, glide=400)
    time.sleep(1.5)
    rec = a.inspect.call("lists", record=False)
    print("analysis:", json.dumps(lists.analyse(rec, lid))[:1500])
    print("state after:", json.dumps(a.inspect.call("lists"))[:400])
finally:
    a.stop()
    print(open(a.err_path).read()[-1500:])
