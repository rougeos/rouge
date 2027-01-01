#!/usr/bin/env python3
"""A call that takes passwords (D248; docs/proposals/password-field.md, section 3), with real keys in
test/app/passwordCall.tsx and a stand-in for the accounts service, whose socket only the checks' build of
the native module can be told (KIT_TEST_PASSWORD_SOCKET).

- `message`: one message, whole, with what is in the fields and the other parameters as they are: the
  service's own example (os/accounts/examples.jsonl);
- `ends`: every end that the service's examples have, as the app has it;
- `done`: the fields are empty then, the repeated one too; not those of a page that was opened again since;
- `stays`: after a refusal the text stays;
- `not-known`: the service closes with no answer, before it reads or after; or the app stops waiting;
- `early`: a refusal of a service that closes before it reads;
- `full`: a service whose queue is full is busy at once, and what is typed does not go out later by itself;
- `order`: a letter typed into any of the fields while the app works on Return is not in what it sends: the
  framework gives keys to a field in the order of the app's answers (docs/threads.md). It goes in afterwards,
  where it was typed;
- `nothing`: a field is empty, the two are not the same and the app did not look, nothing repeats the new
  password, two fields have one handle or had, a password is given as a text, the call is not on the list, or
  there is no service: nothing goes out, whole or in part;
- `waits`: an answer after more than the ten seconds that other calls have;
- `closed`: with the page closed the call goes on, and the app hears of its end;
- `memory`: once a call has gone out its message is nowhere in the program's memory, with the fields still
  there, and once they have closed nor is any text. The control, in each search: it finds a word typed in an
  ordinary field.

    python3 packages/components/test/password_call.py   # Linux, after building test/app/passwordCall.tsx

Exit status: the number of failures."""
import base64, json, os, select, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from password import scan  # noqa: E402
from reading import node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "passwordCall.mjs")
NAME = "com.rougeos.Accounts"
# Made up.
PLAIN, CURRENT, SECRET = "wqzjxkvbyhgf", "hgtrnbvcfdsz", "mzkqvwpxjrtu"
DONE = {"parameters": {"revision": 8}}
with open(os.path.join(KIT, "..", "os", "accounts", "examples.jsonl")) as f:
    EXAMPLES = {e["name"]: e for e in map(json.loads, f)}


def b64(text):
    return base64.b64encode(text.encode()).decode()


def refused(**parameters):
    return {"error": f"{NAME}.Refused", "parameters": parameters}


class Service:
    """The stand-in. `answer` is what it says to each call: None closes without a word. `is_early`: it says so
    and closes with nothing read. `is_held`: it waits for `let_go`, or for the caller to go (`left`). `parts`:
    what came of a call that was not whole."""

    def __init__(self, path):
        self.path, self.calls, self.parts = path, [], []
        self.answer, self.is_early, self.is_held = DONE, False, False
        self.go, self.left = threading.Event(), 0
        self.listener = None
        self.open()

    def open(self, queue=8, serves=True):
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(self.path)
        self.listener.listen(queue)
        if serves:
            self.serve()

    def serve(self):
        threading.Thread(target=self.run, args=(self.listener,), daemon=True).start()

    def close(self):
        # A thread that waits in accept() keeps the socket: it is woken and leaves.
        self.listener.shutdown(socket.SHUT_RDWR)
        self.listener.close()
        os.unlink(self.path)

    def run(self, listener):
        while True:
            try:
                caller, _ = listener.accept()
            except OSError:
                return
            threading.Thread(target=self.take, args=(caller,), daemon=True).start()

    def take(self, caller):
        with caller:
            if not self.is_early:
                call = b""
                while not call.endswith(b"\0"):
                    piece = caller.recv(65536)
                    if not piece:
                        if call:
                            self.parts.append(call)
                        return  # Nothing came, or not a whole call: that has no answer.
                    call += piece
                self.calls.append(call)
                if self.is_held:
                    while not self.go.wait(0.05):
                        if select.select([caller], [], [], 0)[0]:
                            self.left += 1
                            return
                    self.go.clear()
            if self.answer is not None:
                try:
                    caller.sendall(json.dumps(self.answer).encode() + b"\0")
                except OSError:
                    pass

    def hold(self):
        self.go.clear()
        self.is_held = True

    def let_go(self):
        self.go.set()

    def came(self):
        """All that has gone out since `forget`: whole calls and parts of one."""
        return self.calls + self.parts

    def forget(self):
        self.calls.clear()
        self.parts.clear()


