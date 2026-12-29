import os, sys, time, json
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "tests", "lib"))
from kitapp import App, find  # noqa: E402
a = App(bundle=os.path.join(HERE, "app", "dist", "wrapProbe.mjs"), size="680x480")
a.wait_first_frame(); a.wait_sockets(); a.inspect.idle(5); time.sleep(0.5)
tree = a.tree()
for k in "abcd":
    print("PASS probe", k, json.dumps({i: (find(tree, i) or {}).get("bounds") for i in [k, k+"1", k+"g", k+"2", k+"3"]}))
a.stop()
