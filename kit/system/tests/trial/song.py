"""Trial only, never to land (T1074): the check a-song-does-not-wait-for-its-app alone, again and again.

    python3 tests/trial/song.py TARGET_DIR old|new ROUNDS [LOAD] [beta-asks-first|delta-asks-first]

`old` is main's check, `new` the branch's, each cut out of its file. LOAD busy processes run beside it,
all on two processors. The last word forces which of the old check's two players answers first."""
import collections, os, subprocess, sys, textwrap, time

here = os.path.dirname(os.path.abspath(__file__))
target, which, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])
load, order = int(sys.argv[4]) if len(sys.argv) > 4 else 0, sys.argv[5] if len(sys.argv) > 5 else None
os.sched_setaffinity(0, {0, 1})
source = open(os.path.join(here, "old_player.py") if which == "old" else os.path.join(here, "../player.py")).read()
g = {"__name__": "trial"}
sys.argv = ["player.py", target]
exec(compile(source[:source.index("\ntry:\n")], "player.py", "exec"), g)
start = source.index("    # A bus slow to say whose a connection is")
end = source.index("    close(other)" if which == "old" else "    near.quit()", start)
case = textwrap.dedent(source[start:end])
if which == "old":
    case += "close(other)\n"
assert case.count('"slow-to-say-whose"') == 1
Fake, tally, said = g["Fake"], collections.Counter(), {}
g["report"] = lambda ok, name, detail="": (tally.update(["PASS" if ok else "FAIL"]), said.setdefault((ok, detail), []).append(n))
real = g["start_helper"]
helper_log = open(os.path.join(g["state"], "helpers"), "w+b")
g["start_helper"] = lambda *a, **k: real(*a, **{"stderr": helper_log, **k})
if which == "old":
    g["beta"] = Fake("beta", status="Playing", title="Other")
    g["delta"] = Fake("delta", status="Playing", title="Fourth", length=300_000_000)
else:
    g["near"] = Fake("near", status="Paused", title="Near")
busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(load)]
if order:
    late = g["delta" if order == "beta-asks-first" else "beta"]
    first = 'lambda n: (late.begin({"hold": False}), time.sleep(3)) and None if n == 1 else None'
    assert case.count("lambda n: time.sleep(3) if n == 1 else None") == 1
    case = case.replace("lambda n: time.sleep(3) if n == 1 else None", first)
    g["late"] = late
t, lost = time.monotonic(), 0
try:
    for n in range(rounds):
        g[{"old": "delta", "new": "near"}[which]].tell({"artist": ["Before"]})
        if order:
            late.tell({"hold": True})
        at = helper_log.seek(0, 2)
        exec(compile(case.replace('"slow-to-say-whose"', f'"slow-{n}"'), "case", "exec"), g)
        if order:
            late.called(0.2)
        helper_log.seek(at)
        its = helper_log.read().decode()
        lost += "did not answer" in its
finally:
    for p in busy:
        p.kill()
print(f"{which}{' ' + order if order else ''}, {load} busy processes on 2 processors: {dict(tally)} in {rounds} rounds, {time.monotonic() - t:.0f} s; "
      f"in {lost} the helper said that a player did not answer", flush=True)
for (ok, detail), its in said.items():
    print(f"   {'PASS' if ok else 'FAIL'} x{len(its)}: {detail}", flush=True)
os.kill(g["bus_pid"], 15)
os._exit(0)
