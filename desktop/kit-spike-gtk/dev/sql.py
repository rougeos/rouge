#!/usr/bin/env python3
"""Write to the demo's database from another process (the demo picks the change up live).
    dev/sql.py DB "SQL" [params...]
    dev/sql.py DB tab NAME        select a tab through the ui_state row"""
import sqlite3, sys

db, sql, *params = sys.argv[1:]
c = sqlite3.connect(db, timeout=5)
if sql == "tab":
    c.execute("UPDATE ui_state SET value = ? WHERE key = 'tab'", params)
else:
    cur = c.execute(sql, params)
    for row in cur.fetchall():
        print(*row, sep="\t")
c.commit()
