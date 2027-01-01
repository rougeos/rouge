"""T2985 on image 40: Files opens on Files, its places, the dock, an app's Open and Save, what is outside."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'got\\n' > Downloads/got.txt; printf 'p\\n' > Projects/plan.txt; printf 'top\\n' > top.txt")
HOMEDIR = "/home/g38"


def show(step):
    u = p.ui()
    w = p.front(u)
    d.shot(step)
    return w


def listing(w):
    return [row_name(n) for n in w["nodes"] if row_name(n) and row_name(n) != "header"]


def menus():
    got = {}
    for t in bar(p.ui()):
        got[t], _ = p.menu(t, "", press=False)
    return got


def places():
    p.open_files()
    w = show("files-first")
    side = [[n[0], n[2], n[1]] for n in w["nodes"] if (n[0] or "").startswith("files-sidebar") and n[2]]
    said = words(w["nodes"])
    verdict("Files opens on Files", w["title"] == "Files" and {"Documents", "Downloads", "Projects", "top.txt"} <= set(listing(w)),
            title=w["title"], rows=listing(w), sidebar=side, words=said[:20])
    print("menus", menus(), flush=True)
    d.key("ctrl+up")
    time.sleep(1.5)
    w = show("files-up-at-top")
    verdict("Enclosing Folder at the top of Files stays there", w["title"] == "Files", title=w["title"], rows=listing(w))
    for place, want in (("Documents", "keep.txt"), ("Downloads", "got.txt"), ("Projects", "plan.txt")):
        row = next((n for n in w["nodes"] if (n[0] or "").startswith("files-sidebar-") and n[2] == place), None)
        if not row:
            verdict(f"the sidebar has {place}", False, sidebar=side)
            continue
        p.press(w, row[0])
        time.sleep(1.5)
        before = d.disk()
        d.key("ctrl+shift+n")
        time.sleep(1.2)
        d.type("made")
        d.key("ret")
        time.sleep(2.5)
        w = show("sidebar-" + place)
        new = sorted(set(d.disk()["home"]) - set(before["home"]))
        verdict(f"sidebar {place} leads to ~/files/{place}", w["title"] == place and want in listing(w) and new == [f"{place}/made"],
                title=w["title"], rows=listing(w), new=new)
    back = next(n for n in w["nodes"] if (n[0] or "").startswith("files-sidebar-") and n[2] == "Files")
    p.press(w, back[0])
    time.sleep(1.5)
    verdict("sidebar Files returns to the top", p.win()["title"] == "Files", title=p.win()["title"])
    p.close_all()


def dock():
    p.close_all()
    p.tile()
    d.shot("dock-card")
    said = [str(n[2]) for n in p.ui()["shell"] if (n[0] or "").startswith(TILE) and n[2]]
    p.press_open_folder()
    p.until("Downloads window", lambda u: u["wins"] and p.row(p.front(u), "got.txt"), 40)
    w = show("dock-downloads")
    verdict("Downloads in the dock shows and opens ~/files/Downloads", w["title"] == "Downloads" and "got.txt" in listing(w),
            card=said, title=w["title"], rows=listing(w))
    p.close_all()


def top():
    print(d.sh("cd; pwd; ls -lan . files; for c in 'mkdir new' 'touch new' 'mv files other' 'rmdir trash' 'mv config x' 'cp files/top.txt .'; do $c >/dev/null 2>&1; echo \"$c -> $?\"; done; ls -A"), flush=True)
    after = d.call("mounts")["top"]
    verdict("nothing can be made, renamed or removed directly in Home", set(after) - {"."} <= {"files", "apps", "config", "trash"}, top=after)


def sentence(w):
    return [x for x in words(w["nodes"]) if any(k in x for k in ("couldn", "Couldn", "can’t", "Can’t", "permission", "doesn", "invalid", "read", "Read"))]


def inside():
    d.sh("ln -sfn ../config to-config; mkdir -p Locked; chmod 555 Locked")
    p.open_files()
    w = p.win()
    p.pick(w, "to-config", count=2)
    time.sleep(2.5)
    w = show("link-to-config")
    verdict("a link in Files that leads to ~/config is not followed", w["title"] == "Files", title=w["title"], said=sentence(w), rows=listing(w),
            windows=[x["app_id"] for x in p.u["windows"]], shell=shell_words(p.u))
    d.key("esc")
    time.sleep(0.8)
    p.pick(p.win(), "Locked", count=2)
    time.sleep(2)
    before = d.disk()
    d.key("ctrl+shift+n")
    time.sleep(1)
    d.type("no")
    d.key("ret")
    time.sleep(2.5)
    w = show("locked-folder")
    verdict("New Folder in a folder that may not be written says so and makes nothing", d.disk()["home"].keys() == before["home"].keys(),
            said=sentence(w), words=words(w["nodes"])[-12:])
    d.key("esc")
    time.sleep(0.5)
    d.key("esc")
    p.close_all()


OPEN = "const h=require('/usr/lib/rouge/kit/kit_node_host.node'); h.openFiles([Buffer.from(process.argv[1])],undefined,new h.OpenRequest(1)).then(a=>{console.log(JSON.stringify(a));process.exit(0)})"


def outside():
    """An app asks the system to open a folder outside ~/files."""
    for number, path in enumerate(("/home/g38/config", "/home/g38/apps", "/home/g38/trash", "/home/g38", "/etc"), 1):
        def run():
            p.close_all()
            out = d.sh(f"systemd-run --user --quiet --collect --pipe --wait --slice=app.slice --unit=app-org.example.opener@{number}.service node -e \"{OPEN}\" {path} 2>&1 | tail -3; true")
            time.sleep(4)
            u = p.ui()
            d.shot(f"outside-{number}")
            shown = [{"app": x["app_id"], "title": x["title"]} for x in u["windows"]]
            said = [sentence(w) for w in u["wins"]] + [shell_words(u)]
            print("outside", path, json.dumps({"answer": out.strip()[-300:], "windows": shown, "said": said}), flush=True)
            for w in u["wins"]:
                print("outside window rows", listing(w), words(w["nodes"])[-10:], flush=True)
            d.key("esc")
        part(p, f"outside {path}", run)


def dialogs():
    d.call("root", "mkdir -p /run/g53/out && chmod 755 /run/g53 && chmod 1777 /run/g53/out")
    guest = lambda *a: d.call("root", "python3 -I /run/g7/dialogs.py " + " ".join(__import__("shlex").quote(x) for x in a))["out"].strip()
    jobs = (("open", "OpenFile", {}), ("save", "SaveFile", {"current_name": "note.txt"}),
            ("savecfg", "SaveFile", {"current_name": "cfg.txt", "current_folder": "/home/g38/config"}),
            ("savehome", "SaveFile", {"current_name": "h.txt", "current_folder": "/home/g38"}),
            ("folder", "OpenFile", {"directory": True, "current_folder": "/home/g38/trash"}))
    for name, method, options in jobs:
        def run():
            p.close_all()
            asked = guest("ask", "g38", name, "host", json.dumps({"method": method, "token": name, "options": options}))
            time.sleep(5)
            u = p.ui()
            d.shot("dialog-" + name)
            shown = [{"app": x["app_id"], "title": x["title"], "dialog": x["dialog"]} for x in u["windows"]]
            print("dialog", name, asked, json.dumps(shown), flush=True)
            for wid, s in surfaces(u, "files").items():
                print("dialog tree", name, s["title"], json.dumps([[n[0], n[2], n[4]] for n in s["nodes"] if n[2]]), flush=True)
            if name == "open":
                d.key("down")
                time.sleep(0.5)
                d.key("ctrl+up")
                time.sleep(1)
                d.shot("dialog-open-up")
                for s in surfaces(p.ui(), "files").values():
                    print("dialog after up", json.dumps(words(s["nodes"])[:30]), flush=True)
                d.key("esc")
            else:
                d.key("ret")
            answer = guest("answer", "g38", name, "15")
            print("dialog answer", name, answer[-900:], flush=True)
            uris = json.loads(answer.splitlines()[-1]).get("uris", [])
            if name != "open":
                verdict(f"dialog {name}: what it gives is inside ~/files", all(x == "/home/g38/files" or x.startswith("/home/g38/files/") for x in uris), uris=uris)
            if any(x["app_id"] != "" for x in p.ui()["windows"]):
                d.key("esc")
        part(p, f"dialog {name}", run)


try:
    for name, fn in (("places", places), ("dock", dock), ("top", top), ("inside", inside), ("outside", outside), ("dialogs", dialogs)):
        part(p, name, fn)
finally:
    summary()
