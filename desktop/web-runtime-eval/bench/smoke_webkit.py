#!/usr/bin/env python3
"""Check the WebKit host the way the harness starts it."""
import os, sys, time, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench as b

srv = b.serve()
sway = b.Sway()
w = b.engine(sway, "webkit-diff")
w.start_engine()
print("sock", w.sock, os.path.exists(w.sock), "alive", w.browser.p.poll())
time.sleep(3)
print("sock", os.path.exists(w.sock), "alive", w.browser.p.poll())
l, rep, _ = w.open_app(1, "tasks")
print(b.startup_fields(l, rep))
time.sleep(3)
print(json.dumps(b.mem_family(w.pids())))
os.system(f"grim -o HEADLESS-1 {b.SCRATCH}/smoke-webkit.png")
w.kill()
srv.shutdown()
