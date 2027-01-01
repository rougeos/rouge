import os, sys
from box import SshBox, Machine, say
import importlib
d, port, out, what = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
m = Machine(SshBox(d, port), out)
m.setup()
m.create()
m.signin()
importlib.import_module(what).run(m)
say("done")
