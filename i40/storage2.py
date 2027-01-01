"""T2370 on image 40, second pass: what New Window does while the store is held, and on a full disk; a crash."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
exec(open(os.path.join(os.getcwd(), "i40", "storage.py")).read().split("def in_documents():")[0].split("d = D  # noqa: F821")[0])
d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'two\\n' > Downloads/got.txt")
HOLD = f"systemd-run --user --quiet --collect --unit=hold python3 -c \"import sqlite3,time; c=sqlite3.connect('{DB}', isolation_level=None); c.execute('BEGIN IMMEDIATE'); time.sleep(900)\""
READ = f"""cp {DB} /tmp/r.db; cp {DB}-wal /tmp/r.db-wal 2>/dev/null; python3 -c "import sqlite3; c=sqlite3.connect('/tmp/r.db'); print(c.execute('select path, substr(window_key,1,6) from open_windows').fetchall())"; rm -f /tmp/r.db*"""


def rows():
    return d.sh(READ).strip()


def windows_now():
    return [(w["title"], w["x"], w["y"]) for w in p.ui()["windows"] if w["app_id"] == APP]


def open_documents():
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    p.open_files(); p.sidebar_to("Documents")


def journal():
    return d.call("root", "journalctl -b -o cat _UID=$(id -u g38) --since -60s | grep -i 'files\\|sqlite\\|busy' | tail -12; true")["out"]


def busy():
    open_documents()
    before_w, before = windows_now(), rows()
    print("before", before_w, before, flush=True)
    d.sh(HOLD); time.sleep(1.5)
    print("store open by", d.sh(f"for f in /proc/[0-9]*; do ls -l $f/fd 2>/dev/null | grep -q 'windows.sqlite$' && echo \"${{f#/proc/}} $(tr '\\0' ' ' < $f/cmdline | cut -c1-70)\"; done; true"), flush=True)
    d.key("ctrl+n")
    t0 = time.monotonic()
    for at in (0.4, 2, 5, 12):
        time.sleep(max(0, at - (time.monotonic() - t0)))
        d.shot(f"held-{at}")
        print("held", at, windows_now(), said_question(), flush=True)
    print("rows while held", rows(), flush=True)
    print(journal(), flush=True)
    d.sh("systemctl --user stop hold.service"); time.sleep(3)
    after_w, after = windows_now(), rows()
    d.shot("released")
    print("released", after_w, after, said_question(), flush=True)
    asked = "Save This Window" in json.dumps(said(p))
    verdict("store held: New Window either asks, or the window it opens has a saved row once the store is free", asked or (len(after_w) == len(before_w) + 1 and after.count("(") > before.count("(")), asked=asked, before=before, after=after, windows=after_w)


def said_question():
    return [x for v in said(p).values() for x in v if "Save This" in x or "Storage is" in x or "space" in x]


def full():
    open_documents()
    d.sh("cat /dev/zero > ~/config/filler 2>/dev/null; i=0; while head -c 4096 /dev/zero 2>/dev/null > ~/config/fill$i; do i=$((i+1)); [ $i -gt 400 ] && break; done; sync; true")
    print("full:", d.sh("df -B1 . | tail -1"), flush=True)
    seen = []
    for n in range(1, 5):
        before = rows()
        d.key("ctrl+n"); time.sleep(3)
        after = rows()
        seen.append((after.count("(") - before.count("("), said_question()))
        d.shot(f"full-window-{n}")
        if seen[-1][1]:
            break
    print("full: rows added and questions, by press", seen, windows_now(), flush=True)
    verdict("full disk: every New Window is either saved or asked about", all(added == 1 or q for added, q in seen), seen=seen)
    d.key("ctrl+shift+n"); time.sleep(1.5); d.type("nofit"); d.key("ret"); time.sleep(3)
    d.shot("full-folder")
    made = [k for k in d.disk()["home"] if "nofit" in k]
    w = [x for v in said(p).values() for x in v if "ouldn" in x or "space" in x or "Space" in x or "full" in x]
    print("full new folder", made, w, flush=True)
    verdict("full disk: New Folder either makes the folder or says why not", bool(made) or bool(w), made=made, said=w)
    d.sh("rm -f ~/config/fill*")


step(p, "busy", busy)
try:
    d.sh("systemctl --user stop hold.service; true")
except Exception:  # noqa: BLE001
    pass
step(p, "full", full)
summary()
