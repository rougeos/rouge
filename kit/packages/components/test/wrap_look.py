import os, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "tests", "lib"))
from kitapp import App
OUT = os.environ["LOOK_OUT"]
a = App(bundle=os.path.join(HERE, "app", "dist", "wrapStyle.mjs"), size="1240x860")
a.wait_first_frame(); a.wait_sockets(); a.inspect.idle(5); time.sleep(0.3)
a.inspect.snapshot(os.path.join(OUT, "wrap-0.png"))
for i in range(1, 4):
    for _ in range(16): a.action("ws-wider"); a.inspect.idle(5)
    a.inspect.snapshot(os.path.join(OUT, f"wrap-{i}.png"))
a.stop()
