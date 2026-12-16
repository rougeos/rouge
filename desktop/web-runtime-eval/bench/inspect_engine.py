#!/usr/bin/env python3
"""What the shared engine runs before any app: its targets, GPU mode and processes.
    inspect_engine.py [extra chromium flags...]"""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench as b

srv = b.serve()
sway = b.Sway()
c = b.Chromium(sway, flags=sys.argv[1:], debug_port=9333)
c.start_engine()
time.sleep(5)
cdp = b.CDP(9333)
print("targets:", json.dumps([(t["type"], t["url"][:90]) for t in cdp.call("Target.getTargets", browser=True)["targetInfos"]]))
info = cdp.call("SystemInfo.getInfo", browser=True)
gpu = info["gpu"]
print("gpu devices:", json.dumps(gpu["devices"])[:300])
print("feature status:", json.dumps(gpu.get("featureStatus")))
print("driver bug workarounds:", len(gpu.get("driverBugWorkarounds", [])))
print("engine only:", json.dumps(b.mem_family(c.pids())))
for p in c.pids():
    print(p, b.ptype(p), b.mem(p)["pss"], b.cmdline(p)[:120])
cdp.close()
c.kill()
srv.shutdown()
