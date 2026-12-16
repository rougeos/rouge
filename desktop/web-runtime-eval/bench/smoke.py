#!/usr/bin/env python3
"""A quick check inside the session: start the shared engine, open one app, print what runs."""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench as b

srv = b.serve()
sway = b.Sway()
which = sys.argv[1] if len(sys.argv) > 1 else "chromium"
if which == "chromium":
    c = b.Chromium(sway, debug_port=9333)
    c.start_engine()
    time.sleep(4)
    print("engine only:", json.dumps(b.mem_family(c.pids())))
    l, rep, lcpu = c.open_app(1, "tasks")
    print("launch:", b.startup_fields(l, rep), "launcher cpu", lcpu)
    time.sleep(3)
    print("one app:", json.dumps(b.mem_family(c.pids())))
    cdp = b.CDP(9333)
    print("gpu:", cdp.eval("JSON.stringify({ua: navigator.userAgent, rows: document.querySelectorAll('li').length})", "127.0.0.1"))
    cdp.close()
    os.system(f"grim -o HEADLESS-1 {b.SCRATCH}/smoke-chromium.png")
    for p in c.pids():
        print(p, b.ptype(p), b.cmdline(p)[:160])
    c.kill()
else:
    e = b.Electron(sway, tab="tasks")
    print("launch:", b.startup_fields(e.proc, e.report))
    time.sleep(3)
    print("one app:", json.dumps(b.mem_family(e.pids())))
    os.system(f"grim -o HEADLESS-1 {b.SCRATCH}/smoke-electron.png")
    for p in e.pids():
        print(p, b.ptype(p), b.cmdline(p)[:160])
    e.kill()
srv.shutdown()
