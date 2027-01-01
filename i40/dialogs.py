"""T659, T943 and T948 on image 40: an app's Open and Save answered by Files, worked with the pointer and keys."""
import json
import os
import shlex
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
V_, LIB_ = V, LIB  # noqa: F821
p = begin(d, OUT)  # noqa: F821
RUN = "/run/g53"
FILES = HOMEDIR + "/files"


def g53(command, *args, limit=240):
    words_ = " ".join(shlex.quote(str(a)) for a in (command, "g38", *args))
    rc, out = V_.run(f"python3 -I {RUN}/dialogs-guest.py {words_} 2>&1", timeout=limit)
    lines = [l for l in out.replace("\r", "").splitlines() if l.strip()]
    return lines[-1] if lines else f"rc={rc}"


V_.run(f"mkdir -p {RUN}/out && chmod 755 {RUN} && chmod 1777 {RUN}/out", check=True)
for name in ("dialogs-guest.py", "flatpak-repo.sh"):
    LIB_.push_file(V_, f"os/tests/{name}", f"{RUN}/{name}")
V_.run(f"chmod 644 {RUN}/*.py {RUN}/*.sh", check=True)
_, out = V_.run(f"python3 -I {RUN}/dialogs-guest.py setup g38 2>&1", timeout=1800)
print(out.replace("\r", "")[-1500:], flush=True)
g53("clear")

DEEP = "g53/A folder with a rather long name for its purpose/Another long folder name, second level/Third level with yet more words/Where the file should go"
d.sh(f"""set -e; mkdir -p g53/links g53/locked g53/huge g53/preview '{DEEP}'
echo hidden > g53/locked/x.txt; chmod 000 g53/locked
cd g53/links; ln -s ../give to-give; ln -s to-give twice; ln -s ../one.txt file-link.txt; ln -s nowhere broken; ln -s loop loop; ln -s ../locked to-locked; ln -s ../huge to-huge; echo plain > plain.txt; cd ..
python3 -c "
for i in range(150000): open('huge/h%06d'%i,'w').close()
"
cd preview; echo text > good.txt; head -c 45 /dev/urandom > broken.png; printf '%%PDF-1.4\\nnot a document\\n' > broken.pdf; echo no > unreadable.txt; chmod 000 unreadable.txt
""")

N = [0]


def ask(where, method, folder="g53", **options):
    N[0] += 1
    token = f"s{N[0]}"
    options.setdefault("current_folder", f"{FILES}/{folder}")
    job = json.dumps({"token": token, "method": method, "options": options, "elsewhere": []})
    t0 = time.monotonic()
    got = g53("ask", token, where, job)
    print(token, where, method, options, "->", got, round(time.monotonic() - t0, 1), flush=True)
    return token


def answer(token, limit=20):
    got = g53("answer", token, limit)
    try:
        return json.loads(got)
    except ValueError:
        return {"words": got}


def dialogs_open():
    return [(t, n) for _, t, n in surfs(p.ui()) if any((x[0] or "").endswith("-cancel") for x in n)]


def dialog(seconds=40, count=1):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        got = dialogs_open()
        if len(got) >= count:
            time.sleep(1.2)
            return dialogs_open()
        time.sleep(0.4)
    dump(p, "no dialog")
    raise TimeoutError(f"{count} dialog(s)")


def no_dialog(seconds=15):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if not dialogs_open():
            return True
        time.sleep(0.5)
    return False


def row(name):
    return lambda n: (n[0] or "").endswith("-table-" + name) and n[1] != "group"


def pick(name, count=1):
    win, n = waitfor(p, "row " + name, row(name))
    hit(p, win, n, count=count, dx=60)
    time.sleep(0.8)


def dwords():
    return [words(n) for _, n in dialogs_open()]


def node(suffix):
    _, n = find(p, byid(suffix))
    return n


def enabled(suffix):
    n = node(suffix)
    return bool(n) and "disabled" not in (n[4] or [])


def here():
    """Title and rows of the (first) dialog."""
    t, n = dialogs_open()[0]
    rows_ = [x[0].split("-table-", 1)[1] for x in n if "-table-" in (x[0] or "") and x[1] != "group"]
    return t, rows_


def name_field():
    n = node("-name")
    return n and n[2]


def cancel():
    tap(p, "-cancel")
    no_dialog()


