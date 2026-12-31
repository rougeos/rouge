"""The helper's computer family against stand-in services on a private bus (T1780).

    python3 tests/computer.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper and kit-system-fake-computer (cargo's release folder). The
list the base writes after a look at its files is written here, as it writes it. Prints one PASS or
FAIL line a case, and exits non-zero on any FAIL.
"""
import json, os, select, subprocess, sys, tempfile, time

target = sys.argv[1]
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} computer.{name}{': ' + str(detail) if detail else ''}", flush=True)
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


state = tempfile.mkdtemp(prefix="t1780-computer-")
address = f"unix:path={state}/bus"
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address={address}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
folder = os.path.join(state, "run", "rouge-computer")
env = dict(os.environ, DBUS_SYSTEM_BUS_ADDRESS=address, DBUS_SESSION_BUS_ADDRESS=address, MALLOC_ARENA_MAX="2",
           KIT_FAKE_UNITS=state, KIT_FAKE_COMPUTER=folder, KIT_FAKE_COMPUTER_OWNER=str(os.getuid()))

SWISS = {"layout": "ch", "variant": "fr"}
PLAIN = {"layout": "ch", "variant": ""}
GERMAN = {"layout": "de", "variant": ""}


def listed(**kept):
    """The list, as looked at now."""
    os.makedirs(folder, exist_ok=True)
    looked = time.clock_gettime_ns(time.CLOCK_MONOTONIC) // 1000
    with open(folder + "/.new", "w") as f:
        json.dump({"answered": list(kept), "kept": kept, "looked": looked}, f)
    os.rename(folder + "/.new", folder + "/answered.json")


fake = Lines([os.path.join(target, "kit-system-fake-computer")], env)
assert fake.next() == "fake-computer: ready", "the stand-ins did not start"


def command(message):
    fake.say(message)
    while (line := fake.next()) != "fake-computer: set":
        assert line is not None, "the stand-ins do not answer"


def calls(quiet=0.7):
    return [line[5:] for line in fake.rest(quiet) if line.startswith("call ")]


def called(timeout=5.0):
    end = time.monotonic() + timeout
    while (line := fake.next(max(0, end - time.monotonic()))) is not None:
        if line.startswith("call "):
            method, arguments = line[5:].split(" ", 1)
            return method, json.loads(arguments)
    return None


helper = Lines([os.path.join(target, "kit-system-fake-helper"), "computer"], env)
values, answers, states = {}, [], {}


def take(until, timeout=10.0):
    """The helper's lines until `until()`; whether it came."""
    end = time.monotonic() + timeout
    while not until():
        line = helper.next(max(0, end - time.monotonic()))
        if line is None:
            return False
        line = json.loads(line)
        if "write" in line:
            answers.append((line["write"], line["result"]))
        elif "source" in line:
            values[line["source"].split(".")[1]] = line.get("value")
            states[line["source"].split(".")[1]] = line.get("state")
    return True


ids = iter(range(1, 1000))


def write(source, value):
    n = next(ids)
    helper.say({"write": f"computer.{source}", "id": n, "value": value})
    return n


def result(n, timeout=10.0):
    take(lambda: any(i == n for i, _ in answers), timeout)
    return next((r for i, r in answers if i == n), None)


