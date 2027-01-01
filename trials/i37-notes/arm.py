import os, sys
from box import SshBox, Machine, say
import importlib
d, port, out, what = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
m = Machine(SshBox(d, port), out, *sys.argv[5:6])
m.run("for u in trial trial2 trial3 trial4 soft; do [ $u = " + m.user + " ] || { rouge-session stop $u; rouge-accounts signout $u; } >/dev/null 2>&1; done", 300)
m.setup()
if what.startswith("software"):
    say("outbound network taken away:", m.run("ip route del default; ip -6 route del default 2>/dev/null; ip route; true")[1].split())
m.size = "8G" if what == "software" else "2G"
what = "software" if what == "software_small" else what
m.create()
m.signin()
importlib.import_module(what).run(m)
say("done")
