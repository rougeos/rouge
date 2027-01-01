"""Developer Mode, adding environments, folders, outside changes, rename and remove."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

p = start(D)  # noqa: F821
U = "/home/g38/user"
S = {}
LOOK = (f"ls -1A {U}; echo --; cat {U}/Alpha/alpha.txt {U}/Alpha/deep/deep.txt; echo --; "
        f"for f in Gamma/gamma.txt Beta/beta.txt Beside/secret.txt secret-at-home.txt Projects/projects.txt; do "
        f"if [ -e {U}/$f ]; then echo SEEN $f; else echo no $f; fi; done")


def seen(out, rel):
    return f"SEEN {rel}" in out


def a1():
    p.open_settings()
    p.developer_mode_on()
    mine = p.find("Developer") + p.find("Terminal")
    verdict("1 Developer Mode turned on in Settings; Environments appears", p.node("settings-area-environments"), says=mine)
    p.area("environments")
    p.wait_node(ENVS + "-new")
    time.sleep(3)
    p.ui()
    p.shot("list-first")
    say("environments page:", p.texts())
    envs = p.envs()
    say("rouge-env list:", envs)
    verdict("1 the first environment Development is listed, with Projects", "Development" in envs and envs["Development"]["folders"] == [f"{U}/Projects"]
            and p.find("Development"), record=envs.get("Development"))


def a2():
    p.press(ENVS + "-new")
    p.wait_node(ENVS + "-edit-image")
    p.press(ENVS + "-edit-image")
    say("image menu nodes:", [n[:3] for n in p.nodes() if "option" in n[1] or "menu" in n[1]])
    p.shot("image-menu")
    p.d.key("esc")
    time.sleep(1)
    p.ui()
    if p.node(ENVS + "-edit-name"):
        p.d.key("esc")
        time.sleep(1)
    default = p.add_environment_image("Work", ["Alpha", "Gamma"])
    envs = p.envs()
    w = envs.get("Work", {})
    S["work"] = w
    verdict("1 the Add dialog starts with Projects", any("Projects" in (l or "") for _, l in default), rows=default)
    verdict("1 Work was made with the two folders chosen in the system's dialog, Projects removed",
            sorted(w.get("folders", [])) == [f"{U}/Alpha", f"{U}/Gamma"], record=w)
    verdict("1 Work was made from the image chosen, not the default one", w.get("image") != envs["Development"]["image"],
            chosen=S.get("image"), got=w.get("image"), default=envs["Development"]["image"])
    say("page after Add:", p.texts())
    p.shot("work-page")


def a3():
    w = S["work"]
    out = p.in_env(w["id"], "head -2 /etc/os-release; " + LOOK)
    say("inside Work:", out)
    home = out.split("--")[0].split()
    verdict("1 the chosen folders are in the environment", "alpha-file" in out and "deep-file" in out and seen(out, "Gamma/gamma.txt"), out=out)
    verdict("1 and nothing beside them", not any(seen(out, f) for f in ("Beta/beta.txt", "Beside/secret.txt", "secret-at-home.txt", "Projects/projects.txt"))
            and "Alpha" in out and "secret-at-home.txt\nBeside" not in out, listing=out.split("cat")[0][:500])
    p.in_env(w["id"], f"echo from-inside > {U}/Alpha/from-inside.txt")
    verdict("1 a file written inside is the person's file", "from-inside" in p.sh("cat Alpha/from-inside.txt && stat -c %U Alpha/from-inside.txt"))


def beat(eid):
    p.sh(f"systemd-run --user --quiet --collect --unit=i38-beat {RE} run {eid} -- sh -c 'while :; do date +%s > {U}/Alpha/beat; sleep 1; done'")
    time.sleep(6)


def beating():
    a = p.sh("cat Alpha/beat; sleep 3; cat Alpha/beat", check=False).split()
    return len(a) == 2 and a[0] != a[1]


def a4():
    w = S["work"]
    beat(w["id"])
    say("a program runs in Work:", beating(), p.envs()["Work"])
    p.open_environment(w["id"])
    say("detail while running:", p.texts())
    p.add_folder(ENVS + "-folders-add", "Beta")
    time.sleep(2)
    p.ui()
    for tid, label in p.remove_buttons(ENVS + "-folders"):
        if "Gamma" in (label or ""):
            p.press(tid)
    time.sleep(4)
    p.ui()
    p.shot("work-changed")
    text = p.texts()
    say("page after the change:", text)
    rec = p.envs()["Work"]
    verdict("4 the record has the new folders", sorted(rec["folders"]) == [f"{U}/Alpha", f"{U}/Beta"], record=rec)
    note = p.find("Restart this environment")
    verdict("4 a running environment says it has to be restarted", note, note=note)
    out = p.in_env(w["id"], LOOK)
    verdict("4 until restarted it keeps the folders it had", seen(out, "Gamma/gamma.txt") and not seen(out, "Beta/beta.txt"), out=out)
    verdict("4 what ran in it goes on", beating())
    say("controls on the page (is there any to restart?):", [(n[0], n[1], n[2]) for n in p.nodes() if "button" in n[1]])

    p.press("settings-area-general")
    p.press("settings-area-environments")
    p.open_environment(w["id"])
    p.shot("work-after-other-area")
    verdict("4 after looking at another area the restart note is still there", p.find("Restart this environment"),
            note=p.find("Restart this environment"), still_old=not seen(p.in_env(w["id"], LOOK), "Beta/beta.txt"))
    # Settings has no such control: the computer's own command ends it.
    say("stop:", p.sh(f"{RE} stop {w['id']} 2>&1", check=False))
    time.sleep(6)
    p.ui()
    verdict("4 after a stop what ran in it has ended", not beating())
    say("page after the stop:", p.texts())
    out = p.in_env(w["id"], LOOK)
    verdict("4 started again it has the new folders and not the removed one", seen(out, "Beta/beta.txt") and not seen(out, "Gamma/gamma.txt") and "alpha-file" in out, out=out)
    verdict("4 the removed folder's file is untouched", p.sh("cat Gamma/gamma.txt").strip() == "gamma-file")


def a5():
    w = S["work"]
    p.open_environment(w["id"])
    p.sh(f"{RE} rename {w['id']} Renamed-outside")
    time.sleep(5)
    p.ui()
    verdict("6 a rename from outside shows on the open page", p.find("Renamed-outside"), title=p.texts()[:12])
    p.sh(f"{RE} folders {w['id']} --folder {U}/Alpha --folder {U}/Gamma")
    time.sleep(5)
    p.ui()
    p.shot("outside-folders")
    rows = [l for _, l in p.remove_buttons(ENVS + "-folders")]
    verdict("6 folders changed from outside show on the open page", any("Gamma" in (r or "") for r in rows) and not any("Beta" in (r or "") for r in rows), rows=rows)
    p.press("settings-back")
    p.sh(f"{RE} create --name Made-outside --folder {U}/Beta")
    time.sleep(5)
    p.ui()
    verdict("6 an environment made outside appears in the open list", p.find("Made-outside"), texts=p.texts())
    o = p.envs()["Made-outside"]
    p.open_environment(o["id"])
    p.sh(f"{RE} remove {o['id']}")
    time.sleep(5)
    p.ui()
    p.shot("removed-outside")
    say("page of a removed environment:", p.texts())
    verdict("6 an environment removed outside says it is gone, or the list shows", not p.find("Made-outside") or p.find("no longer available"), texts=p.texts())
    if p.node("settings-back"):
        p.press("settings-back")
    p.ui()
    verdict("6 and it is gone from the list", not p.find("Made-outside"))


def a6():
    p.ui()
    envs = p.envs()
    w = next(e for e in envs.values() if e["id"] == S["work"]["id"])
    before = p.hashes("Alpha", "Beta", "Gamma", "Beside", "Projects")
    p.open_environment(w["id"])
    p.press(ENVS + "-rename")
    p.wait_node(ENVS + "-edit-name")
    say("rename dialog:", p.texts())
    p.type("Development")
    time.sleep(1)
    p.ui()
    p.shot("rename-taken")
    verdict("5 a taken name is refused with a sentence", p.find("already has this name"), texts=p.find("already"))
    p.d.key("ctrl+a")
    p.type("Renamed")
    time.sleep(0.5)
    p.press(ENVS + "-edit-confirm")
    time.sleep(3)
    p.ui()
    p.shot("renamed")
    verdict("5 renamed in Settings", "Renamed" in p.envs() and p.find("Renamed"), names=list(p.envs()))
    say("detail:", p.texts())
    verdict("5 files after the rename are the same (sha256, inode, mode)", p.hashes("Alpha", "Beta", "Gamma", "Beside", "Projects") == before, files=len(before))
    p.in_env(w["id"], "true")
    p.press("settings-back")
    say("list:", p.texts())
    p.shot("list-two")
    say("Settings offers no Remove:", [t for t in p.texts() if "emove" in t or "elete" in t])
    say("remove:", p.sh(f"{RE} remove {w['id']} 2>&1", check=False))
    time.sleep(6)
    p.ui()
    after = p.hashes("Alpha", "Beta", "Gamma", "Beside", "Projects")
    lost = {k: (v, after.get(k)) for k, v in before.items() if after.get(k) != v}
    verdict("5 after removing it (by command) every file in its folders is untouched", not lost and len(before) >= 6, lost=lost, files=len(before))
    verdict("6 the removal shows in the open list", not p.find("Renamed"), texts=p.texts())


def a7():
    d = p.envs()["Development"]
    p.in_env(d["id"], "true", timeout=600)
    before = p.hashes("Alpha", "Projects")
    p.area("account")
    p.press("settings-developer-mode")
    p.wait_node("settings-developer-stop-confirm")
    p.shot("turn-off")
    say("turn off dialog:", [t for t in p.texts() if len(t) > 25])
    p.press("settings-developer-stop-confirm")
    time.sleep(10)
    p.ui()
    say("after off:", p.texts())
    verdict("7 off: Environments leaves the sidebar", not p.node("settings-area-environments"))
    out = p.sh(f"{RE} list; pgrep -af 'rouge-env [e]ngine|[c]onmon' || echo no engine", check=False)
    verdict("7 off: the running environment stopped and the files are the same", "no engine" in out and p.hashes("Alpha", "Projects") == before, out=out)


p.add_environment_image = None


def add_environment_image(name, folders):
    p.press(ENVS + "-new")
    p.wait_node(ENVS + "-edit-name")
    say("add dialog:", p.texts())
    p.shot("add-dialog")
    default = p.remove_buttons(ENVS + "-draft")
    p.press(ENVS + "-edit-image")
    options = [n for n in p.nodes() if ("option" in n[1] or n[1].startswith("menuitem")) and n[2]]
    say("image options:", [(n[1], n[2], n[4]) for n in options])
    other = next(n for n in options if not set(n[4] or []) & {"selected", "checked"})
    S["image"] = other[2]
    p.d.click(*p.point(p.window("com.rougeos.Settings"), other))
    time.sleep(1)
    p.ui()
    p.press(ENVS + "-edit-name")
    p.type(name)
    for folder in folders:
        p.add_folder(ENVS + "-draft-add", folder)
    for tid, label in p.remove_buttons(ENVS + "-draft"):
        if "Projects" in (label or ""):
            p.press(tid)
    say("add dialog before Add:", p.texts())
    p.shot("add-dialog-filled")
    p.press(ENVS + "-edit-confirm")
    p.until("the dialog closed", lambda u: not p.node(ENVS + "-edit-name"), 40)
    time.sleep(3)
    p.ui()
    return default


p.add_environment_image = add_environment_image

part(p, "a1 Developer Mode", a1)
part(p, "a2 add with image and folders", a2)
part(p, "a3 inside", a3)
part(p, "a4 folders while running", a4)
part(p, "a5 changes from outside", a5)
part(p, "a6 rename and remove", a6)
part(p, "a7 Developer Mode off", a7)
summary()
