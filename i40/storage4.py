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
    rows = saved()
    p.close_all() if False else None
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    rows = saved()
    hold()
    print("held with Files stopped:", lock(), flush=True)
    d.click(*p.dock_point(p.shell_node(FILES)))
    for at in (3, 9, 20):
        time.sleep(at - (0 if at == 3 else 3 if at == 9 else 9))
        d.shot(f"start-held-{at}")
        print("held", at, "windows", count(), "words", json.dumps(said(p), ensure_ascii=False)[:500], flush=True)
    print(d.call("root", "journalctl -b -o cat _UID=$(id -u g38) --since -40s | grep -i 'files\\|sqlite\\|locked' | tail -15; true")["out"], flush=True)
    shown = count()
    verdict("another writer has the store as Files starts: the person is shown a window or a sentence", shown > 0, windows=shown)
    release()
    print("rows", rows, "->", saved(), flush=True)
    d.click(*p.dock_point(p.shell_node(FILES))); time.sleep(8)
    d.shot("start-free")
    verdict("once it is free the dock brings up Files with its saved window", count() >= 1 and int(saved()) >= int(rows), windows=count(), rows=saved())


step(p, "start-busy", run)
try:
    release()
except Exception:  # noqa: BLE001
    pass
summary()
