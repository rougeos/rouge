#!/usr/bin/env python3
"""The password field (D248; docs/protocol.md, "Passwords"), with real keys in test/app/password.tsx.

- `told`: the app is told that something was typed and that two fields hold the same, and Return; the
  inspect tree says `filled` and holds no text;
- `keys`: letters, Backspace, Delete, the arrows, Home, End, Page Up and Page Down are heard at the field,
  around it and in the window by nobody, while Return, Escape and Control+S are. The control: an ordinary field that
  asks for the same keys hears them all;
- `limit`: with 1,023 letters pasted, one more goes in and what follows ends in the field, also a held
  key; a paste that does not fit goes in not at all;
- `disabled`: what is typed on after the field was disabled is heard by nobody and is in no other field;
  Control+S after it is heard;
- `clear`: `clear()` empties, `focus()` gives the keyboard;
- `memory`: twelve letters are in the program's memory as the native side's text while the field is open,
  never as a JavaScript string, and nowhere once it has closed. The control, in each search: it finds a
  word typed in an ordinary field, which the app keeps, as a JavaScript string;
- `dumps`: the limit for a core dump is zero while something is typed, and what it was afterwards;
- `expires`: with nobody touching it, a field is emptied after its time (here 2 s) and says so once; one
  that is typed in stays.

    python3 packages/components/test/password.py   # Linux, after building test/app/password.tsx

Exit status: the number of failures."""
import collections, json, os, re, resource, struct, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures, not_judged  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from reading import node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "password.mjs")
# Made up. No letter twice, and no part of one in the other.
PLAIN, SECRET = "wqzjxkvbyhgf", "mzkqvwpxjrtu"
# Page Up and Page Down go through a field of one line to the window.
SILENT = ("BackSpace", "Delete", "Left", "Right", "Home", "End", "Up", "Down", "Prior", "Next")
PAGE = os.sysconf("SC_PAGE_SIZE")


def start(n, **env):
    a = App(bundle=BUNDLE, size="700x500", n=n, painter="cpu", env=env)
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def is_out(a, name, want):
    return wait_for(lambda: out(a, name) == want)


def forget(a):
    a.inspect.act("do-forget")
    is_out(a, "heard", "nothing")


def clear(a):
    a.inspect.act("do-clear")
    is_out(a, "first", "empty")


def told(a):
    click(a, "first")
    typed(SECRET)
    ok = is_out(a, "first", "filled")
    check("password.told.something-typed", ok, out(a, "first"))
    click(a, "second")
    typed(SECRET[:-1])
    ok = is_out(a, "second", "filled")
    check("password.told.not-the-same-yet", ok, out(a, "second"))
    typed(SECRET[-1])
    ok = is_out(a, "second", "filled same")
    check("password.told.the-same", ok, out(a, "second"))
    forget(a)
    key("Return")
    heard = wait_for(lambda: out(a, "heard") != "nothing" and out(a, "heard"))
    check("password.told.return", heard == "second:submit", heard)
    tree = json.dumps(a.tree())
    states = [node(a, id).get("states") for id in ("first", "second")]
    check("password.told.the-tree-has-no-text", SECRET[:6] not in tree and all("filled" in (s or []) for s in states), states)
    clear(a)
    check("password.told.the-tree-says-empty", "empty" in (node(a, "first").get("states") or []), node(a, "first").get("states"))


def keys(a):
    click(a, "asks")
    forget(a)
    typed("ab")
    key(*SILENT)
    heard = (out(a, "heard") or "").split()
    check("password.keys.control-an-ordinary-field-hears-them", len(heard) == 2 + len(SILENT) and all(h.startswith("asks:") for h in heard), heard)
    for id in ("first", "second"):
        click(a, id)
        forget(a)
        typed("ab c")
        key(*SILENT)
        a.inspect.idle(5)
        check(f"password.keys.{id}.heard-by-nobody", out(a, "heard") == "nothing" and out(a, id) != "empty", (out(a, "heard"), out(a, id)))
    click(a, "first")
    forget(a)
    key("Escape", "ctrl+s", "Return")
    wait_for(lambda: len((out(a, "heard") or "").split()) >= 3)
    heard = out(a, "heard")
    check("password.keys.escape-return-and-a-command-are-heard", heard == "first:Escape window:s first:Enter", heard)
    clear(a)


def copied(a, letters):
    """So many letters on the clipboard, by an ordinary field's own Copy."""
    a.inspect.act(f"do-fill-{letters}")
    assert is_out(a, "plain", str(letters)), ("not filled", out(a, "plain"))
    click(a, "plain")
    key("ctrl+a", "ctrl+c")


def limit(a):
    copied(a, 1023)
    for id, extra in (("first", "abc"), ("second", "a")):
        click(a, id)
        key("ctrl+v")
        is_out(a, id, "filled")
        forget(a)
        typed(extra)
    # The same only if the first took the `a` and neither `b` nor `c`.
    ok = is_out(a, "second", "filled same")
    check("password.limit.a-letter-too-many-does-not-go-in", ok, out(a, "second"))
    click(a, "first")
    forget(a)
    typed("de")
    subprocess.run(["wtype", "-P", "g", "-s", "900", "-p", "g"], check=True, timeout=10)
    key("ctrl+v")
    a.inspect.idle(5)
    check("password.limit.nor-a-held-one-nor-a-paste", out(a, "second") == "filled same", out(a, "second"))
    heard = [h for h in (out(a, "heard") or "").split() if h not in ("first:v", "page:v", "window:v")]
    check("password.limit.what-is-left-over-is-heard-by-nobody", heard in ([], ["nothing"]), heard)
    clear(a)
    copied(a, 1025)
    click(a, "first")
    key("ctrl+v")
    a.inspect.idle(5)
    check("password.limit.a-paste-of-1025-goes-in-not-at-all", out(a, "first") == "empty", out(a, "first"))


