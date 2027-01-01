import os, sys
from box import SshBox, Machine, say
import importlib
d, port, out, what = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
m = Machine(SshBox(d, port), out, *sys.argv[5:6])
m.run("for u in trial trial2 trial3; do [ $u = " + m.user + " ] || { rouge-session stop $u; rouge-accounts signout $u; } >/dev/null 2>&1; done", 300)
m.setup()
m.create()
m.signin()
importlib.import_module(what).run(m)
say("done")