def is_out(a, name, want, tries=20):
    return wait_for(lambda: out(a, name) == want, tries=tries)


def reach(is_there, *what):
    """What the next step needs. Without it the run ends, as a failure."""
    assert is_there, what


def turn(a, name, want):
    """Presses the button of a readout that says yes or no."""
    a.inspect.act(f"do-{name}")
    reach(is_out(a, name, want), name, out(a, name))


def fill(a, current=CURRENT, new=SECRET, again=SECRET):
    for id, text in (("current", current), ("next", new), ("again", again)):
        click(a, id)
        key("ctrl+a", "BackSpace")
        if text:
            typed(text)
    said = "filled" if current else "empty", "filled" if new else "empty", ("filled same" if new == again else "filled") if again else "empty"
    reach(is_out(a, "fields", ", ".join(said)), "not filled", out(a, "fields"))


def pressed(a, id):
    return lambda: a.inspect.act(id)


def ended(a, act, tries=20):
    """What the app has of the call that `act` makes or lets end: an object, or a text when it is none."""
    before = int(out(a, "ends"))
    act()
    if not wait_for(lambda: int(out(a, "ends")) == before + 1, tries=tries):
        return f"{out(a, 'ends')} ends after {before}"
    said = out(a, "end")
    try:
        return json.loads(said)
    except (TypeError, ValueError):
        return said


def expected(answer):
    """What the app has of an answer to `SetPassword`: the reasons and the parameters by our names."""
    said = answer.get("parameters", {})
    kind = answer.get("error", "").removeprefix(f"{NAME}.")
    if kind in ("", "NotKnown"):
        return {"kind": "notKnown"} if kind else {"kind": "done", "revision": said["revision"]}

    def by_our_names(text):
        first, *rest = text.split("_")
        return first + "".join(word.capitalize() for word in rest)

    ours = {"NotYet": "notYet", "BadRequest": "other"}
    end = {"kind": "refused", "reason": ours.get(kind) or by_our_names(said.get("reason", ""))}
    if "field" in said:
        # The names that are not the service's in camel case (`NAMES`, system/src/accountsService.ts).
        others = {
            "account": "id",
            "name": "signInName",
            "app_data_changes": "hasAppDataChanges",
            "signed_in": "isSignedIn",
            "administrator": "isAdministrator",
            "personal_setup": "isPersonalSetupDue",
        }
        end["field"] = others.get(said["field"]) or by_our_names(said["field"])
    if "account" in said:
        end["accountId"] = said["account"]
    return end | ({"seconds": said["seconds"]} if "seconds" in said else {})


