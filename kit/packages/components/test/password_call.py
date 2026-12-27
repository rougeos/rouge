#!/usr/bin/env python3
"""A call that takes passwords (D248; docs/proposals/password-field.md, section 3), with real keys in
test/app/passwordCall.tsx and a stand-in for the accounts service, whose socket only the checks' build of
the native module can be told (KIT_TEST_PASSWORD_SOCKET).

- `message`: one message, whole, with what is in the fields and the other parameters as they are;
- `done`: the call's end and its value; the fields are empty then, the repeated one too;
- `stays`: after a refusal the text stays, and the app has the reason, the field and the seconds;
- `not-known`: the service says so, or closes with no answer; also when the app stops waiting;
- `early`: a refusal of a service that closes before it reads;
- `full`: a service whose queue is full is asked again for a second, and is then busy;
- `nothing`: a field is empty, the two are not the same at the moment of sending, though they were when the app
  looked, a password is given as a text, the call is not on the list, or there is no service: nothing goes out;
- `waits`: an answer after more than the ten seconds that other calls have;
- `closed`: with the page closed the call goes on, and the app hears of its end;
- `memory`: once a call has gone out its message is nowhere in the program's memory, with the fields still
  there, and once they have closed nor is the text. The control, in each search: it finds a word typed in an
  ordinary field.

    python3 packages/components/test/password_call.py   # Linux, after building test/app/passwordCall.tsx

Exit status: the number of failures."""
import base64, json, os, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from password import scan  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "passwordCall.mjs")
NAME = "com.rougeos.Accounts"
# Made up.
PLAIN, CURRENT, SECRET = "wqzjxkvbyhgf", "hgtrnbvcfdsz", "mzkqvwpxjrtu"
DONE = {"parameters": {"revision": 8}}


def b64(text):
    return base64.b64encode(text.encode()).decode()


def refused(**parameters):
    return {"error": f"{NAME}.Refused", "parameters": parameters}


class Service:
    """The stand-in. `answer` is what it says to each call: None closes without a word. `is_early`: it says so
    and closes with nothing read. `is_held`: it waits for `let_go`."""

    def __init__(self, path):
        self.path, self.calls = path, []
        self.answer, self.is_early, self.is_held = DONE, False, False
        self.go = threading.Event()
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
                        break
                    call += piece
                if not call:
                    return
                self.calls.append(call)
                if self.is_held:
                    self.go.wait(30)
                    self.go.clear()
            if self.answer is not None:
                try:
                    caller.sendall(json.dumps(self.answer).encode() + b"\0")
                except OSError:
                    pass

    def let_go(self):
        self.go.set()


def is_out(a, name, want, tries=20):
    return wait_for(lambda: out(a, name) == want, tries=tries)


def fill(a, current=CURRENT, new=SECRET, again=SECRET):
    for id, text in (("current", current), ("next", new), ("again", again)):
        click(a, id)
        key("ctrl+a", "BackSpace")
        if text:
            typed(text)
    said = "filled" if current else "empty", "filled" if new else "empty", ("filled same" if new == again else "filled") if again else "empty"
    assert is_out(a, "fields", ", ".join(said)), ("not filled", out(a, "fields"))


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


def calls(a, service):
    fill(a)
    end = ended(a, pressed(a, "do-change"))
    want = {"method": f"{NAME}.SetPassword", "parameters": {"password": b64(CURRENT), "new_password": b64(SECRET), "revision": 7}}
    texts = [call[:-1].decode() for call in service.calls]
    check("password-call.message", len(texts) == 1 and json.loads(texts[0]) == want and service.calls[0].count(b"\0") == 1, texts)
    ok = is_out(a, "fields", "empty, empty, empty")
    check("password-call.done.and-the-fields-are-empty", end == {"kind": "done", "revision": 8} and ok, (end, out(a, "fields")))
    fill(a)
    service.answer = refused(reason="early", seconds=5)
    end = ended(a, pressed(a, "do-change"))
    check("password-call.stays.with-the-reason-and-the-seconds",
          end == {"kind": "refused", "reason": "early", "seconds": 5} and out(a, "fields") == "filled, filled, filled same", (end, out(a, "fields")))
    service.answer = refused(reason="value", field="new_password")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.stays.with-the-field-by-our-name", end == {"kind": "refused", "reason": "value", "field": "newPassword"}, end)
    service.answer = {"error": f"{NAME}.NotKnown", "parameters": {}}
    end = ended(a, pressed(a, "do-change"))
    service.answer = None
    silent = ended(a, pressed(a, "do-change"))
    check("password-call.not-known.said-or-closed", end == silent == {"kind": "notKnown"}, (end, silent))
    service.is_held = True
    a.inspect.act("do-change")
    wait_for(lambda: len(service.calls) == 6)
    end = ended(a, lambda: a.inspect.act("do-stop"))
    service.let_go()
    check("password-call.not-known.the-app-stops-waiting", len(service.calls) == 6 and end == {"kind": "notKnown"}, (len(service.calls), end))
    service.is_held = False
    service.answer = DONE
    before = len(service.calls)
    end = ended(a, pressed(a, "do-remove"))
    got = json.loads(service.calls[-1][:-1])
    want = {"method": f"{NAME}.RemoveOwn", "parameters": {"password": b64(CURRENT), "revision": 7}}
    check("password-call.done.another-call-empties-its-own-field",
          len(service.calls) == before + 1 and got == want and end == {"kind": "done"} and is_out(a, "fields", "empty, filled, filled same"),
          (got, end, out(a, "fields")))


