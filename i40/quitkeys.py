"""T3061: Control-Q in each app of image 40, by real keys, one app at a time."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821


def ids():
    return [(w["app_id"], w["title"], w["focused"]) for w in p.ui()["windows"]]


def app(name):
    def run():
        known = {w["app_id"] for w in p.ui()["windows"]}
        d.key("meta_l+spc")
        time.sleep(1.5)
        d.type(name.lower())
        time.sleep(2)
        d.key("ret")
        end = time.monotonic() + 60
        while time.monotonic() < end and not [w for w in p.ui()["windows"] if w["app_id"] not in known]:
            time.sleep(1)
        time.sleep(8)
        new = sorted({w["app_id"] for w in p.u["windows"] if w["app_id"] not in known})
        d.shot("open-" + name.replace(" ", "-"))
        before = ids()
        if len(new) != 1 or not any(a == new[0] and f for a, _, f in before):
            print("app", name, "not in front", before, bar(p.u), flush=True)
            if not new:
                raise LookupError(name + " did not open")
        titles = bar(p.u)
        d.key("ctrl+q")
        time.sleep(10)
        after = ids()
        d.shot("after-" + name.replace(" ", "-"))
        gone = not [w for w in after if w[0] in new]
        verdict(f"{name}: Control-Q quits it", gone, app=new, bar=titles, before=before, after=after, words=shell_words(p.u))
        if not gone and titles:
            items, _ = p.menu(titles[0], "", press=False)
            print("menu", name, items, flush=True)
            p.menu(titles[0], "Quit " + titles[0])
            time.sleep(6)
            print("after menu quit", name, ids(), flush=True)
    part(p, name, run)


try:
    for name in ("Files", "Notes", "Settings", "Task Manager", "Software", "Terminal"):
        app(name)
finally:
    summary()