def calls(a, service):
    want = EXAMPLES["set-password"]["request"]
    current, new = (base64.b64decode(want["parameters"][name]).decode() for name in ("password", "new_password"))
    fill(a, current, new, new)
    service.answer = EXAMPLES["set-password-done"]["answer"]
    end = ended(a, pressed(a, "do-change"))
    texts = [call[:-1].decode() for call in service.calls]
    check("password-call.message.is-the-service's-own-example", len(texts) == 1 and json.loads(texts[0]) == want and service.calls[0].count(b"\0") == 1, texts)
    ok = is_out(a, "fields", "empty, empty, empty")
    check("password-call.done.and-the-fields-are-empty", end == {"kind": "done", "revision": 8} and ok, (end, out(a, "fields")))
    fill(a)
    answers = {name: e["answer"] for name, e in EXAMPLES.items() if "error" in e.get("answer", {})}
    wrong = {}
    for name, service.answer in answers.items():
        end = ended(a, pressed(a, "do-change"))
        if end != expected(service.answer):
            wrong[name] = end
    kinds = {answer["error"].rsplit(".", 1)[1] for answer in answers.values()}
    check("password-call.ends.each-as-the-service's-examples", not wrong and kinds == {"Refused", "NotKnown", "NotYet", "BadRequest"}, wrong or (len(answers), sorted(kinds)))
    check("password-call.stays.after-each-of-them", out(a, "fields") == "filled, filled, filled same", out(a, "fields"))
    service.answer = {"error": f"{NAME}.Later", "parameters": {"reason": "wrong"}}
    later = ended(a, pressed(a, "do-change"))
    service.answer = refused(reason="later")
    reason = ended(a, pressed(a, "do-change"))
    check("password-call.ends.of-a-later-service", later == {"kind": "notKnown"} and reason == {"kind": "refused", "reason": "other"}, (later, reason))
    service.answer = None
    end = ended(a, pressed(a, "do-change"))
    check("password-call.not-known.closed-without-an-answer", end == {"kind": "notKnown"}, end)
    service.hold()
    before = len(service.calls)
    a.inspect.act("do-change")
    reach(wait_for(lambda: len(service.calls) == before + 1), "no call")
    end = ended(a, lambda: a.inspect.act("do-stop"))
    gone = wait_for(lambda: service.left == 1)
    if not gone:
        service.let_go()
    check("password-call.not-known.the-app-stops-waiting-and-closes", len(service.calls) == before + 1 and gone and end == {"kind": "notKnown"}, (len(service.calls) - before, gone, end))
    service.is_held = False
    service.answer = EXAMPLES["remove-own-begun"]["answer"]
    before = len(service.calls)
    end = ended(a, pressed(a, "do-remove"))
    got = json.loads(service.calls[-1][:-1])
    want = {"method": f"{NAME}.RemoveOwn", "parameters": {"password": b64(CURRENT), "revision": 7}}
    check("password-call.done.another-call-empties-its-own-field",
          len(service.calls) == before + 1 and got == want and end == {"kind": "done"} and is_out(a, "fields", "empty, filled, filled same"),
          (got, end, out(a, "fields")))
    service.answer = DONE


def early(a, service):
    fill(a)
    service.is_early, service.answer = True, refused(reason="not_allowed")
    ends = [ended(a, pressed(a, "do-change")) for _ in range(20)]
    check("password-call.early.a-refusal-is-heard-20-times", ends == [{"kind": "refused", "reason": "notAllowed"}] * 20, [e for e in ends if e != ends[0]] or ends[0])
    # As a person's fifth connection at once is closed.
    service.answer = None
    ends = [ended(a, pressed(a, "do-change")) for _ in range(20)]
    check("password-call.not-known.closed-before-it-reads-20-times", ends == [{"kind": "notKnown"}] * 20, [e for e in ends if e != ends[0]] or ends[0])
    service.is_early, service.answer = False, DONE


def full(a, service):
    service.close()
    service.forget()
    service.open(queue=0, serves=False)
    held = []
    while True:
        s = socket.socket(socket.AF_UNIX)
        s.setblocking(False)
        try:
            s.connect(service.path)
        except BlockingIOError:
            break
        held.append(s)
    fill(a)
    # There is room again before a second attempt would give up.
    threading.Timer(0.4, service.serve).start()
    end = ended(a, pressed(a, "do-change"))
    took = int(out(a, "took"))
    check("password-call.full.busy-at-once", end == {"kind": "refused", "reason": "busy"} and took < 400 and out(a, "fields") == "filled, filled, filled same", (end, f"{took} ms", out(a, "fields")))
    time.sleep(1.5)
    check("password-call.full.nothing-goes-out-by-itself", service.came() == [], len(service.came()))
    end = ended(a, pressed(a, "do-change"))
    check("password-call.full.the-next-press-does", end == {"kind": "done", "revision": 8} and len(service.calls) == len(service.came()) == 1, (end, len(service.came())))
    for s in held:
        s.close()
    service.close()
    service.open()


def sent(service):
    """The two passwords of each call, as they were typed."""
    both = [json.loads(call[:-1])["parameters"] for call in service.calls]
    return [[base64.b64decode(p[name]).decode() for name in ("password", "new_password")] for p in both]