try:
    report(json.loads(helper.next()) == {"protocol": 1, "family": "computer"}, "first-line")
    take(lambda: len(values) == 4)
    report(values.get("keyboard") == {"inForce": SWISS, "kept": {"kind": "unknown"}}
           and values.get("language") == {"inForce": "en_US.UTF-8", "kept": {"kind": "unknown"}}
           and values.get("timeZone") == {"inForce": "Europe/Zurich", "kept": {"kind": "unknown"}}, "no-list", values)

    listed(timeZone="Europe/Zurich")
    ok = take(lambda: values["keyboard"]["kept"] == {"kind": "unanswered"} and values["timeZone"]["kept"]["kind"] == "answered")
    report(ok and values["timeZone"]["kept"] == {"kind": "answered", "value": "Europe/Zurich"}, "unanswered-and-answered", values)

    listed(keyboard=SWISS, timeZone="Europe/Zurich")
    take(lambda: values["keyboard"]["kept"].get("value") == SWISS)
    fake.rest(0.7)
    listed(keyboard=SWISS, timeZone="Europe/Zurich")
    after = fake.rest(1.0)
    report(after == [], "a-look-that-changes-nothing-asks-no-service", after)

    n = write("keyboard", SWISS)
    got = result(n), calls()
    report(got == ("done", []), "kept-and-in-force-is-left-out", got)

    n = write("keyboard", PLAIN)
    sent = called()
    early = result(n, 1.0)
    report(sent == ("SetX11Keyboard", ["ch", "pc105", "", "caps:escape", False, True]), "the-call-keeps-model-and-options", sent)
    listed(keyboard=PLAIN)
    report((early, result(n)) == (None, "done"), "done-only-once-the-list-has-it", (early, answers))
    take(lambda: values["keyboard"]["inForce"] == PLAIN)
    report(values["keyboard"] == {"inForce": PLAIN, "kept": {"kind": "answered", "value": PLAIN}}, "both-follow", values["keyboard"])

    # The service says yes, and what is on the disk stays.
    n = write("keyboard", GERMAN)
    called()
    time.sleep(0.2)
    listed(keyboard=PLAIN)
    started = time.monotonic()
    got = result(n)
    report(got == "notKept" and time.monotonic() - started > 2, "not-kept", got)
    # The one the disk has is chosen again: in force is another, so it is sent.
    n = write("keyboard", PLAIN)
    sent = called()
    # The list has the value already, from a look before this call: no proof of it.
    early = result(n, 1.0)
    listed(keyboard=PLAIN)
    got = sent is not None, early, result(n)
    report(got == (True, None, "done"), "back-to-what-is-kept-is-sent", got)

    n = write("keyboard", GERMAN)
    called()
    got = result(n)
    report(got == "unknown", "no-later-look-is-unknown", got)
    # It is in force and not on the disk: choosing it again is sent.
    n = write("keyboard", GERMAN)
    sent = called(2.0)
    listed(keyboard=GERMAN)
    got = sent is not None, result(n)
    report(got == (True, "done"), "in-force-alone-is-not-left-out", got)

    n = write("language", "fr_CH.UTF-8")
    sent = called()
    listed(keyboard=PLAIN, language="fr_CH.UTF-8")
    got = sent, result(n)
    report(got == (("SetLocale", [["LANG=fr_CH.UTF-8", "LC_TIME=de_CH.UTF-8"], True]), "done"), "language-keeps-the-other-lines", got)

    command({"mode": "refuse"})
    n = write("timeZone", "Etc/UTC")
    got = called(), result(n)
    report(got == (("SetTimezone", ["Etc/UTC", True]), "refused"), "refused", got)

    n = write("timeZone", "../etc")
    got = result(n), calls()
    report(got == ("invalid", []), "invalid", got)

    # One write is out; of those that wait, the newest stays.
    command({"mode": "yes"})
    first = write("keyboard", SWISS)
    called()
    second = write("keyboard", GERMAN)
    third = write("keyboard", PLAIN)
    got = result(second), calls()
    report(got == ("superseded", []), "the-newest-waiting-stays", got)
    listed(keyboard=SWISS, language="fr_CH.UTF-8")
    sent = called()
    listed(keyboard=PLAIN, language="fr_CH.UTF-8")
    got = result(first), sent and sent[1][:3], result(third)
    report(got == ("done", ["ch", "pc105", ""], "done"), "one-after-the-other", got)

    # A call with no answer may still take effect: nothing more goes to that service meanwhile.
    command({"mode": "noReply"})
    n = write("keyboard", GERMAN)
    called()
    got = result(n)
    report(got == "unknown", "no-answer-is-unknown", got)
    command({"mode": "yes"})
    n = write("keyboard", SWISS)
    got = calls(1.5)
    report(got == [], "the-next-waits", got)
    zone = write("timeZone", "Etc/UTC")
    sent = called()
    listed(keyboard=PLAIN, timeZone="Etc/UTC")
    got = sent and sent[0], result(zone)
    report(got == ("SetTimezone", "done"), "the-other-service-does-not-wait", got)
    fake.say({"restart": "locale"})
    sent = called()
    listed(keyboard=SWISS, timeZone="Etc/UTC")
    got = sent and sent[0], result(n)
    report(got == ("SetX11Keyboard", "done"), "until-the-service-has-gone", got)

    # A service that hangs keeps its name: what waits for it is given up, and never sent beside.
    command({"mode": "noReply"})
    n = write("keyboard", GERMAN)
    called()
    result(n)
    command({"mode": "yes"})
    n = write("keyboard", PLAIN)
    started = time.monotonic()
    got = result(n, 40.0), round(time.monotonic() - started), calls()
    report(got[0] == "unavailable" and got[1] >= 29 and got[2] == [], "a-held-write-ends-not-sent", got)

    # The write that got no answer is settled by the list, so that the next ones go.
    command({"mode": "yes"})
    listed(keyboard=GERMAN, language="fr_CH.UTF-8")
    take(lambda: False, 1.0)
    fake.rest(0.7)

    # One read gives no answer: what a call carries over is from one that did.
    command({"late": 1, "signals": 1})
    ok = take(lambda: values["keyboard"]["inForce"] is None, 8.0)
    report(ok, "a-read-with-no-answer-says-nothing-in-force", values["keyboard"])
    time.sleep(1.5)
    fake.rest(0.5)
    n = write("keyboard", SWISS)
    sent = called(8.0)
    report(sent is not None and sent[1][:4] == ["ch", "pc105", "fr", "caps:escape"], "after-it-the-call-carries-what-was-read", sent)
    listed(keyboard=SWISS, language="fr_CH.UTF-8")
    result(n)
    take(lambda: False, 1.0)
    fake.rest(0.7)

    # Neither that read nor the one before the call: not sent.
    command({"late": 2, "signals": 1})
    take(lambda: values["keyboard"]["inForce"] is None, 8.0)
    time.sleep(1.5)
    fake.rest(0.5)
    n = write("language", "de_CH.UTF-8")
    got = result(n, 8.0), calls(1.0)
    report(got == ("unavailable", []), "unread-is-not-sent", got)
    time.sleep(4)
    fake.rest(0.5)
    n = write("language", "de_CH.UTF-8")
    sent = called(8.0)
    report(sent == ("SetLocale", [["LANG=de_CH.UTF-8", "LC_TIME=de_CH.UTF-8"], True]), "and-read-again-keeps-the-lines", sent)
    listed(keyboard=SWISS, language="de_CH.UTF-8")
    result(n)

    take(lambda: False, 1.0)
    fake.rest(1.0)
    command({"signals": 50})
    reads = sum(line == "read Locale" for line in fake.rest(1.5))
    report(1 <= reads <= 2, "fifty-signals-are-one-question-at-a-time", reads)

    take(lambda: False, 1.0)
    got = helper.rest(2.0)
    report(got == [], "quiet-at-rest", got)

    # The computer's name (T2947): a never named one has no static name, which is not an error.
    name = lambda: values.get("name") or {}
    report(name().get("inForce") == "" and name().get("defaultName") == "rouge-d60f"
           and name().get("kept") == {"kind": "unanswered"}, "no-name-yet-and-the-default", values.get("name"))

    n = write("name", "annas-laptop")
    sent = called()
    early = result(n, 1.0)
    listed(keyboard=SWISS, language="de_CH.UTF-8", name="annas-laptop")
    got = sent, early, result(n)
    report(got == (("SetStaticHostname", ["annas-laptop", True]), None, "done"), "a-name-is-done-once-the-list-has-it", got)
    take(lambda: name().get("inForce") == "annas-laptop")
    report(name() == {"inForce": "annas-laptop", "kept": {"kind": "answered", "value": "annas-laptop"}, "defaultName": "rouge-d60f"},
           "the-name-in-force-and-kept", values.get("name"))

    # What the base would move aside is never sent.
    bad = ["", "Anna's laptop", "-a", "a-", "a..b", "a.", "a_b", "r-????", "a" * 64, ("a" * 40) + "." + ("b" * 24)]
    got = [result(write("name", text), 3.0) for text in bad], calls()
    report(got == (["invalid"] * len(bad), []), "not-a-name", got)

    command({"mode": "refuse"})
    n = write("name", "other")
    got = called(), result(n)
    report(got == (("SetStaticHostname", ["other", True]), "refused") and name().get("inForce") == "annas-laptop", "a-name-refused", got)

    # The answer is lost after the change, and no signal comes: the service is read before the end is told.
    command({"mode": "lost"})
    n = write("name", "a" * 63)
    called()
    got = result(n), name().get("inForce")
    report(got == ("unknown", "a" * 63), "after-a-lost-reply-the-service-is-read", got)
    listed(keyboard=SWISS, language="de_CH.UTF-8", name="a" * 63)
    take(lambda: name().get("kept", {}).get("value") == "a" * 63)
    command({"mode": "yes"})
    take(lambda: False, 1.0)
    fake.rest(1.0)
    helper.rest(1.0)

    # The zones the computer accepts (T2961): asked only when watched.
    def zones():
        return states.get("timeZones"), values.get("timeZones")

    def watch(is_watched):
        helper.say({"watch": ["computer.timeZones"] if is_watched else []})

    def asked(quiet=0.7):
        return sum(c.startswith("ListTimezones") for c in calls(quiet))

    def ask(timeout=10.0):
        """One watch from the start: what the source says, and after how long."""
        states.pop("timeZones", None)
        values.pop("timeZones", None)
        watch(True)
        started = time.monotonic()
        take(lambda: "timeZones" in states, timeout)
        got = zones(), time.monotonic() - started
        watch(False)
        return got

    def listed_as(*names):
        return "value", {"kind": "listed", "zones": list(names)}

    failed_list = "value", {"kind": "failed"}

    report("timeZones" not in states, "zones-are-not-asked-unwatched", states.get("timeZones"))

    command({"zonesMode": "refuse"})
    got = ask()[0], asked()
    report(got == (failed_list, 1), "zones-refused-is-failed", got)

    command({"zonesMode": "yes", "zones": []})
    got = ask()[0], asked()
    report(got == (failed_list, 1), "zones-none-is-failed-and-asked-again", got)

    command({"zones": ["", "/etc/passwd", "../x", "a//b", "a b", "x" * 129]})
    got = ask()[0]
    report(got == failed_list, "zones-only-bad-names-is-failed", got)

    command({"timedate": False})
    got = ask()[0], asked()
    report(got == (("noService", None), 0), "zones-no-service", got)
    command({"timedate": True})

    command({"zonesMode": "hang"})
    watch(True)
    states.pop("timeZones", None)
    started = time.monotonic()
    # A choice goes while the list is waited for.
    asking = called()
    zone = write("timeZone", "Etc/UTC")
    sent = called()
    early = "timeZones" in states
    listed(keyboard=SWISS, language="de_CH.UTF-8", name="a" * 63, timeZone="Etc/UTC")
    got = asking and asking[0], sent and sent[0], result(zone), early
    report(got == ("ListTimezones", "SetTimezone", "done", False), "zones-waited-for-holds-up-nothing", got)
    take(lambda: "timeZones" in states, 20.0)
    got = zones(), round(time.monotonic() - started)
    report(got[0] == failed_list and 8 <= got[1] <= 15, "zones-no-answer-is-failed-after-a-limit", got)
    watch(False)
    command({"zonesMode": "yes"})
    fake.rest(0.7)

    # The system's spelling and order; one bad name is dropped and not the list.
    given = ["Europe/Zurich", "Asia/Kolkata", "a//b", "Asia/Calcutta", "Etc/UTC", "Etc/GMT+1", "UTC", "America/Port-au-Prince"]
    command({"zones": given})
    got = ask()[0], asked()
    report(got == (listed_as(*[z for z in given if z != "a//b"]), 1), "zones-as-the-system-has-them", got)
    command({"zones": ["Europe/Paris"]})
    got = ask()[0], asked()
    report(got == (listed_as(*[z for z in given if z != "a//b"]), 0), "zones-are-asked-once", got)

    # UTC in force with no choice, and Etc/UTC chosen.
    command({"zone": "UTC"})
    listed(keyboard=SWISS, language="de_CH.UTF-8", name="a" * 63)
    ok = take(lambda: values["timeZone"] == {"inForce": "UTC", "kept": {"kind": "unanswered"}})
    report(ok, "utc-with-no-choice", values.get("timeZone"))
    n = write("timeZone", "Etc/UTC")
    sent = called()
    listed(keyboard=SWISS, language="de_CH.UTF-8", name="a" * 63, timeZone="Etc/UTC")
    got = sent, result(n)
    report(got == (("SetTimezone", ["Etc/UTC", True]), "done"), "etc-utc-is-chosen", got)

    # A helper of its own each: the list is kept for a helper's life.
    def alone(env):
        other = Lines([os.path.join(target, "kit-system-fake-helper"), "computer"], env)
        other.say({"watch": ["computer.timeZones"]})
        end = time.monotonic() + 15
        try:
            while (line := other.next(max(0, end - time.monotonic()))) is not None:
                line = json.loads(line)
                if line.get("source") == "computer.timeZones":
                    return line.get("state"), line.get("value")
        finally:
            other.proc.stdin.close()
            other.proc.wait(10)

    command({"zones": [f"Zone/N{i}" for i in range(5000)]})
    got = alone(env)
    names = (got[1] or {}).get("zones", []) if got else []
    report(len(names) == 2048 and names[-1] == "Zone/N2047", "zones-are-bounded-in-number", len(names))
    command({"zones": ["x" * 128, "y" * 129]})
    got = alone(env)
    report(got == listed_as("x" * 128), "zones-are-bounded-in-length", got and got[0])
    got = alone(dict(env, DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={state}/none"))
    report(got == ("noService", None), "zones-no-bus", got)
    fake.rest(0.7)
    take(lambda: False, 1.0)

    os.remove(folder + "/answered.json")
    ok = take(lambda: values["keyboard"]["kept"] == {"kind": "unknown"})
    report(ok, "the-list-goes", values["keyboard"])
finally:
    for lines in (helper, fake):
        lines.proc.stdin.close()
        try:
            lines.proc.wait(10)
        except subprocess.TimeoutExpired:
            lines.proc.kill()
    os.kill(bus_pid, 15)

sys.exit(1 if failed else 0)
