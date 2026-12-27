"""Trial (T1796): the time from an app's start to its first frame, with and without the watch of the
desktop's key, in turn, under our compositor with the stand-in portal answering."""
import os, shutil, signal, statistics, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
import command_key as c  # noqa: E402

ADDON = os.path.join(KIT, "target", "addon", "kit_node_host.node")
place = tempfile.mkdtemp(prefix="ff-")
env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
env.pop("WAYLAND_DISPLAY", None)
env.pop("NOTIFY_SOCKET", None)
with open(os.path.join(place, "compositor.log"), "w") as log:
    compositor = subprocess.Popen([c.COMPOSITOR, "--headless", "--size", "900x800", "--renderer", "pixman", "--socket", "ff", "--control",
                                   "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
portal = None
times = {"with": [], "without": []}
try:
    c.wait_for(lambda: os.path.exists(os.path.join(place, "ff.control")))
    portal = c.Portal(place, "control")
    for i in range(41):
        for which in (("with", "without") if i % 2 else ("without", "with")):
            shutil.copyfile(os.path.join(KIT, "..", "build", which + ".node"), ADDON + ".new")
            os.replace(ADDON + ".new", ADDON)
            started = time.monotonic()
            app = c.App(bundle=c.BUNDLE, size="600x600", n=0, painter="cpu", cwd=KIT,
                        env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "ff", "XDG_CURRENT_DESKTOP": "Rouge", **portal.env})
            app.wait_first_frame(30)
            if i:  # the first of each warms the caches
                times[which].append(1000 * (time.monotonic() - started))
            app.stop()
finally:
    if portal:
        portal.stop()
    compositor.send_signal(signal.SIGTERM)
    compositor.wait(10)
for which, got in times.items():
    q = statistics.quantiles(got, n=4)
    print(f"first frame {which} the watch: median {statistics.median(got):.1f} ms, quartiles {q[0]:.1f} and {q[2]:.1f}, {len(got)} starts")