def order(a, service):
    service.answer = refused(reason="wrong", seconds=0)
    turn(a, "slow", "yes")
    # The keyboard is in the last field, where Return is pressed. `other`: the way to the one that has to be the same.
    for id, back, after, other, then in (
        ("again", 0, "filled, filled, filled", "shift+Tab", [CURRENT, SECRET + "j"]),
        ("next", 1, "filled, filled, filled", "Tab", [CURRENT, SECRET + "j"]),
        ("current", 2, "filled, filled, filled same", None, [CURRENT + "j", SECRET]),
    ):
        service.forget()
        fill(a)
        end = ended(a, lambda: (key("Return", *["shift+Tab"] * back), typed("j")))
        ok = end == {"kind": "refused", "reason": "wrong", "seconds": 0} and sent(service) == [[CURRENT, SECRET]] and is_out(a, "fields", after)
        check(f"password-call.order.a-letter-after-return-in-{id}-is-not-in-what-return-sends", ok, (end, sent(service), out(a, "fields")))
        # The letter waited, and went in there: the new password goes out only if the other one has it from here.
        a.inspect.idle(5)
        if other:
            key(other)
            typed("j")
            is_out(a, "fields", "filled, filled, filled same")
        ended(a, pressed(a, "do-change"))
        check(f"password-call.order.the-letter-in-{id}-is-in-what-the-next-press-sends", sent(service)[1:] == [then], sent(service))
    turn(a, "slow", "no")
    service.answer = DONE


def nothing(a, service):
    service.forget()
    fill(a, again=SECRET + "j")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.two-that-are-not-the-same", end == {"kind": "refused", "reason": "notSame"}, end)
    fill(a, current="")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.an-empty-field", end == {"kind": "refused", "reason": "noPassword"}, end)
    fill(a)
    turn(a, "alone", "yes")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.a-new-one-that-nothing-repeats", end == {"kind": "refused", "reason": "notSame"} and out(a, "fields") == "filled, filled, empty", (end, out(a, "fields")))
    turn(a, "alone", "no")
    fill(a)
    # The newer field takes the handle for good, and the text of the one before is gone.
    turn(a, "twice", "yes")
    ok = wait_for(lambda: "empty" in (node(a, "current").get("states") or []))
    for id in ("current", "twice"):
        click(a, id)
        typed(CURRENT)
    ok = ok and is_out(a, "fields", "filled, filled, filled same")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.two-fields-with-one-handle", ok and end == {"kind": "refused", "reason": "noPassword"}, (ok, end, out(a, "fields")))
    turn(a, "twice", "no")
    end = ended(a, pressed(a, "do-change"))
    states = node(a, "current").get("states") or []
    check("password-call.nothing.the-newer-one-has-left", end == {"kind": "refused", "reason": "noPassword"} and "filled" in states and is_out(a, "fields", "empty, filled, filled same"), (end, states, out(a, "fields")))
    turn(a, "open", "no")
    turn(a, "open", "yes")
    # The same with the field that repeats the new one: what the handle does not have confirms nothing.
    fill(a)
    turn(a, "again-twice", "yes")
    ok = wait_for(lambda: "empty" in (node(a, "again").get("states") or []))
    for id in ("again", "again-twice"):
        click(a, id)
        typed(SECRET)
    ok = ok and is_out(a, "fields", "filled, filled, filled same")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.two-that-repeat-with-one-handle", ok and end == {"kind": "refused", "reason": "noPassword"}, (ok, end, out(a, "fields")))
    turn(a, "again-twice", "no")
    end = ended(a, pressed(a, "do-change"))
    states = node(a, "again").get("states") or []
    check("password-call.nothing.the-newer-one-that-repeats-has-left", end == {"kind": "refused", "reason": "noPassword"} and "filled" in states and is_out(a, "fields", "filled, filled, empty"), (end, states, out(a, "fields")))
    turn(a, "open", "no")
    turn(a, "open", "yes")
    fill(a)
    click(a, "plain")
    key("ctrl+a")
    typed(PLAIN)
    reach(is_out(a, "plain", str(len(PLAIN))), "not typed", out(a, "plain"))
    end = ended(a, pressed(a, "do-give-a-text"))
    check("password-call.nothing.a-password-given-as-a-text", str(end).startswith("mistake: ") and "`password` is a password" in end and PLAIN[:4] not in end, end)
    end = ended(a, pressed(a, "do-call-another"))
    check("password-call.nothing.a-call-that-is-not-on-the-list", str(end).startswith("mistake: ") and "takes no password" in end, end)
    check("password-call.nothing.has-gone-out", service.came() == [] and out(a, "fields") == "filled, filled, filled same", (len(service.came()), out(a, "fields")))
    service.close()
    end = ended(a, pressed(a, "do-change"))
    service.open()
    check("password-call.nothing.no-service", end == {"kind": "refused", "reason": "noService"}, end)


