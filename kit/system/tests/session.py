"""The helper's session family against a stand-in login service on a private bus (T2200).

    python3 tests/session.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper and kit-system-fake-computer (cargo's release folder). The
control groups of the lines' processes are a file (KIT_FAKE_GROUPS). Prints one PASS or FAIL line a
case, and exits non-zero on any FAIL.
"""
import json, os, select, subprocess, sys, tempfile, time

target = sys.argv[1]
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} session.{name}{': ' + str(detail) if detail else ''}", flush=True)
    failed += not ok


class Lines:
    """A process's lines, in and out."""

    def __init__(self, args, env):
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.fd, self.buf = self.proc.stdout.fileno(), b""

    def next(self, timeout=10.0):
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.fd], [], [], left)[0]:
                return None
            chunk = os.read(self.fd, 65536)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return line.decode()

    def rest(self, quiet):
        """Every line until none comes for `quiet` seconds."""
        lines = []
        while (line := self.next(quiet)) is not None:
            lines.append(line)
        return lines

    def say(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()


state = tempfile.mkdtemp(prefix="t2200-session-")
address = f"unix:path={state}/bus"
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address={address}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
uid = os.getuid()
own = f"/user.slice/user-{uid}.slice/user@{uid}.service/app.slice"
groups = os.path.join(state, "groups")
with open(groups, "w") as f:
    # 11 and 12 are one app's processes, 21 another's, 31 a program's in a login session.
    f.write(f"11 {own}/app-org.example.Files.service\n12 {own}/app-org.example.Files.service\n"
            f"21 {own}/app-org.example.Mail@1.service\n31 /user.slice/user-{uid}.slice/session-2.scope\n")
env = dict(os.environ, DBUS_SYSTEM_BUS_ADDRESS=address, DBUS_SESSION_BUS_ADDRESS=address, MALLOC_ARENA_MAX="2",
           KIT_FAKE_UNITS=state, KIT_FAKE_GROUPS=groups)


def line(why, pid, what="shutdown", mode="block-weak", user=uid):
    return [what, "a name of the line's own", why, mode, user, pid]


fake = Lines([os.path.join(target, "kit-system-fake-computer")], env)
assert fake.next() == "fake-computer: ready", "the stand-ins did not start"
seen = []


def command(message):
    fake.say(message)
    while (got := fake.next()) != "fake-computer: set":
        assert got is not None, "the stand-ins do not answer"
        seen.append(got)


helper = Lines([os.path.join(target, "kit-system-fake-helper"), "session"], env)
told = []


def value(expected, timeout=5.0):
    """Whether the helper comes to say `expected`; what it said last."""
    end = time.monotonic() + timeout
    last = None
    while (got := helper.next(max(0, end - time.monotonic()))) is not None:
        told.append(got)
        last = json.loads(got)
        if last.get("value") == expected:
            return True, last
    return False, last


def app(name, *summaries):
    return {"app": name, "summaries": list(summaries)}


NOTHING = {"apps": [], "hasOthers": False}

try:
    report(json.loads(helper.next()) == {"protocol": 1, "family": "session"}, "first-line")
    got = helper.rest(1.5), [l for l in fake.rest(0.2) if l == "read Inhibitors"]
    report(got == ([], []), "nothing-is-read-unwatched", got)

    command({"lines": [line("Copying 214 photos", 11), line("Exporting a film", 12), line("Sending", 21),
                       line("the terminal's secret", 31), line("another account's", 21, user=uid + 1),
                       line("a delay", 11, mode="delay"), line("only sleep", 11, what="sleep")]})
    helper.say({"watch": ["session.unfinishedWork"]})
    both = {"apps": [app("org.example.Files", "Copying 214 photos", "Exporting a film"), app("org.example.Mail", "Sending")], "hasOthers": True}
    ok, last = value(both)
    report(ok, "apps-by-their-process", last)
    report(not any("secret" in l or "name of the line" in l for l in told), "no-other-text-and-no-name-is-passed-on", told)

    command({"lines": [line("Sending", 21)]})
    ok, last = value({"apps": [app("org.example.Mail", "Sending")], "hasOthers": False})
    report(ok, "a-change-is-told", last)

    # Gone between the two readings, process and line.
    command({"lines": [line("Sending", 21), line("gone", 99)], "then": [line("Sending", 21)]})
    after = [json.loads(l) for l in helper.rest(2.5)]
    report(after == [], "a-line-that-goes-between-the-readings-is-dropped", after)
    # Its process is gone and the line stays (a child holds it): a program that cannot be told.
    command({"lines": [line("Sending", 21), line("left behind", 99)]})
    ok, last = value({"apps": [app("org.example.Mail", "Sending")], "hasOthers": True})
    report(ok, "a-line-whose-process-is-gone-is-anothers", last)

    command({"lines": []})
    ok, last = value(NOTHING)
    report(ok, "nothing-under-way", last)

    # Alone, so that no line of this person's says "others" for it: a line of this person's after it
    # shows that the list was read while it stood.
    command({"lines": [line("another account's", 21, user=uid + 1)]})
    quiet = helper.rest(2.5)
    command({"lines": [line("another account's", 21, user=uid + 1), line("Sending", 21)]})
    ok, last = value({"apps": [app("org.example.Mail", "Sending")], "hasOthers": False})
    report(quiet == [] and ok, "another-accounts-line-is-not-counted", (quiet, last))
    command({"lines": []})
    value(NOTHING)

    helper.say({"watch": []})
    time.sleep(0.3)
    fake.rest(0.2)
    got = [l for l in fake.rest(2.5) if l == "read Inhibitors"]
    report(got == [], "unwatched-again-nothing-is-read", got)
    helper.say({"watch": ["session.unfinishedWork"]})
    ok, last = value(NOTHING, 2.0)
    report(ok, "watched-again-it-is-said-again", last)
    helper.say({"watch": []})

    answers = []

    def sleep(mode, number):
        command({"mode": mode})
        helper.say({"write": "session.sleep", "id": number, "value": True})
        answers.clear()
        while (got := helper.next()) is not None:
            answers.append(json.loads(got))
            if answers[-1].get("write") == number:
                break
        answer = next((a for a in answers if a.get("write") == number), None)
        calls = [l for l in fake.rest(0.5) if l.startswith("call ")]
        return answer and (answer["result"], answer.get("detail")), calls

    got = sleep("yes", 1)
    report(got == (("done", None), ["call Suspend [false,false]"]), "sleep-asks-no-password", got)
    command({"lines": [line("Burning a disc", 11, what="sleep", mode="block"),
                       line("root's secret", 31, what="sleep", mode="block", user=0), line("Sending", 21),
                       line("a weak one of one's own", 21, what="sleep")]})
    got = sleep("refuse", 2)
    report(got[0] == ("refused", "not allowed here"), "a-refused-sleep", got)
    holders = [a for a in answers if a.get("source") == "session.sleep" and "state" in a]
    report([a.get("value") for a in holders] == [{"apps": [app("org.example.Files", "Burning a disc")], "hasOthers": True}]
           and "secret" not in json.dumps(answers), "what-holds-it-is-said-before-the-answer", answers)
    got = sleep("noReply", 3)
    report(got[0] == ("unknown", None), "a-sleep-with-no-answer", got)
finally:
    helper.proc.kill()
    fake.proc.kill()
    os.kill(bus_pid, 15)

print(f"{'PASS' if not failed else 'FAIL'}: {failed} failed", flush=True)
sys.exit(1 if failed else 0)
