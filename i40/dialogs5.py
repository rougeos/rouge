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


def keyboard():
    for trial in (1, 2):
        t = ask("host", "SaveFile", current_name=f"keys{trial}.txt")
        dialog()
        tap(p, "-browse"); time.sleep(3)
        focused = [[n[0], n[2]] for _, ns in dialogs_open() for n in ns if "focused" in (n[4] or [])]
        d.shot(f"keys-{trial}")
        d.key("ret"); time.sleep(3)
        a = answer(t, 6)
        verdict(f"Return straight after Browse saves (trial {trial})", a.get("code") == 0, focused=focused, answer=a.get("code"))
        if dialogs_open():
            d.key("esc"); time.sleep(2)
            verdict(f"Escape straight after Browse cancels (trial {trial})", answer(t, 6).get("code") == 1)
        no_dialog()


step(p, "keyboard", keyboard)
summary()