def waits(a, service):
    fill(a)
    service.forget()
    service.hold()
    a.inspect.act("do-change")
    ok = is_out(a, "asking", "yes") and wait_for(lambda: len(service.calls) == 1)
    time.sleep(11)
    seen = out(a, "asking")
    end = ended(a, service.let_go)
    check("password-call.waits.eleven-seconds", ok and seen == "yes" and end == {"kind": "done", "revision": 8} and len(service.calls) == 1, (seen, end))
    # The page closes, opens again, and is typed in before the end comes.
    fill(a)
    service.hold()
    a.inspect.act("do-change")
    reach(wait_for(lambda: len(service.calls) == 2), "no call")
    turn(a, "open", "no")
    turn(a, "open", "yes")
    fill(a)
    end = ended(a, service.let_go)
    a.inspect.idle(5)
    check("password-call.done.not-what-was-typed-in-a-page-opened-since", end == {"kind": "done", "revision": 8} and out(a, "fields") == "filled, filled, filled same", (end, out(a, "fields")))
    service.is_held = False


def memory(a, service):
    words = {"plain": PLAIN, "current": CURRENT, "secret": SECRET, "sent current": b64(CURRENT), "sent secret": b64(SECRET)}
    service.forget()
    click(a, "plain")
    key("ctrl+a")
    typed(PLAIN)
    fill(a)
    service.answer = refused(reason="wrong", seconds=1)
    end = ended(a, pressed(a, "do-change"))
    a.inspect.idle(5)
    found, size = scan(a.p.pid, words)
    ok = end == {"kind": "refused", "reason": "wrong", "seconds": 1} and sent(service) == [[CURRENT, SECRET]] and found["plain"] > 0
    check("password-call.memory.control-both-were-sent-and-the-search-finds-a-word", ok, (end, sent(service), found, f"{size >> 20} MB"))
    check("password-call.memory.the-message-is-nowhere-once-sent", ok and found["sent current"] == found["sent secret"] == 0 and found["current"] > 0 and found["secret"] > 0, found)
    # The page closes with a call under way.
    service.answer = DONE
    service.hold()
    a.inspect.act("do-change")
    reach(wait_for(lambda: len(service.calls) == 2), "no call")
    turn(a, "open", "no")
    a.inspect.idle(5)
    found, _ = scan(a.p.pid, words)
    left = {name: n for name, n in found.items() if not name.startswith("plain")}
    check("password-call.closed.nothing-is-left-of-either", sent(service) == [[CURRENT, SECRET]] * 2 and not any(left.values()) and found["plain"] > 0, found)
    seen = out(a, "asking")
    end = ended(a, service.let_go)
    check("password-call.closed.the-call-goes-on", seen == "yes" and end == {"kind": "done", "revision": 8}, (seen, end))
    service.is_held = False


def main():
    with tempfile.TemporaryDirectory(prefix="kit-") as folder:
        service = Service(os.path.join(folder, "s"))
        a = App(bundle=BUNDLE, size="900x760", n=0, painter="cpu", env={"KIT_TEST_PASSWORD_SOCKET": service.path})
        try:
            a.wait_first_frame(30)
            a.wait_sockets()
            a.inspect.idle(5)
            for part in (calls, early, full, order, nothing, waits, memory):
                part(a, service)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check("password-call.ran-to-its-end", False, repr(e))
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
