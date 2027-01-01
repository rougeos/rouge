"""T2370 and T1678 on image 40: a busy window database, a full disk, recovery, a crash, a newer database."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'two\\n' > Downloads/got.txt; printf 'r\\n' > Documents/rename-me.txt")
HOLD = f"systemd-run --user --quiet --collect --unit=hold python3 -c \"import sqlite3,time; c=sqlite3.connect('{DB}', isolation_level=None); c.execute('BEGIN IMMEDIATE'); time.sleep(900)\""


def hold():
    d.sh(HOLD); time.sleep(1.5)
    print("held:", d.sh(f"systemctl --user is-active hold.service; python3 -c \"import sqlite3; c=sqlite3.connect('{DB}', timeout=0, isolation_level=None)\ntry:\n c.execute('BEGIN IMMEDIATE'); print('another writer gets in')\nexcept Exception as e: print('another writer is refused:', e)\"; true").strip(), flush=True)


def release():
    d.sh("systemctl --user stop hold.service"); time.sleep(1.5)


def windows_now():
    return [(w["title"], w["focused"]) for w in p.ui()["windows"] if w["app_id"] == APP]


def dbrows():
    """Rows read from a copy, closed ones too."""
    return d.sh(f"cp {DB} /tmp/r.db; cp {DB}-wal /tmp/r.db-wal 2>/dev/null; python3 -c \"import sqlite3; c=sqlite3.connect('/tmp/r.db'); cols=[r[1] for r in c.execute('pragma table_info(open_windows)')]; print(c.execute('pragma user_version').fetchone()[0], c.execute('pragma journal_mode').fetchone()[0], c.execute('select path, is_closed, substr(window_key,1,6) from open_windows' if 'is_closed' in cols else 'select path, substr(window_key,1,6) from open_windows').fetchall())\"; rm -f /tmp/r.db*").strip()


def in_documents():
    p.close_all(); p.open_files(); p.sidebar_to("Documents")
    p.until("Documents", lambda u: p.row(p.front(u), "keep.txt"))


def question(tag):
    waitfor(p, "the question", lambda n: "Save This Window" in str(n[2]), 20)
    d.shot(tag)
    s = said(p)
    print(tag, json.dumps(s)[:900], flush=True)
    return s


def button(text):
    win, n = waitfor(p, text, lambda n: n[1] == "button" and str(n[2]).startswith(text), 10)
    hit(p, win, n)
    time.sleep(2)


def busy():
    in_documents()
    print("database", dbrows(), flush=True)
    hold()
    before = windows_now()
    d.key("ctrl+n"); time.sleep(3)
    s = question("busy-question")
    verdict("busy database: New Window asks, and says storage is busy", "Storage is busy" in json.dumps(s, ensure_ascii=False), before=before, windows=windows_now())
    button("Retry")
    s = question("busy-still")
    verdict("busy database: Retry while still busy says so and opens nothing", "Still Can" in json.dumps(s, ensure_ascii=False) and len(windows_now()) == 1, windows=windows_now())
    release()
    button("Retry")
    time.sleep(2)
    got = windows_now()
    d.shot("busy-retried")
    verdict("busy database: Retry after it is free opens a saved window", len(got) == 2 and "Save This Window" not in json.dumps(said(p)), windows=got, rows=dbrows())
    d.key("ctrl+w"); time.sleep(1.5)
    hold()
    d.key("ctrl+n"); time.sleep(3)
    question("busy-question-2")
    button("Open Temporary Window")
    time.sleep(2)
    got = windows_now()
    d.shot("temporary")
    s = said(p)
    verdict("busy database: Open Temporary Window opens one with no notice in it", len(got) == 2 and "Temporary" not in json.dumps(s) and "Save This" not in json.dumps(s), windows=got, words=s)
    # A change to a file in it is a change to the file.
    before = d.disk()
    d.key("ctrl+shift+n"); time.sleep(1.5); d.type("fromtemp"); d.key("ret"); time.sleep(3)
    after = d.disk()
    made = sorted(set(after["home"]) - set(before["home"]))
    verdict("temporary window: a new folder made in it is on the disk", any(m.endswith("fromtemp") for m in made), made=made)
    release()
    rows = dbrows()
    d.key("ctrl+w"); time.sleep(2)
    verdict("temporary window: it leaves no saved row and closing it keeps the other's", dbrows() == rows and rows.count("'") >= 2, rows=rows, after=dbrows())
    d.key("ctrl+n"); time.sleep(2.5)
    verdict("after recovery New Window saves as usual", len(windows_now()) == 2 and "Save This Window" not in json.dumps(said(p)), rows=dbrows())
    d.key("ctrl+w"); time.sleep(1.5)
    # Close while the database is busy: the closed window must not come back (T1678, a refused save).
    d.key("ctrl+n"); time.sleep(2.5); p.sidebar_to("Downloads"); time.sleep(1.5)
    rows = dbrows()
    hold()
    d.key("ctrl+w"); time.sleep(3)
    held = windows_now()
    release(); time.sleep(3)
    print("closed while busy: windows", held, "rows before", rows, "after", dbrows(), flush=True)
    verdict("close while busy: the window closes and the other stays", len(held) == 1, windows=held, rows=dbrows())
    d.sh("systemctl --user kill -s SIGSEGV app-com.rougeos.Files.service; true"); time.sleep(5)
    d.shot("after-crash-busy")
    shell_dump(p, "after a crash", 60)
    u = p.ui()
    p.d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(6)
    got = windows_now()
    d.shot("after-crash-busy-dock")
    print("after crash and dock", got, said(p), dbrows(), flush=True)
    shell_dump(p, "after the dock", 60)


def full():
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    in_documents()
    # A store with no log of its own yet has to grow to take a new window.
    d.sh(f"python3 -c \"import sqlite3; c=sqlite3.connect('{DB}'); print(c.execute('pragma wal_checkpoint(TRUNCATE)').fetchone())\"")
    d.sh("df -h . | tail -1; cat /dev/zero > ~/config/filler 2>/dev/null; i=0; while head -c 4096 /dev/zero 2>/dev/null > ~/config/fill$i; do i=$((i+1)); [ $i -gt 400 ] && break; done; sync; true")
    before = d.disk() if False else None
    print("full:", d.sh("df -B1 . | tail -1; ls -l ~/config/filler; df -B1 . | tail -1"), flush=True)
    d.key("ctrl+n"); time.sleep(4)
    d.shot("full-new-window")
    s = json.dumps(said(p), ensure_ascii=False)
    print("full new window", windows_now(), s[:900], flush=True)
    verdict("full disk: New Window asks and says there is no space, or opens and saves", "no space" in s or len(windows_now()) == 2, windows=windows_now())
    if "Save This Window" in s:
        button("Retry")
        d.shot("full-retry")
        verdict("full disk: Retry while full says it still can't", "Still Can" in json.dumps(said(p), ensure_ascii=False), words=said(p))
        button("Open Temporary Window")
        time.sleep(2)
        verdict("full disk: the temporary window opens", len(windows_now()) == 2, windows=windows_now())
        d.shot("full-temporary")
    # Changes in a window while the disk is full.
    keep = d.disk()["home"]["Documents/keep.txt"]
    d.key("ctrl+shift+n"); time.sleep(1.5); d.type("nofit"); d.key("ret"); time.sleep(3)
    d.shot("full-new-folder")
    print("full new folder", said(p), [k for k in d.disk()["home"] if "nofit" in k], flush=True)
    d.key("esc"); time.sleep(0.5); d.key("esc"); time.sleep(0.5)
    p.pick(p.win() if any(w["focused"] for w in p.ui()["wins"]) else p.ui()["wins"][0], "keep.txt") if p.ui()["wins"] else None
    d.sh("rm -f ~/config/fill*"); time.sleep(3)
    verdict("full disk: the person's file is as it was", d.disk()["home"]["Documents/keep.txt"] == keep)
    n = len(windows_now())
    d.key("ctrl+n"); time.sleep(3)
    d.shot("full-recovered")
    verdict("full disk: once there is room New Window opens and saves", len(windows_now()) == n + 1 and "Save This Window" not in json.dumps(said(p)), windows=windows_now(), rows=dbrows())


def full_cold():
    """Files is not running, the disk is full, the person opens it; and closes a window while full."""
    p.close_all()
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    d.sh("cat /dev/zero > ~/config/filler 2>/dev/null; i=0; while head -c 4096 /dev/zero 2>/dev/null > ~/config/fill$i; do i=$((i+1)); [ $i -gt 400 ] && break; done; sync; true")
    d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(8)
    d.shot("full-cold")
    print("full cold", windows_now(), said(p), flush=True)
    verdict("full disk, Files not running: the dock brings up a window or a sentence", bool(windows_now()), windows=windows_now())
    d.sh("rm -f ~/config/fill*"); time.sleep(3)


def newer():
    p.close_all()
    d.sh("rm -f ~/config/fill*; systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    in_documents()
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    set_ = lambda v: d.sh(f"python3 -c \"import sqlite3; c=sqlite3.connect('{DB}'); c.execute('pragma user_version={v}'); c.commit(); c.close()\"")
    old = dbrows().split()[0]
    set_(99)
    shas = lambda: d.sh(f"cd {APPFOLDER}/data; sha256sum windows.sqlite* | cut -c1-16,65-")
    before = shas()
    d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(8)
    d.shot("newer")
    s = json.dumps(said(p), ensure_ascii=False)
    print("newer", windows_now(), s, flush=True)
    verdict("a newer database: Files says it needs an update and changes nothing", "Needs an Update" in s and shas() == before, said=s[:300], before=before, after=shas())
    if "Needs an Update" in s:
        button("Quit")
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    set_(int(old))
    d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(6)
    verdict("back at its own version Files opens with its saved window", bool(windows_now()), windows=windows_now(), rows=dbrows())


def crash():
    """Two windows, Files dies, the person opens it: the offer, once; a second death while it is restored."""
    p.close_all()
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    in_documents()
    d.key("ctrl+n"); time.sleep(2.5); p.sidebar_to("Downloads"); time.sleep(1.5)
    rows = dbrows()
    for n in (1, 2):
        d.sh("systemctl --user kill -s SIGSEGV app-com.rougeos.Files.service; true"); time.sleep(6)
        d.shot(f"crash-{n}")
        shell_dump(p, f"crash {n}", 60)
        print("crash", n, "windows", windows_now(), "rows", dbrows(), flush=True)
        if not windows_now():
            d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(3)
            d.shot(f"crash-{n}-dock")
            time.sleep(5)
        print("crash", n, "then", windows_now(), said(p), flush=True)
        shell_dump(p, f"crash {n} then", 60)
    verdict("after two deaths both windows' rows are still kept", rows.split("[", 1)[1].count("Documents") >= 1 and "Downloads" in dbrows(), before=rows, after=dbrows(), windows=windows_now())


for name, fn in (("busy", busy), ("full", full), ("full-cold", full_cold), ("newer", newer), ("crash", crash)):
    step(p, name, fn)
    try:
        release()
    except Exception:  # noqa: BLE001
        pass
summary()
