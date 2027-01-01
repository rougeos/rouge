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


def gone_caller():
    t = ask("sandbox", "OpenFile")
    dialog()
    mark = t[:-1] + "[" + t[-1] + "]"
    procs = d.call("root", f"pgrep -u g38 -af '\"token\": \"{mark}\"' | cut -c1-90; true")["out"]
    print("caller processes", procs, flush=True)
    t0 = time.monotonic()
    d.call("root", f"pkill -KILL -u g38 -f '\"token\": \"{mark}\"'; true")
    gone = no_dialog(20)
    d.shot("caller-killed")
    verdict("missing caller (sandbox, its process ended): the dialog goes away by itself", gone, seconds=round(time.monotonic() - t0, 1))


def where_is(tag):
    u = p.ui()
    win = next(w for w in u["windows"] if w["app_id"] == APP and w["title"].startswith(("G53", "Save")))
    out = {"window": [win["x"], win["y"], win["width"], win["height"]], "screen": u["screen"]}
    for suffix in ("-cancel", "-save"):
        n = node(suffix)
        out[suffix[1:]] = n and [win["x"] + n[3][0], win["y"] + n[3][1], n[3][2], n[3][3]]
    d.shot(tag)
    print(tag, json.dumps(out), flush=True)
    return out


def inside(o, k):
    x, y, w, h = o[k]
    return 0 <= x and x + w <= 1280 and 0 <= y and y + h <= 800


def browse_overflow():
    for where in ("host", "sandbox", "host"):
        t = ask(where, "SaveFile", current_name="browse.txt")
        dialog()
        a = where_is(f"compact-{where}")
        tap(p, "-browse"); time.sleep(2.5)
        b = where_is(f"browsing-{where}")
        verdict(f"{where}: after Browse the Save and Cancel buttons are on the screen", inside(b, "save") and inside(b, "cancel"), compact=a, browsing=b)
        d.key("esc"); time.sleep(2)
        print("after escape", answer(t, 5), flush=True)
        no_dialog()


def link_save():
    t = ask("host", "SaveFile", folder="g53/links", current_name="draft.txt")
    dialog()
    tap(p, "-browse"); time.sleep(2)
    pick("twice", count=2); time.sleep(2.5)
    title, rows_ = here()
    tap(p, "-name"); time.sleep(0.8)
    d.shot("links-save-before")
    print("before save", title, rows_, name_field(), flush=True)
    d.key("ret"); time.sleep(3)
    d.shot("links-save-after")
    a = answer(t, 10)
    verdict("Save after a linked folder writes into the real folder", a.get("code") == 0 and a.get("uris") == [f"{FILES}/g53/give/draft.txt"], answer=a, words=dwords())


def replace_deep():
    d.sh(f"echo old > '{DEEP}/report.txt'")
    t = ask("host", "SaveFile", folder=DEEP, current_name="report.txt")
    dialog()
    d.shot("deep-compact")
    tap(p, "-save"); time.sleep(2.5)
    d.shot("deep-replace")
    dump(p, "deep replace", 90)
    print("replace words", json.dumps(dwords(), ensure_ascii=False), flush=True)
    d.key("esc"); time.sleep(1.5)
    a = answer(t, 3)
    old = d.sh(f"cat '{DEEP}/report.txt'")
    verdict("a deep suggested place with a file there asks first, and Escape keeps the old file", old.strip() == "old", answer=a, file=old)
    if dialogs_open():
        cancel()


for name, fn in (("caller", gone_caller), ("browse", browse_overflow), ("links", link_save), ("replace", replace_deep)):
    step(p, name, fn)
    for _ in range(3):
        try:
            if not dialogs_open():
                break
            d.key("esc"); time.sleep(2)
        except Exception:  # noqa: BLE001
            break
summary()