def early(a, service):
    fill(a)
    service.is_early, service.answer = True, refused(reason="not_allowed")
    ends = [ended(a, pressed(a, "do-change")) for _ in range(20)]
    check("password-call.early.a-refusal-is-heard-20-times", ends == [{"kind": "refused", "reason": "notAllowed"}] * 20, [e for e in ends if e != ends[0]] or ends[0])
    service.is_early, service.answer = False, DONE


def full(a, service):
    service.close()
    service.calls.clear()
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
    began = time.monotonic()
    end = ended(a, pressed(a, "do-change"))
    took = time.monotonic() - began
    check("password-call.full.busy-after-a-second", end == {"kind": "refused", "reason": "busy"} and took > 0.9 and out(a, "fields") == "filled, filled, filled same", (end, f"{took:.1f} s", out(a, "fields")))
    threading.Timer(0.4, service.serve).start()
    end = ended(a, pressed(a, "do-change"))
    check("password-call.full.asked-again-and-once", end == {"kind": "done", "revision": 8} and len(service.calls) == 1, (end, len(service.calls)))
    for s in held:
        s.close()
    service.close()
    service.open()


def nothing(a, service):
    service.calls.clear()
    a.inspect.act("do-slow")
    is_out(a, "slow", "yes")
    fill(a)
    end = ended(a, lambda: key("Return"))
    ok = end == {"kind": "done", "revision": 8} and len(service.calls) == 1
    check("password-call.nothing.control-return-sends", ok, (end, len(service.calls)))
    fill(a)
    # Into the last field, which had Return: the app has looked at the two, and calls a second after.
    end = ended(a, lambda: (key("Return"), typed("j")))
    check("password-call.nothing.a-letter-typed-after-return", end == {"kind": "refused", "reason": "notSame"} and out(a, "fields") == "filled, filled, filled", (end, out(a, "fields")))
    a.inspect.act("do-slow")
    is_out(a, "slow", "no")
    fill(a, current="")
    end = ended(a, pressed(a, "do-change"))
    check("password-call.nothing.an-empty-field", end == {"kind": "refused", "reason": "noPassword"}, end)
    fill(a)
    click(a, "plain")
    key("ctrl+a")
    typed(PLAIN)
    is_out(a, "plain", str(len(PLAIN)))
    end = ended(a, pressed(a, "do-give-a-text"))
    check("password-call.nothing.a-password-given-as-a-text", str(end).startswith("mistake: ") and "`password` is a password" in end and PLAIN[:4] not in end, end)
    end = ended(a, pressed(a, "do-call-another"))
    check("password-call.nothing.a-call-that-is-not-on-the-list", str(end).startswith("mistake: ") and "takes no password" in end, end)
    check("password-call.nothing.has-gone-out", len(service.calls) == 1 and out(a, "fields") == "filled, filled, filled same", (len(service.calls), out(a, "fields")))
    service.close()
    end = ended(a, pressed(a, "do-change"))
    service.open()
    check("password-call.nothing.no-service", end == {"kind": "refused", "reason": "noService"}, end)


def waits(a, service):
    fill(a)
    service.calls.clear()
    service.is_held = True
    a.inspect.act("do-change")
    ok = is_out(a, "asking", "yes") and wait_for(lambda: len(service.calls) == 1)
    time.sleep(11)
    seen = out(a, "asking")
    end = ended(a, service.let_go)
    check("password-call.waits.eleven-seconds", ok and seen == "yes" and end == {"kind": "done", "revision": 8} and len(service.calls) == 1, (seen, end))
    service.is_held = False


def memory(a, service):
    words = {"plain": PLAIN, "secret": SECRET, "sent": b64(SECRET)}
    service.calls.clear()
    click(a, "plain")
    key("ctrl+a")
    typed(PLAIN)
    fill(a)
    service.answer = refused(reason="wrong", seconds=1)
    end = ended(a, pressed(a, "do-change"))
    a.inspect.idle(5)
    found, size = scan(a.p.pid, words)
    ok = end == {"kind": "refused", "reason": "wrong", "seconds": 1} and len(service.calls) == 1 and found["plain"] > 0
    check("password-call.memory.control-it-was-sent-and-the-search-finds-a-word", ok, (end, len(service.calls), found, f"{size >> 20} MB"))
    check("password-call.memory.the-message-is-nowhere-once-sent", ok and found["sent"] == 0 and found["secret"] > 0, found)
    # The page closes with a call under way.
    service.answer, service.is_held = DONE, True
    a.inspect.act("do-change")
    wait_for(lambda: len(service.calls) == 2)
    a.inspect.act("do-close")
    is_out(a, "open", "no")
    a.inspect.idle(5)
    found, _ = scan(a.p.pid, words)
    check("password-call.closed.nothing-is-left-of-either", len(service.calls) == 2 and found["sent"] == found["secret"] == 0 and found["plain"] > 0, found)
    seen = out(a, "asking")
    end = ended(a, service.let_go)
    check("password-call.closed.the-call-goes-on", seen == "yes" and end == {"kind": "done", "revision": 8}, (seen, end))
    service.is_held = False


def main():
    with tempfile.TemporaryDirectory(prefix="kit-") as folder:
        service = Service(os.path.join(folder, "s"))
        a = App(bundle=BUNDLE, size="800x600", n=0, painter="cpu", env={"KIT_TEST_PASSWORD_SOCKET": service.path})
        try:
            a.wait_first_frame(30)
            a.wait_sockets()
            a.inspect.idle(5)
            for part in (calls, early, full, nothing, waits, memory):
                part(a, service)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check("password-call.ran-to-its-end", False, repr(e))
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
