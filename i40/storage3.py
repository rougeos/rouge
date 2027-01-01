"""T2370 on image 40: New Window while another writer holds the window store, with the hold proven before and after."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("printf 'one\\n' > Documents/keep.txt")
d.sh(f"""cat > /tmp/hold.py <<'PY'
import sqlite3, time
c = sqlite3.connect('{DB}', isolation_level=None, timeout=20)
c.execute('BEGIN IMMEDIATE')
open('/tmp/held', 'w').write('held')
time.sleep(900)
PY
cat > /tmp/try.py <<'PY'
import sqlite3
c = sqlite3.connect('{DB}', isolation_level=None, timeout=0)
try:
    c.execute('BEGIN IMMEDIATE'); c.execute('ROLLBACK'); print('free')
except Exception as e:
    print('refused:', e)
PY""")


def lock():
    return d.sh("echo $(systemctl --user is-active hold.service) $(python3 /tmp/try.py); tail -3 /tmp/hold.log 2>/dev/null; true").strip()


def hold():
    d.sh("rm -f /tmp/held; systemd-run --user --quiet --unit=hold -p StandardError=file:/tmp/hold.log python3 /tmp/hold.py; for i in $(seq 100); do [ -f /tmp/held ] && break; sleep 0.2; done")


def release():
    d.sh("systemctl --user stop hold.service; true")
    time.sleep(1.5)


def count():
    return len([w for w in p.ui()["windows"] if w["app_id"] == APP])


def saved():
    return d.sh(f"cp {DB} /tmp/r.db; cp {DB}-wal /tmp/r.db-wal 2>/dev/null; python3 -c \"import sqlite3; print(len(sqlite3.connect('/tmp/r.db').execute('select 1 from open_windows').fetchall()))\"; rm -f /tmp/r.db*").strip()


def words_of_question():
    return [x for v in said(p).values() for x in v if "Save This" in x or "Storage is" in x]


def run():
    p.open_files(); p.sidebar_to("Documents")
    for trial in (1, 2):
        before, rows = count(), saved()
        hold()
        print("before key", lock(), flush=True)
        d.key("ctrl+n"); time.sleep(6)
        d.shot(f"held-{trial}")
        print("after key", lock(), flush=True)
        q = words_of_question()
        print("trial", trial, "windows", before, "->", count(), "rows", rows, "->", saved(), "question", q, flush=True)
        verdict(f"store held (trial {trial}): New Window asks and says storage is busy", bool(q), question=q, windows=count())
        if q:
            win, n = waitfor(p, "Retry", lambda n: n[1] == "button" and str(n[2]).startswith("Retry"), 10)
            hit(p, win, n); time.sleep(3)
            d.shot(f"still-{trial}")
            verdict("Retry while held says it still cannot", any("Still" in x for x in words_of_question()), words=words_of_question(), lock=lock())
            if trial == 2:
                win, n = waitfor(p, "temporary", lambda n: n[1] == "button" and str(n[2]).startswith("Open Temporary"), 10)
                hit(p, win, n); time.sleep(3)
                d.shot("temporary")
                verdict("Open Temporary Window opens one with no notice and no saved row", count() == before + 1 and not words_of_question() and saved() == rows, windows=count(), rows=saved())
                release()
            else:
                release()
                win, n = waitfor(p, "Retry", lambda n: n[1] == "button" and str(n[2]).startswith("Retry"), 10)
                hit(p, win, n); time.sleep(3)
                d.shot("retried")
                verdict("Retry once it is free opens a saved window", count() == before + 1 and int(saved()) == int(rows) + 1 and not words_of_question(), windows=count(), rows=saved())
            d.key("ctrl+w"); time.sleep(2)
        else:
            release()
            time.sleep(2)
            print("released: windows", count(), "rows", saved(), flush=True)
            d.key("ctrl+w"); time.sleep(2)


step(p, "busy", run)
try:
    release()
except Exception:  # noqa: BLE001
    pass
summary()
