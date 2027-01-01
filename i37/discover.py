"""First look: what the desktop and Files show, for writing the steps."""
import json
import time

d = D  # noqa: F821


def dump(step):
    u = d.ui()
    d.shot(step)
    print(f"==== {step}")
    print("windows", json.dumps(u["windows"]))
    print("rows", json.dumps(u["rows"]), "errors", u["errors"], "usable", u["usable"])
    for n in u["shell"] or []:
        if n[0] or n[2]:
            print("S", json.dumps(n))
    for k, nodes in u["files"].items():
        for n in nodes:
            if n[0] or n[2]:
                print("F", k, json.dumps(n))
    return u


def find(u, nid):
    for n in u["shell"] or []:
        if n[0] == nid:
            return n


print(d.call("setup", timeout=400))
print(d.call("facts"), d.call("mounts"), json.dumps(d.disk()["trash"]))
d.sh("cd Documents && printf 'alpha contents\\n' > alpha.txt && printf 'beta contents, longer\\n' > beta.txt && mkdir -p Folder && echo child > Folder/child.txt")
time.sleep(8)
u = dump("desktop")
n = find(u, "dock-com.rougeos.Files")
x, y, w, h = n[3]
top = u["usable"][1] + u["usable"][3] - 28
d.click(x + w / 2, top + y + w / 2)
time.sleep(6)
u = dump("files-home")
