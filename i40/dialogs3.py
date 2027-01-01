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


def geo(tag):
    u = p.ui()
    win = next(w for w in u["windows"] if w["app_id"] == APP and w["title"].startswith(("G53", "Save", "Open", "Choose")))
    out = [win["x"], win["y"], win["width"], win["height"]]
    d.shot(tag)
    print(tag, out, flush=True)
    return out


def drag(x, y, dx, dy):
    b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
    d.events([d.pointer(x, y)], 0.4)
    d.events([b(True)], 0.3)
    for i in range(1, 9):
        d.events([d.pointer(x + dx * i / 8, y + dy * i / 8)], 0.06)
    d.events([b(False)], 0.5)
    time.sleep(2)


def keyboard():
    t = ask("host", "SaveFile", current_name="keys.txt")
    dialog()
    tap(p, "-browse"); time.sleep(2.5)
    geo("keys-browsing")
    d.key("ret"); time.sleep(3)
    a = answer(t, 8)
    verdict("Return straight after Browse saves", a.get("code") == 0, answer=a)
    if dialogs_open():
        d.key("esc"); time.sleep(2)


def move_and_resize():
    t = ask("host", "SaveFile", current_name="move.txt")
    dialog()
    tap(p, "-browse"); time.sleep(2.5)
    g0 = geo("move-before")
    drag(g0[0] + 250, g0[1] + 22, -300, -200)
    g1 = geo("move-after")
    verdict("the browsing Save dialog can be moved by its title bar", g1[:2] != g0[:2], before=g0, after=g1)
    # Its left and top edges, which are on the screen.
    drag(g1[0], g1[1] + g1[3] // 2 if g1[1] + g1[3] // 2 < 680 else 500, 150, 0)
    g2 = geo("resize-left")
    drag(g2[0] + min(g2[2], 1280 - g2[0]) // 2, g2[1], 0, 100)
    g3 = geo("resize-top")
    print("resize", g1, g2, g3, flush=True)
    verdict("it can be made smaller from an edge that is on the screen", g2[2] < g1[2] or g3[3] < g1[3], sizes=[g1, g2, g3])
    d.key("esc"); time.sleep(2)
    print(answer(t, 5), flush=True)
    t = ask("host", "SaveFile", current_name="again.txt")
    dialog()
    geo("next-save-compact")
    tap(p, "-browse"); time.sleep(2.5)
    g4 = geo("next-save-browsing")
    d.key("esc"); time.sleep(2)
    answer(t, 5)


def folder_choice():
    for where in ("host", "sandbox"):
        t = ask(where, "OpenFile", directory=True)
        dialog()
        g = geo("folder-" + where)
        verdict(f"{where}: a folder's choice comes up with its buttons on the screen", g[0] >= 0 and g[1] >= 0 and g[0] + g[2] <= 1280 and g[1] + g[3] <= 800, window=g)
        d.key("esc"); time.sleep(2)
        answer(t, 5)
        no_dialog()


for name, fn in (("keyboard", keyboard), ("move", move_and_resize), ("folder", folder_choice)):
    step(p, name, fn)
    for _ in range(3):
        try:
            if not dialogs_open():
                break
            d.key("esc"); time.sleep(2)
        except Exception:  # noqa: BLE001
            break
summary()