def disabled(a):
    click(a, "first")
    typed("ab")
    forget(a)
    a.inspect.act("do-disable")
    is_out(a, "disabled", "yes")
    typed("xyz")
    key("BackSpace", "ctrl+s")
    ok = is_out(a, "heard", "window:s")
    seen = (out(a, "heard"), out(a, "first"), out(a, "second"))
    check("password.disabled.what-is-typed-on-goes-nowhere", ok and seen[1:] == ("filled", "empty"), seen)
    a.inspect.act("do-disable")
    is_out(a, "disabled", "no")
    clear(a)
    a.inspect.act("do-focus")
    ok = wait_for(lambda: "focused" in (node(a, "first").get("states") or []))
    check("password.clear.empties-and-focus-gives-the-keyboard", ok and out(a, "first") == "empty", (out(a, "first"), node(a, "first").get("states")))


def scan(pid):
    """How often each word is in the process's own memory, from its first six letters on: as a JavaScript
    string (its length is in the four bytes before it), and in all."""
    found = collections.Counter()
    size = 0
    with open(f"/proc/{pid}/maps") as maps, open(f"/proc/{pid}/mem", "rb", 0) as mem:
        for line in maps:
            span, mode, *_ = line.split()
            if "w" not in mode or "[vvar" in line:
                continue
            lo, hi = (int(x, 16) for x in span.split("-"))
            data, at = bytearray(hi - lo), lo
            while at < hi:
                try:
                    mem.seek(at)
                    piece = mem.read(min(hi - at, 1 << 26))
                except (OSError, ValueError, OverflowError):
                    piece = b""
                # A page that cannot be read (a guard, a page of the graphics driver) is left as zeros.
                data[at - lo:at - lo + len(piece)] = piece
                size += len(piece)
                at += len(piece) or PAGE - at % PAGE
            for name, word in (("plain", PLAIN), ("secret", SECRET)):
                for wide, start in ((1, word[:6].encode()), (2, word[:6].encode("utf-16-le"))):
                    for m in re.finditer(re.escape(start), bytes(data)):
                        length = struct.unpack("<i", data[m.start() - 4:m.start()])[0] if m.start() >= 4 else 0
                        found[f"{name}"] += 1
                        found[f"{name} js"] += 6 <= length <= 12 or wide == 2
    return {k: found[k] for k in ("plain", "plain js", "secret", "secret js")}, size


def core_limit(pid):
    with open(f"/proc/{pid}/limits") as f:
        return next(line for line in f if line.startswith("Max core file size")).split()[4]


def memory(a, before_limit):
    pid = a.p.pid
    found, _ = scan(pid)
    check("password.memory.control-not-there-before", found["plain"] == found["secret"] == 0, found)
    click(a, "plain")
    typed(PLAIN)
    is_out(a, "plain", str(len(PLAIN)))
    click(a, "first")
    typed(SECRET)
    is_out(a, "first", "filled")
    a.inspect.idle(5)
    found, size = scan(pid)
    check("password.memory.control-the-search-finds-an-ordinary-field's", found["plain js"] > 0, (found, out(a, "plain"), f"{size >> 20} MB"))
    check("password.memory.native-only-while-open", found["secret"] > 0 and found["secret js"] == 0, found)
    if before_limit == "0":
        not_judged("password.dumps", "no program may leave a dump in this session", before_limit)
    else:
        check("password.dumps.none-while-typed", core_limit(pid) == "0", core_limit(pid))
    a.inspect.act("do-close")
    is_out(a, "open", "no")
    a.inspect.idle(5)
    found, size = scan(pid)
    check("password.memory.nowhere-once-closed", found["secret"] == 0 and found["plain js"] > 0, (found, f"{size >> 20} MB"))
    if before_limit != "0":
        check("password.dumps.as-before-afterwards", core_limit(pid) == before_limit, (before_limit, core_limit(pid)))


def expires(a):
    click(a, "first")
    for letter in SECRET:
        typed(letter)
        time.sleep(0.2)
    check("password.expires.not-while-typed-in", out(a, "expired") == "0" and out(a, "first") == "filled", (out(a, "expired"), out(a, "first")))
    ok = wait_for(lambda: out(a, "expired") == "1", tries=30)
    check("password.expires.emptied-and-said-once", ok and out(a, "first") == "empty", (out(a, "expired"), out(a, "first")))
    typed("a")
    ok = is_out(a, "first", "filled")
    check("password.expires.takes-another", ok, out(a, "first"))


def main():
    hard = resource.getrlimit(resource.RLIMIT_CORE)[1]
    resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
    steps = [(0, {}, (told, keys, limit, disabled)), (1, {}, (memory,)), (2, {"KIT_PASSWORD_LIFE": "2000"}, (expires,))]
    for n, env, parts in steps:
        a = start(n, **env)
        try:
            for part in parts:
                part(a, core_limit(a.p.pid)) if part is memory else part(a)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"password.{part.__name__}.ran-to-its-end", False, repr(e))
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