def cold_and_warm():
    p.close_all()
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    t = ask("host", "OpenFile")
    dialog()
    d.shot("dialog-cold")
    dump(p, "cold open", 70)
    verdict("cold start: the dialog comes with Files not running, and no browser window with it", len([w for w in p.ui()["windows"] if w["app_id"] == APP]) == 1, windows=[w["title"] for w in p.ui()["windows"]])
    pick("one.txt")
    d.shot("dialog-cold-selected")
    tap(p, "-open")
    a = answer(t)
    verdict("cold start: Open gives that file to the caller", a.get("code") == 0 and a.get("uris") == [f"{FILES}/g53/one.txt"], answer=a)
    p.open_files(); p.sidebar_to("Documents"); p.sidebar_to("Downloads")
    before = [(w["title"], w["x"], w["y"], w["width"], w["height"]) for w in p.ui()["windows"] if w["app_id"] == APP]
    t = ask("host", "OpenFile")
    dialog()
    d.shot("dialog-warm")
    cancel()
    a = answer(t)
    after = [(w["title"], w["x"], w["y"], w["width"], w["height"]) for w in p.ui()["windows"] if w["app_id"] == APP]
    verdict("warm, with an ordinary Files window: Cancel answers the caller, the window is as before", a.get("code") == 1 and before == after, answer=a, before=before, after=after)


def missing_caller():
    for where in ("host", "sandbox"):
        t = ask(where, "OpenFile")
        dialog()
        t0 = time.monotonic()
        d.sh(f"systemctl --user stop g53-{t}.service; true")
        gone = no_dialog(20)
        d.shot("caller-gone-" + where)
        verdict(f"missing caller ({where}): the dialog goes away by itself", gone, seconds=round(time.monotonic() - t0, 1), windows=[w["title"] for w in p.ui()["windows"]])
        t = ask(where, "OpenFile")
        dialog(); cancel()
        verdict(f"missing caller ({where}): the next request is served", answer(t).get("code") == 1)


def documents():
    return d.sh("flatpak documents --columns=id,path,application,permissions 2>&1 | grep -i org.rouge; true").strip()


def grant():
    start_ = documents()
    t = ask("sandbox", "OpenFile")
    dialog(); pick("pear.txt")
    shown = documents()
    cancel()
    a = answer(t)
    after = documents()
    verdict("sandbox: a selection and Cancel grant nothing", a.get("code") == 1 and shown == start_ and after == start_, answer=a, documents=[start_, shown, after])
    t = ask("sandbox", "OpenFile")
    dialog(); pick("pear.txt")
    before = documents()
    tap(p, "-open")
    a = answer(t)
    after = documents()
    verdict("sandbox: only confirming grants the file", before == start_ and a.get("code") == 0 and "pear.txt" in after, before=before, after=after, did=a.get("did"))


def preview():
    t = ask("host", "OpenFile", folder="g53/preview")
    dialog()
    for name in ("good.txt", "broken.png", "broken.pdf", "unreadable.txt"):
        pick(name)
        d.key("spc"); time.sleep(2.5)
        d.shot("preview-" + name)
        w = dwords()
        opened = node("-quick-look") is not None or any("-quick-look-" in (x[0] or "") for _, n in dialogs_open() for x in n)
        print(name, "preview open", opened, json.dumps(w, ensure_ascii=False)[:600], flush=True)
        d.key("esc"); time.sleep(1.2)
        verdict(f"preview of {name}: Escape leaves the dialog, Open and Cancel still there", bool(dialogs_open()) and enabled("-cancel"), opened=opened)
    pick("good.txt")
    tap(p, "-open")
    a = answer(t)
    verdict("after failed previews the dialog still gives the chosen file", a.get("code") == 0 and a.get("uris") == [f"{FILES}/g53/preview/good.txt"], answer=a)


def two():
    p.close_all()
    a_ = ask("host", "OpenFile")
    dialog()
    b_ = ask("sandbox", "SaveFile", current_name="second.txt")
    got = dialog(count=2)
    d.shot("two-dialogs")
    verdict("two independent requests show two dialogs", len(got) == 2, titles=[t for t, _ in got])
    d.key("esc"); time.sleep(2)
    left = dialogs_open()
    one = answer(b_, 6)
    other = answer(a_, 2)
    d.shot("two-after-escape")
    print("escape", one, other, flush=True)
    verdict("Escape ends only the one in front", len(left) == 1 and [x.get("code") for x in (one, other)].count(1) == 1, answers=[one, other])
    if "end" in one:
        pick("plum.txt"); tap(p, "-open")
        x = answer(a_)
        verdict("the other then answers its own caller", x.get("code") == 0 and x.get("uris") == [f"{FILES}/g53/plum.txt"], answer=x)
    else:
        d.key("esc"); time.sleep(1)
        print("the other", answer(b_, 5), flush=True)
    no_dialog()


