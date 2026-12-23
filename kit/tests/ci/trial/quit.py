"""Trial only (T1034): how soon after an app's first frame the system sends it a request to quit."""
import os, subprocess, sys, tempfile, time
KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path[:0] = [os.path.join(KIT, "tests", "lib"), os.path.join(KIT, "tests", "conformance")]
from kitapp import inspect_path, line_call
wait = float(sys.argv[2])
os.chdir(KIT)  # the sockets' paths are relative to it
CLI, BUNDLE = os.path.join(KIT, "packages/cli/node/cli.mjs"), os.path.join(KIT, "packages/components/test/app/dist/lifetime.mjs")
with tempfile.TemporaryDirectory(dir=os.path.join(KIT, "target")) as work:
    probe = os.path.join(work, "quit")
    subprocess.run(["swiftc", "-O", "-o", probe, os.path.join(KIT, "tests/ci/trial/quit.swift")], check=True)
    for n in range(int(sys.argv[1])):
        inspect, sock = (inspect_path(os.path.relpath(os.path.join(work, f"{x}{n}.sock"), KIT)) for x in ("i", "a"))
        err, out = os.path.join(work, f"{n}.err"), os.path.join(work, f"{n}.jsonl")
        app = subprocess.Popen(["node", CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=KIT, stdout=subprocess.DEVNULL, stderr=open(err, "w"),
                               env=dict(os.environ, KIT_INSPECT=inspect, LIFETIME_SOCK=sock, LIFETIME_OUT=out))
        end = time.time() + 30
        while time.time() < end and not ('"first-frame"' in open(err, errors="replace").read() and os.path.exists(os.path.join(KIT, sock))):
            time.sleep(0.01)
        line_call(sock, {"cmd": "work"}, 10)
        time.sleep(wait)
        said = subprocess.run([probe, str(app.pid)], capture_output=True, text=True).stdout.strip()
        time.sleep(0.5)
        asked = sum('"quit-request"' in l for l in open(out)) if os.path.exists(out) else 0
        print(f"wait {wait}s round {n}: asked={asked} alive={app.poll() is None} | {said}", flush=True)
        app.kill(); app.wait(5)
