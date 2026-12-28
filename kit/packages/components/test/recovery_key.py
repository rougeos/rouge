#!/usr/bin/env python3
"""A recovery key that the framework draws (T1984; docs/proposals/password-field.md, section 4), in
test/app/recoveryKey.tsx against a stand-in for the accounts service.

- `held`: before anything shows it the key is in the program's memory once, the framework's own copy, and
  never as a JavaScript string; `confirm` is refused `notShown` and nothing is sent;
- `clipped`, `sliver`, `paragraph`: in the tree with none of it seen, a part of it, or another text in its
  place, it is not drawn, and `confirm` sends nothing;
- `described`: an app's own description on the key's element is not taken;
- `twice`: with two parts for one key, one that leaves takes nothing;
- `shown`: the part draws it; what a program that looks at the window is told has neither the key nor its
  letters, one by one; `confirm` then goes out on the same connection;
- `wiped`: by `confirm`, `leave`, the signal, the service ending the offer, the part leaving the tree, its
  window closing and the app's code being loaded anew;
- `refused`: a refusal and an answer that is not one give the app no key;
- `given-up`: the app stops waiting before the answer: the connection closes.

    python3 packages/components/test/recovery_key.py   # Linux, after building test/app/recoveryKey.tsx

Pictures of the key in light and in dark are written as recovery-key-light.png and -dark.png.
Exit status: the number of failures."""
import json, os, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, find, results_folder  # noqa: E402
from password import scan  # noqa: E402
from reading import node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "recoveryKey.mjs")
NAME = "com.rougeos.Accounts"

def keys():
    """Keys that are made up, each another."""
    for a in "bcdefghijkln":
        for b in "rtuv":
            yield "-".join([f"v{a}{b}nhdkg"] + ["cbdefghi"] * 7)


class Service:
    """The stand-in: it answers each message of a connection and keeps the connection. `answer`: what it says
    to the next call that asks for a key; None: a new key. `is_held`: it says nothing to that call."""

    def __init__(self, path):
        self.path, self.messages, self.answer, self.is_held, self.closed = path, [], None, False, 0
        self.keys, self.key, self.caller = keys(), None, None
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(path)
        self.listener.listen(8)
        threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        while True:
            caller, _ = self.listener.accept()
            threading.Thread(target=self.take, args=(caller,), daemon=True).start()

    def take(self, caller):
        self.caller, rest = caller, b""
        with caller:
            while True:
                try:
                    piece = caller.recv(65536)
                except OSError:
                    piece = b""
                if not piece:
                    break
                rest += piece
                while b"\0" in rest:
                    message, rest = rest.split(b"\0", 1)
                    method = json.loads(message)["method"].removeprefix(f"{NAME}.")
                    self.messages.append(method)
                    if method == "Confirm":
                        said = {"parameters": {"account": "a", "revision": 8}}
                    elif self.is_held:
                        continue
                    elif self.answer is None:
                        self.key = next(self.keys)
                        said = {"parameters": {"recovery_key": self.key}}
                    else:
                        said = self.answer
                    try:
                        caller.sendall(json.dumps(said).encode() + b"\0")
                    except OSError:
                        pass
        self.closed += 1

    def end(self):
        """As the service ends an offer."""
        self.caller.shutdown(socket.SHUT_RDWR)


def is_out(a, name, want, tries=20):
    return wait_for(lambda: out(a, name) == want, tries=tries)


def ended(a, act):
    before = int(out(a, "ends"))
    a.inspect.act(act)
    assert wait_for(lambda: int(out(a, "ends")) == before + 1), f"no end after {act}"
    return json.loads(out(a, "end"))


def ask(a, service):
    click(a, "current")
    key("ctrl+a", "BackSpace")
    typed("hgtrnbvcfdsz")
    end = ended(a, "do-ask")
    assert end == {"kind": "key"}, end
    a.inspect.idle(5)
    return service.key


def drawn(a, surface=None):
    """`surface`: the first window's name, while there is a second: then it has to be said."""
    a.inspect.act("do-look", surface=surface)
    a.inspect.idle(2, surface=surface)
    if surface is None:
        return out(a, "drawn")
    return (find(a.inspect.call("tree", surface=surface), "out-drawn") or {}).get("label", "")[len("out-drawn="):]