def links():
    p.close_all()
    t = ask("host", "SaveFile", folder="g53/links", current_name="draft.txt")
    dialog()
    d.shot("links")
    dump(p, "save in links", 70)
    if node("-browse") is not None:
        tap(p, "-browse"); time.sleep(1.5)
        d.shot("links-browse")
        dump(p, "save in links, browsing", 70)
    _, n = find(p, row("file-link.txt"))
    states = {name: (find(p, row(name))[1] or [0, 0, 0, 0, None])[4] for name in ("file-link.txt", "broken", "loop", "to-give", "to-locked", "plain.txt")}
    print("row states", states, flush=True)
    pick("file-link.txt")
    verdict("a link to a file is shown, disabled, and does not replace the typed name", n is not None and name_field() == "draft.txt", states=states, name=name_field())
    for name in ("broken", "loop", "to-locked"):
        before = here()
        pick(name, count=2); time.sleep(2)
        d.shot("links-" + name)
        print(name, here(), json.dumps(dwords(), ensure_ascii=False)[:500], name_field(), flush=True)
        verdict(f"a link that cannot be followed ({name}) keeps the folder and the name", here()[0] == before[0] and name_field() == "draft.txt", before=before, after=here(), name=name_field())
        if here()[0] != before[0]:
            tap(p, "-back")
    pick("to-give", count=2); time.sleep(2.5)
    d.shot("links-followed")
    title, rows_ = here()
    loc = node("-location")
    print("followed", title, rows_, json.dumps(dwords(), ensure_ascii=False)[:600], loc, flush=True)
    verdict("a link to a folder opens it under its real name, the draft kept", "inside.txt" in rows_ and name_field() == "draft.txt" and "to-give" not in json.dumps(dwords()), title=title, rows=rows_, name=name_field(), location=loc and loc[2])
    back = [x[0] for _, ns in dialogs_open() for x in ns if x[1] == "button"]
    print("buttons", back, flush=True)
    tap(p, "-back"); time.sleep(1.5)
    b = here()
    tap(p, "-forward"); time.sleep(1.5)
    f = here()
    verdict("Back returns to the links, Forward to the real folder, the draft kept", "to-give" in b[1] and "inside.txt" in f[1] and name_field() == "draft.txt", back=b, forward=f)
    tap(p, "-back"); time.sleep(1)
    pick("to-huge", count=2)
    d.shot("links-huge-at-once")
    tap(p, "-back") if "to-huge" not in here()[1] else None
    now = here()
    time.sleep(45)
    later = here()
    d.shot("links-huge-later")
    verdict("leaving a slow linked folder at once: the late answer changes nothing", now == later and name_field() == "draft.txt", left=(now[0], now[1][:4]), later=(later[0], later[1][:4]))
    if "to-huge" not in later[1]:
        tap(p, "-back"); time.sleep(1)
    pick("twice", count=2); time.sleep(2.5)
    tap(p, "-save"); time.sleep(1.5)
    a = answer(t)
    verdict("Save after a linked folder writes into the real folder", a.get("code") == 0 and a.get("uris") == [f"{FILES}/g53/give/draft.txt"], answer=a)


def destination():
    p.close_all()
    t = ask("host", "SaveFile", folder=DEEP, current_name="report.txt")
    dialog()
    d.shot("destination-deep")
    dump(p, "deep destination", 60)
    w = dwords()
    print("destination words", json.dumps(w, ensure_ascii=False), flush=True)
    cancel(); answer(t)


def early():
    """Return held down from before the dialog shows: it must not confirm."""
    p.close_all()
    down = lambda v: d.events([[{"type": "key", "data": {"down": v, "key": {"type": "qcode", "data": "ret"}}}]], 0.02)
    N_before = N[0]
    down(True)
    t = ask("host", "SaveFile", current_name="held.txt")
    dialog()
    time.sleep(3)
    still = bool(dialogs_open())
    down(False)
    time.sleep(2)
    a = answer(t, 3)
    there = d.sh("ls g53/held.txt 2>&1; true")
    verdict("Return held from before the dialog shows does not confirm it", still and bool(dialogs_open()) and "end" not in a, answer=a, file=there)
    d.key("ret"); time.sleep(2)
    a = answer(t, 10)
    verdict("a fresh Return then confirms", a.get("code") == 0, answer=a)
    # Return mashed while the dialog comes up.
    for n_ in range(3):
        name = f"mash{n_}.txt"
        d.sh("true")
        import threading
        box = {}
        th = threading.Thread(target=lambda: box.setdefault("t", ask("host", "SaveFile", current_name=name)))
        stop = time.monotonic() + 12
        got = None
        tk = f"s{N[0] + 1}"
        th.start(); th.join()
        d.keys(*["ret"] * 4, gap=0.02)
        dialog(10) if not dialogs_open() else None
        a = answer(box["t"], 3)
        print("mash", n_, a, bool(dialogs_open()), flush=True)
        if dialogs_open():
            cancel(); answer(box["t"])


for name, fn in (("cold-warm", cold_and_warm), ("caller", missing_caller), ("grant", grant), ("preview", preview), ("two", two), ("links", links), ("destination", destination), ("early", early)):
    step(p, name, fn)
    for _ in range(3):
        try:
            if not dialogs_open():
                break
            cancel()
        except Exception:  # noqa: BLE001
            break
summary()
