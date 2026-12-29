"""fcitx5's line, its start and its ends (T1922, piece 2; src/engine.rs, src/engine_line.rs), with a program
in its place that does wrong what it is told to (test/engine-stand-in.py). Each wrong comes in the middle of a
word: what is shown stays, no key is lost, and the next word is the method's again. Its walls and fcitx5 itself
are another check's (test/engine-limits-check.py): here nothing can make them."""
import json
import os
import resource
import shutil
import signal
import socket
import threading
import time

SECONDS = (18, 18)  # pixman and gles on a hosted runner, as the check prints them

A, B, C, D, SPACE, BACKSPACE = 30, 48, 46, 32, 57, 14
NORMAL, PASSWORD, PIN, HIDDEN, SENSITIVE = 0, 8, 9, 64, 128


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-engine")
    beside, data = os.path.join(rt, "stand-in"), os.path.join(rt, "data")
    os.makedirs(beside, 0o700)
    os.chmod(rt, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: engine: {what}")
    # Its unit's signs of life (alive.rs), as the service manager gets them: at most 100 ms apart here.
    tools = os.path.join(rt, "bin")
    os.mkdir(tools)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    signs, unit = [], socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    unit.bind(os.path.join(rt, "notify"))

    def reads():
        while data := unit.recv(4096):
            if b"WATCHDOG=1" in data:
                signs.append(time.monotonic())

    threading.Thread(target=reads, daemon=True).start()
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "XDG_DATA_HOME": data, "ROUGE_SECRET": "of the session",
           "NOTIFY_SOCKET": unit.getsockname(), "ROUGE_COMPOSITOR_TEST_ALIVE_MS": "100", "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/none",
           "PATH": tools + ":" + os.environ.get("PATH", "")}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-engine", env)
    line = os.path.join(rt, "rouge-compositor", "typing")
    a = None

    def ask(cmd, **q):
        r = hc.ask(ctl, {"cmd": cmd, **q})
        assert r.get("ok"), (cmd, q, r)
        return r

    method = lambda **q: ask("test_typing", **q)
    key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))

    def app_with(file):
        """An app of the toolkit that this file is of, as far as anyone can see."""
        path = os.path.join(rt, file)
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        return hc.Probe(target, dict(cenv, PROBE_MAPS=path))

    def does(keys="answers", start="at once"):
        with open(os.path.join(beside, "how.new"), "w") as f:
            json.dump({"start": start, "keys": keys}, f)
        os.rename(os.path.join(beside, "how.new"), os.path.join(beside, "how"))

    def lines(file):
        path = os.path.join(beside, file)
        if not os.path.exists(path):
            return []
        with open(path) as f:
            return [json.loads(row) for row in f]

    started = lambda: [row for row in lines("starts") if "pid" in row]

    def heard(app=None):
        """What the app was told, in one row (as in typing.py)."""
        row, finished, unfinished = [], "", ""
        for what in json.loads((app or a)("t heard")):
            part = what.split(":")
            if part[0] != "0":
                row.append(what)
            elif part[1] == "finished":
                finished = part[2]
            elif part[1] == "unfinished":
                unfinished = part[2]
            elif part[1] == "done":
                row.append(finished + (f"[{unfinished}]" if unfinished or not finished else ""))
                finished = unfinished = ""
        return row

    def types(*codes, app=None):
        for code in codes:
            key(code)
        hc.wait_for(lambda: not method()["is_busy"], 5, 0.005)
        return heard(app)

    def is_gone(pid):
        try:
            with open(f"/proc/{pid}/stat") as f:
                return f.read().rsplit(")", 1)[1].split()[0] == "Z"
        except OSError:
            return True

    def begins():
        """Turned on anew, in a field that is so too, and ready."""
        does()
        method(on=True, method="korean")
        ready = hc.wait_for(lambda: method()["is_ready"], 5, 0.005)
        a("t 0 enable commit")
        heard()
        assert ready, method()
        return method()["starts"]

    def goes_on(starts, by=1):
        """Whether the next start is there and types."""
        new = hc.wait_for(lambda: method()["starts"] == starts + by and method()["is_ready"], 8, 0.01)
        return bool(new) and types(A) == ["[A]"] and types(SPACE) == ["A "]

    try:
        ask("test_typing", added=True)
        a = app_with("libgdk-3.so.0")
        a("toplevel 300 200 3355aa")
        a("t new 1")
        say(not os.path.exists(line) and lines("starts") == [], "with no method on, nothing is started and no socket is there")

        starts = begins()
        r = types(A, B, C, SPACE)
        say(r == ["[A]", "[AB]", "AB[C]", "C "], f"a word is typed through its line: {r}")
        r = types(A, BACKSPACE, BACKSPACE)
        say(r == ["[A]", "[]", "+14", "-14"], f"a key that it does not take is the app's: {r}")

        # How it is started.
        one = started()[0]
        its_env = {name: value for name, value in one["env"].items() if name != "LC_CTYPE"}  # (Python's own)
        say(its_env == {} and one["score"] == 600, f"it gets nothing of the session's environment, and is ended early when memory is short: {sorted(its_env)}, {one['score']}")
        most = {name: limit[1] for name, limit in one["limits"].items()}
        say(most == {"AS": 256 << 20, "FSIZE": 64 << 20, "CORE": 1, "NOFILE": 256}, f"it has its limits: {most}")
        words = os.path.join(data, "fcitx5")
        binds = [one["args"][i + 1] for i, arg in enumerate(one["args"]) if arg == "--bind"]
        say(binds == [words] and os.stat(words).st_mode & 0o777 == 0o700, f"the one folder that it can write to is the learned words': {[os.path.relpath(b, rt) for b in binds]}")
        say(len(one["files"]) == 5 and all(one["files"].values()), f"its settings are given to it: {sorted(one['files'])}")
        say(not os.path.exists(line), "the socket is gone once both its connections are there")

        # Passwords, after a word that was not finished. An app that leaves its accents to us has its keys written
        # as text in such a field too, and there one look alone keeps them from the line.
        g = app_with("libgtk-4.so.1")
        g("toplevel 300 200 aa5533")
        g("t new 1")
        for app, which in ((g, "an app that leaves its accents to us"), (a, "any other")):
            app("t 0 enable commit")
            hc.wait_for(lambda: app("kfocus") == "kfocus main", 5)
            heard(app)
            for what, kind in (("a password", f"0,{PASSWORD}"), ("a number that is secret", f"0,{PIN}"), ("a hidden text", f"{HIDDEN},{NORMAL}")):
                r = types(A, app=app)
                before = len(lines("heard"))
                app(f"t 0 enable kind={kind} commit")
                heard(app)
                secret = types(A, B, SPACE, app=app)
                over = time.monotonic()
                app("t 0 enable commit")
                heard(app)
                r += types(A, SPACE, app=app)
                new = lines("heard")[before:]
                say(r == ["[A]", "[A]", "A "] and "[" not in "".join(secret) and [row[0] for row in new] == ["Reset", "ProcessKeyEventBatch", "ProcessKeyEventBatch"] and new[0][-1] > over,
                    f"of keys in {what}, in {which}, nothing is on its line, nor that there was one: {secret}, then {[(row[0], round(row[-1] - over, 3)) for row in new]}, {r}")
            if app is g:
                g.close()
        a(f"t 0 enable kind={SENSITIVE},{NORMAL} commit")
        types(A, SPACE)
        said = [row[1] >> 36 & 1 for row in lines("heard") if row[0] == "SetCapability"]
        say(said == [0, 1], f"of a sensitive field it is told that nothing is to be learned there: {said}")

        # What it does wrong.
        for what, keys, shows in (("sends a text that is too long", "long 4001", "Ab"), ("sends what can't be read", "unreadable quokka", "Ab"),
                                  ("sends bytes that are nothing", "bytes", "Ab"), ("ends", "ends", "Ab")):
            starts = begins()
            r = types(A)
            does(keys)
            r += types(B)
            does()
            say(r == ["[A]", shows] and goes_on(starts), f"one that {what}: the word stays as it is shown, the key is the app's, and the next word is typed: {r}")
        starts = begins()
        does("long 3990")
        r = types(A)
        say(len(r) == 1 and len(r[0]) == 3990 + 3 and method()["starts"] == starts, f"a long one that is not too long is written: {[len(x) for x in r]}")
        starts = begins()
        r = types(A)
        does("noise quokka")
        t = time.monotonic()
        key(B)
        slowest = 0
        while method()["starts"] == starts and time.monotonic() - t < 5:
            at = time.monotonic()
            ask("frames")
            slowest = max(slowest, time.monotonic() - at)
        took = time.monotonic() - t
        does()
        r += types()
        say(r == ["[A]", "Ab"] and took < 2 and slowest < 0.1 and goes_on(starts), f"one that writes without end is ended after {took * 1000:.0f} ms, and nothing waited for more than {slowest * 1000:.0f}: {r}")
        for what, keys in (("bytes that are nothing", "then-bytes"), ("its end", "last")):
            starts = begins()
            r = types(A)
            with open(f"/proc/{started()[-1]['pid']}/stat") as f:
                ours = f.read().rsplit(")", 1)[1].split()[1]  # The one that we started: its parent.
            does(keys)
            key(B)
            if keys == "last":
                # We stand still until its end is known too, with most of what it said not read yet.
                os.kill(comp.pid, signal.SIGSTOP)
                ended = hc.wait_for(lambda: is_gone(ours), 2, 0.002)
                os.kill(comp.pid, signal.SIGCONT)
                assert ended
            hc.wait_for(lambda: method()["starts"] == starts + 1, 5, 0.005)
            does()
            r += heard()
            say(r == ["[A]", "[AB]", "AB"] and goes_on(starts), f"an answer with {what} right after it counts, and the word is finished with it: {r}")
        # A question that can't be sent, of a key whose release waits behind it.
        starts = begins()
        does("deaf 60")
        key(A)
        key(B)
        hc.wait_for(lambda: method()["starts"] == starts + 1, 5, 0.005)
        does()
        r = heard()
        time.sleep(0.8)
        later = heard()
        with open(log.name) as f:
            is_why = "can't be written to" in f.read()
        say(is_why and r == ["[A]", "Ab"] and later == [] and goes_on(starts), f"one that can't be asked any more: the key is the app's, once, and is not held for ever: {r}, then {later}")
        begins()
        does("nothing 60")
        key(A)
        a("t 0 disable commit")
        r = types()
        begins()
        does("nothing 0")
        stays = types(A)
        say(r == ["+30", "-30"] and stays == [], f"a key that it takes and writes nothing for is the app's once the field is gone, and else nobody's: {r}, {stays}")
        for what, keys in (("says nothing", "silent"), ("answers a question that was not asked", "another")):
            starts = begins()
            r = types(A)
            does(keys)
            t = time.monotonic()
            r += types(B)
            took = time.monotonic() - t
            does()
            say(r == ["[A]", "Ab"] and 0.24 < took < 1 and goes_on(starts), f"one that {what}: the key waits {took * 1000:.0f} ms: {r}")

        # What is done to it.
        starts = begins()
        r, pid = types(A), started()[-1]["pid"]
        os.kill(pid, signal.SIGSTOP)
        t = time.monotonic()
        r += types(B, C)
        took = time.monotonic() - t
        say(r == ["[A]", "Ab", "c"] and 0.24 < took < 1 and goes_on(starts) and is_gone(pid), f"stopped in the middle of a word, it costs {took * 1000:.0f} ms, and is ended: {r}")
        starts = begins()
        r, pid = types(A), started()[-1]["pid"]
        os.kill(pid, signal.SIGKILL)
        t = time.monotonic()
        hc.wait_for(lambda: method()["starts"] == starts + 1, 5, 0.002)
        took = time.monotonic() - t
        r += heard()
        say(r == ["[A]", "A"] and took < 0.2 and goes_on(starts), f"killed, its word is finished within {took * 1000:.0f} ms and the next one is typed: {r}")

        # Its start.
        does(start="after 60")
        method(on=True, method="korean")
        a("t 0 enable commit")
        heard()
        was, r = method()["is_ready"], types(A, B)
        say(not was and r == ["[A]", "[AB]"], f"keys typed while it starts wait for it: {r}")
        does(start="after 2300")
        method(on=True, method="korean")
        a("t 0 enable commit")
        heard()
        starts = method()["starts"]
        r = types(A)
        hc.wait_for(lambda: method()["is_ready"] and not method()["is_late"], 5, 0.005)
        r += types(B)
        say(r == ["a", "[B]"] and method()["starts"] == starts, f"and for no longer than for any answer, which is dropped then; a slow start goes on all the same: {r}")
        does(start="third")
        method(on=True, method="korean")
        third = hc.wait_for(lambda: next((row for row in lines("starts") if "third" in row), None), 5, 0.01)
        say(third == {"third": "ConnectionRefusedError", "is_there": False} or third == {"third": "FileNotFoundError", "is_there": False}, f"a third connection is refused: {third}")

        # Somebody else in its socket's place, who listens and takes nobody, and on its socket, before it and beside it.
        method(on=False)
        full, waiting = socket.socket(socket.AF_UNIX), []
        full.bind(line)
        full.listen(0)
        for _ in range(8):
            waiting.append(socket.socket(socket.AF_UNIX))
            waiting[-1].setblocking(False)
            if waiting[-1].connect_ex(line):
                break
        t = time.monotonic()
        begins()
        took, r = time.monotonic() - t, types(A)
        say(took < 1 and r == ["[A]"], f"what is in its socket's place is taken away, and not waited for: {took * 1000:.0f} ms, {r}")
        for s in (full, *waiting):
            s.close()
        does(start="after 1500")
        method(on=True, method="korean")
        worked = lambda: sum(int(n) for n in open(f"/proc/{comp.pid}/stat").read().rsplit(")", 1)[1].split()[11:13]) / os.sysconf("SC_CLK_TCK")
        files = resource.prlimit(comp.pid, resource.RLIMIT_NOFILE)
        resource.prlimit(comp.pid, resource.RLIMIT_NOFILE, (3, files[1]))
        with socket.socket(socket.AF_UNIX) as s:
            s.connect(line)
            t = worked()
            time.sleep(0.5)
            t = worked() - t
        resource.prlimit(comp.pid, resource.RLIMIT_NOFILE, files)
        say(t < 0.1, f"with no descriptor left for a connection it does not try without end: {t * 1000:.0f} ms of work in 500")
        does(start="after 500")
        method(on=True, method="korean")
        others = []
        for _ in range(3):
            s = socket.socket(socket.AF_UNIX)
            s.settimeout(0.4)
            s.connect(line)
            others.append(s)
        got = []
        for s in others:
            try:
                s.sendall(b"\0AUTH EXTERNAL\r\nDATA\r\nNEGOTIATE_UNIX_FD\r\nBEGIN\r\n")
                got.append(s.recv(100))
            except socket.timeout:
                got.append("kept")
            except OSError as e:
                got.append(type(e).__name__)
        ready = hc.wait_for(lambda: method()["is_ready"], 5, 0.01)
        a("t 0 enable commit")
        heard()
        r = types(A, SPACE)
        say(all(g in (b"", "BrokenPipeError", "ConnectionResetError") for g in got) and ready and r == ["[A]", "A "], f"three others that connect before it are closed unheard, and it types: {got}, {r}")

        # Never ready.
        does(start="never")
        told = len(started())
        t = time.monotonic()
        method(on=True, method="korean")
        starts = method()["starts"]
        does_not = hc.wait_for(lambda: method()["starts"] == starts + 1, 8, 0.02)
        took = time.monotonic() - t
        say(does_not and 4.9 < took < 6, f"one that does not get ready is ended after {took:.1f} s")
        within = [t, *(s for s in signs if t < s < t + took), t + took]
        longest = max(b - a for a, b in zip(within, within[1:]))
        say(len(within) > 20 and longest < 0.5, f"and holds the loop up at no time: {len(within) - 2} signs of life meanwhile, {longest * 1000:.0f} ms apart at the most (T2425)")

        # Ends in a row, and its end with the method. (The one that was started after it says its number first: it has a
        # second to leave, and on a busy machine it said it behind the next one, whose number was looked for.)
        assert hc.wait_for(lambda: len(started()) == told + 2, 5, 0.005), started()
        starts, r = begins(), []
        for _ in range(3):
            r += types(A)
            pid = started()[-1]["pid"]
            os.kill(pid, signal.SIGKILL)
            hc.wait_for(lambda: is_gone(pid) and (not method()["on"] or method()["is_ready"]), 5, 0.005)
            time.sleep(0.05)
            r += heard()
        now = method()
        r += types(A)
        say(not now["on"] and now["starts"] == starts + 2 and r == ["[A]", "A"] * 3 + ["+30", "-30"] and not os.path.exists(line),
            f"the third end within a minute is the last, and the keys are the app's: {r}, {now}")
        begins()
        pid = started()[-1]["pid"]
        method(on=False)
        gone = hc.wait_for(lambda: is_gone(pid), 2, 0.005)
        say(gone and not os.path.exists(line), "turned off, its program ends and nothing of it is left")

        log.flush()
        with open(log.name) as f:
            text = f.read()
        ends = text.count("the typing method has ended")
        say("quokka" not in text and ends > 5, f"the log has its ends ({ends}) and nothing of what it sent")
    finally:
        if a is not None:
            a.close()
        hc.stop(comp, log)