def copies(a, word):
    found, _ = scan(a.p.pid, {"key": word})
    return found["key"], found["key js"]


def says(a, word):
    """Whether what `inspect` says of the window has the key, or its letters one by one."""
    said = json.dumps(a.tree())
    return word[:8] in said or " ".join(word[:8]) in said


def held(a, service):
    word = ask(a, service)
    check("recovery-key.held.once-and-never-a-javascript-string", copies(a, word) == (1, 0), copies(a, word))
    end = ended(a, "do-confirm")
    check("recovery-key.held.confirm-before-it-is-drawn-sends-nothing",
          end == {"kind": "refused", "reason": "notShown"} and service.messages.count("Confirm") == 0, (end, service.messages))


def shown(a, service):
    word = ask(a, service)
    a.inspect.act("do-page")
    ok = wait_for(lambda: node(a, "key").get("label") == "recovery key, shown")
    box = node(a, "key").get("bounds") or [0, 0, 0, 0]
    check("recovery-key.shown.drawn-and-inspect-has-none-of-it", ok and box[2] > 100 and box[3] > 10 and drawn(a) == "yes" and not says(a, word),
          (node(a, "key"), says(a, word)))
    for look in ("light", "dark"):
        a.inspect.call("appearance", dark=look == "dark")
        a.inspect.idle(5)
        a.inspect.snapshot(os.path.join(results_folder(), f"recovery-key-{look}.png"))
    a.inspect.call("appearance", dark=False)
    before = service.closed
    end = ended(a, "do-confirm")
    check("recovery-key.shown.confirm-goes-out-on-the-same-connection",
          end == {"kind": "done", "revision": 8} and service.messages[-2:] == ["Protect", "Confirm"], (end, service.messages[-2:]))
    ok = is_out(a, "forgotten", "yes") and drawn(a) == "no" and wait_for(lambda: service.closed == before + 1)
    check("recovery-key.wiped.by-confirm", ok and node(a, "key").get("label") != "recovery key, shown", (out(a, "forgotten"), node(a, "key")))


def not_drawn(a, service):
    """In the tree, and not on screen whole."""
    for how in ("clipped", "sliver", "paragraph"):
        ask(a, service)
        a.inspect.act(f"do-{how}")
        a.inspect.idle(10)
        was = drawn(a)
        end = ended(a, "do-confirm")
        check(f"recovery-key.{how}.is-not-drawn-and-confirm-sends-nothing",
              was == "no" and end == {"kind": "refused", "reason": "notShown"} and service.messages[-1] == "Protect", (was, end, service.messages[-2:]))
        a.inspect.act(f"do-{how}")
        a.inspect.idle(10)


def described(a, service):
    """A description of the app's own on the key's element does not take the place of the framework's mark."""
    ask(a, service)
    a.inspect.act("do-described")
    a.inspect.idle(10)
    said = node(a, "described")
    check("recovery-key.described.the-app-s-words-take-no-place",
          said.get("label") == "recovery key, shown" and not said.get("description"), said)
    a.inspect.act("do-described")
    a.inspect.idle(10)


def twice(a, service):
    ask(a, service)
    a.inspect.act("do-page")
    a.inspect.act("do-twice")
    a.inspect.idle(10)
    a.inspect.act("do-page")
    a.inspect.idle(10)
    kept = drawn(a), out(a, "forgotten")
    before = service.closed
    a.inspect.act("do-twice")
    a.inspect.idle(10)
    gone = drawn(a)
    check("recovery-key.twice.the-last-part-to-leave-wipes-it", kept == ("yes", "no") and gone == "no", (kept, gone))
    ok = wait_for(lambda: service.closed == before + 1)
    end = ended(a, "do-confirm")
    check("recovery-key.twice.and-the-offer-is-over", ok and end == {"kind": "refused", "reason": "lapsed"} and service.messages[-1] == "Protect", (end, service.messages[-2:]))


