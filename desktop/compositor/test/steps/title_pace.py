"""A program that changes its title all the time (T2402, feed.rs `feed_titled`): the pieces are told at
once and then four times a second at most, the last title always, and the window in front is not held
back by another's."""
import json
import os
import socket
import time

SECONDS = (9, 9)
# A change told "at once" is in the piece's hands within this; one that waits its turn takes up to
# a quarter of a second.
AT_ONCE = 0.15


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: titles: {what}")
    rt = os.path.join(work, f"{renderer}-title-pace")
    folder = os.path.join(rt, "shell")
    os.makedirs(folder, 0o700)
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-title-pace", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes = []
    try:
        bar = hc.ShellProbe(listener)
        probes.append(bar)
        lines = lambda: [json.loads(l) for l in json.loads(bar("feed"))["lines"]]
        programs = lambda: [p["title"] for p in lines()[-1].get("programs", [])]
        front = lambda: (lines()[-1].get("focus") or {}).get("title")

        def has(where, title):
            return title == front() if where is front else title in programs()

        def open_window():
            p = hc.Probe(target, cenv)
            probes.append(p)
            p("toplevel 300 200 3355aa")
            return p

        def told(p, title, where):
            """Seconds from a title's change until the piece has it."""
            since = time.monotonic()
            p(f"title {title}")
            got = hc.wait_for(lambda: has(where, title), 3, 0.005)
            return time.monotonic() - since if got else 99.0

        behind, ahead = open_window(), open_window()
        behind("title behind")
        ahead("title ahead")
        say(bool(hc.wait_for(lambda: front() == "ahead" and "behind" in programs(), 5)), f"two programs are told, one in front: {front()}, {programs()}")

        for name, p, where in (("behind", behind, programs), ("in front", ahead, front)):
            time.sleep(0.6)
            took = told(p, f"first {name}", where)
            say(took < AT_ONCE, f"a program {name}: a title after a quiet moment is told at once: {took * 1000:.0f} ms")
            time.sleep(0.6)
            n, since = len(lines()), time.monotonic()
            r = p("title-for 2000 20", 10)
            made, lasted = len(lines()) - n, time.monotonic() - since
            most = int(lasted * 4) + 2
            say(r.startswith("ok ") and int(r.split()[-1]) > 100 and 3 <= made <= most,
                f"a program {name} that changes its title all the time: {r.split()[-1]} titles made {made} lines in {lasted:.1f} s, {most} at most")
            # The last one, with nothing after it to bring it along.
            p(f"title last {name}")
            got = hc.wait_for(lambda: has(where, f"last {name}"), 3)
            say(bool(got), f"a program {name}: the last title is told: {front()}, {programs()}")

        # The window in front while another's title goes on changing.
        behind.p.stdin.write("title-for 2500 20\n")
        behind.p.stdin.flush()
        time.sleep(0.4)
        took = []
        for i in range(5):
            time.sleep(0.31)
            took.append(told(ahead, f"between {i}", front))
        say(max(took) < AT_ONCE, f"while a program behind changes its title, the window in front's is told at once: {[round(t * 1000) for t in took]} ms")
        say(behind.p.stdout.readline().startswith("ok "), "and the one behind was at it all that time")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
