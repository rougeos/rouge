"""What is seen when an app asks for a folder: ~/files/Documents and ~/trash, Files closed and open."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("printf 'k\\n' > Documents/keep.txt")
JS = "const h=require('/usr/lib/rouge/kit/kit_node_host.node'); h.openFiles([Buffer.from(process.argv[1])],undefined,new h.OpenRequest(1)).then(a=>{console.log(JSON.stringify(a));process.exit(0)})"
number = [0]


def ask_for(path, step):
    number[0] += 1
    out = d.sh(f"systemd-run --user --quiet --collect --pipe --wait --slice=app.slice --unit=app-org.example.opener@{number[0]}.service node -e \"{JS}\" {path} 2>&1 | tail -3; true")
    seen = []
    for wait in (4, 11, 20):
        time.sleep(wait)
        u = p.ui()
        seen.append([[w["app_id"], w["title"], w["focused"]] for w in u["windows"]])
    d.shot(step)
    log = d.call("root", "journalctl _UID=1000 --since -45s --no-pager -o cat | grep -i -E 'files|trash|refus|notInHome' | tail -8 | cut -c1-200; true")["out"]
    print(step, path, out.strip()[-200:], "windows at 4, 15, 35 s:", json.dumps(seen), "log:", log, flush=True)
    for w in p.u["wins"]:
        print(step, "rows", [row_name(n) for n in w["nodes"] if row_name(n)], [x for x in words(w["nodes"]) if "Couldn" in x or "permission" in x], flush=True)
    return seen[-1]


def run():
    p.close_all()
    got = ask_for("/home/g38/files/Documents", "documents-closed")
    verdict("a folder in Files asked for by an app opens a window on it", any(t == "Documents" for _, t, _ in got), windows=got)
    p.close_all()
    got = ask_for("/home/g38/trash", "trash-closed")
    verdict("asked for ~/trash, something is shown or it is refused", bool(got), windows=got)
    p.close_all()
    p.open_files()
    got = ask_for("/home/g38/trash", "trash-open")
    verdict("asked for ~/trash with Files open, Files keeps its one window", len(got) == 1, windows=got)
    p.close_all()
    p.open_files()
    verdict("Files opens afterwards", p.win()["title"] == "Files", title=p.win()["title"])


try:
    part(p, "outside", run)
finally:
    summary()