def reloaded_while_waiting(a, service):
    service.is_held = True
    click(a, "current")
    key("ctrl+a", "BackSpace")
    typed("hgtrnbvcfdsz")
    before, closed, ends = len(service.messages), service.closed, out(a, "ends")
    a.inspect.act("do-ask")
    assert wait_for(lambda: len(service.messages) == before + 1), "no call"
    a.inspect.act("do-reload")
    gone = wait_for(lambda: service.closed == closed + 1)
    check("recovery-key.wiped.a-read-that-waits-is-cut-as-the-code-is-loaded-anew", gone, (gone, ends, out(a, "ends")))
    service.is_held = False


def never_drawn(a, service):
    for how, act in (("leave", lambda: a.inspect.act("do-leave")), ("the-signal", lambda: a.inspect.act("do-stop")), ("the-service-ending-it", service.end)):
        word = ask(a, service)
        before = copies(a, word)
        act()
        ok = is_out(a, "forgotten", "yes") if how == "the-service-ending-it" else wait_for(lambda: copies(a, word)[0] == 0)
        a.inspect.idle(5)
        check(f"recovery-key.wiped.by-{how}", ok and before == (1, 0) and copies(a, word) == (0, 0), (before, copies(a, word)))


def once_drawn(a, service):
    for how, show, act in (
        ("the-part-leaving-the-tree", "do-page", "do-page"),
        ("its-window-closing", "do-window", "do-window"),
        ("the-code-being-loaded-anew", "do-page", "do-reload"),
    ):
        word = ask(a, service)
        a.inspect.act(show)
        main = "main" if show == "do-window" else None
        a.inspect.idle(10, surface=main)
        # A window of its own draws its first frame in its own time.
        wait_for(lambda: drawn(a, main) == "yes")
        was = drawn(a, main)
        a.inspect.act(act, surface=main)
        a.inspect.idle(10)
        now = drawn(a)
        # Measured, not held: what drawing leaves in the renderer's own memory.
        print(f"recovery-key: copies after {how}: {copies(a, word)}", flush=True)
        check(f"recovery-key.wiped.by-{how}", was == "yes" and now == "no", (was, now))


def refused(a, service):
    for name, answer, want in (
        ("a-refusal", {"error": f"{NAME}.Refused", "parameters": {"reason": "own_password"}}, {"kind": "refused", "reason": "ownPassword"}),
        ("a-key-in-a-refusal", {"error": f"{NAME}.Refused", "parameters": {"recovery_key": "vzzzzzzz-cbdefghi"}}, {"kind": "notKnown"}),
        ("an-answer-without-one", {"parameters": {}}, {"kind": "notKnown"}),
    ):
        service.answer = answer
        click(a, "current")
        key("ctrl+a", "BackSpace")
        typed("hgtrnbvcfdsz")
        end = ended(a, "do-ask")
        check(f"recovery-key.refused.{name}", end == want, end)
    service.answer = None


def given_up(a, service):
    service.is_held = True
    click(a, "current")
    key("ctrl+a", "BackSpace")
    typed("hgtrnbvcfdsz")
    before, closed = len(service.messages), service.closed
    a.inspect.act("do-ask")
    assert wait_for(lambda: len(service.messages) == before + 1), "no call"
    end = ended(a, "do-stop")
    gone = wait_for(lambda: service.closed == closed + 1)
    check("recovery-key.given-up.the-connection-closes", end == {"kind": "notKnown"} and gone, (end, gone))
    service.is_held = False


def main():
    with tempfile.TemporaryDirectory(prefix="kit-") as folder:
        service = Service(os.path.join(folder, "s"))
        a = App(bundle=BUNDLE, size="900x560", n=0, painter="cpu", env={"KIT_TEST_PASSWORD_SOCKET": service.path})
        try:
            a.wait_first_frame(30)
            a.wait_sockets()
            a.inspect.idle(5)
            for part in (held, shown, not_drawn, described, twice, never_drawn, once_drawn, refused, given_up, reloaded_while_waiting):
                part(a, service)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check("recovery-key.ran-to-its-end", False, repr(e))
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
