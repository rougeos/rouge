#!/usr/bin/env python3
"""The password field (D248; docs/protocol.md, "Passwords"), with real keys in test/app/password.tsx.

- `told`: the app is told that something was typed and that two fields hold the same, and Return, with
  no text; the inspect tree says `filled` and holds no text;
- `keys`: letters, Backspace, Delete, the arrows, Home, End, Page Up and Page Down are heard at the field,
  around it and in the window by nobody, while Return, Escape and Control+S are. The control: an ordinary field that
  asks for the same keys hears them all;
- `limit`: with 1,023 letters pasted, one more goes in and what follows ends in the field, also a held
  key; a paste that does not fit goes in not at all;
- `disabled`: what is typed on after the field was disabled is heard by nobody and is in no field, that one
  included; Control+S after it is heard; Return sends nothing there until it is enabled again;
- `clear`: `clear()` empties, `focus()` gives the keyboard, which another field had;
- `memory`: twelve letters are in the program's memory as the native side's text while the field is open,
  never as a JavaScript string, and nowhere once it has closed. The control, in each search: it finds a
  word typed in an ordinary field, which the app keeps, as a JavaScript string;
- `dumps`: the limit for a core dump is zero while something is typed, and what it was afterwards;
- `revealed`: a field that shows its letters draws them, and the tree, the clipboard and the app's keys have no
  more of them than before; `revealed_memory`: what drawing them leaves in memory;
- `expires`: with nobody touching it, a field is emptied after its time (here 3 s) and says so once, when
  the one that repeats it is not the same any more; one that is typed in stays; so is each of two.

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
    a = App(bundle=BUNDLE, size="700x600", n=n, painter="cpu", env=env)
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def is_out(a, name, want):
    return wait_for(lambda: out(a, name) == want)


def heard(a):
    """What the app heard. A readout that cannot be read is not "nothing"."""
    said = out(a, "heard")
    return [] if said == "nothing" else (said or "unreadable").split()


def forget(a):
    a.inspect.act("do-forget")
    is_out(a, "heard", "nothing")


def clear(a):
    a.inspect.act("do-clear")
    is_out(a, "first", "empty")


def is_focused(a, id):
    return "focused" in (node(a, id).get("states") or [])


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
    wait_for(lambda: heard(a))
    check("password.told.return", heard(a) == ["second:submit"], heard(a))
    tree = json.dumps(a.tree())
    states = [node(a, id).get("states") for id in ("first", "second")]
    check("password.told.the-tree-has-no-text", SECRET[:6] not in tree and all("filled" in (s or []) for s in states), states)
    click(a, "third")
    typed(SECRET)
    ok = is_out(a, "third", "filled")
    forget(a)
    key("Return")
    wait_for(lambda: heard(a))
    check("password.told.return-has-no-text", ok and heard(a) == ["third:submit()"], (out(a, "third"), heard(a)))
    clear(a)
    check("password.told.the-tree-says-empty", "empty" in (node(a, "first").get("states") or []), node(a, "first").get("states"))


def keys(a):
    click(a, "asks")
    forget(a)
    typed("ab")
    key(*SILENT)
    said = heard(a)
    check("password.keys.control-an-ordinary-field-hears-them", len(said) == 2 + len(SILENT) and all(h.startswith("asks:") for h in said), said)
    for id in ("first", "second"):
        click(a, id)
        forget(a)
        typed("ab c")
        key(*SILENT)
        a.inspect.idle(5)
        check(f"password.keys.{id}.heard-by-nobody", heard(a) == [] and out(a, id) in ("filled", "filled same"), (heard(a), out(a, id)))
    click(a, "first")
    forget(a)
    key("Escape", "ctrl+s", "Return")
    wait_for(lambda: len(heard(a)) >= 3)
    check("password.keys.escape-return-and-a-command-are-heard", heard(a) == ["first:Escape", "window:s", "first:Enter"], heard(a))
    clear(a)


def copied(a, letters):
    """So many letters on the clipboard, by an ordinary field's own Copy."""
    a.inspect.act(f"do-fill-{letters}")
    assert is_out(a, "plain", str(letters)), ("not filled", out(a, "plain"))
    click(a, "plain")
    key("ctrl+a", "ctrl+c")


def at_end(a, id):
    """The caret after the last letter: a click sets it among the dots, in a field of another width elsewhere."""
    click(a, id)
    key("End")


def limit(a):
    copied(a, 1023)
    for id in ("first", "second"):
        click(a, id)
        key("ctrl+v")
    ok = is_out(a, "second", "filled same")
    check("password.limit.control-both-have-1023", ok, out(a, "second"))
    at_end(a, "first")
    typed("a")
    ok = is_out(a, "second", "filled")
    check("password.limit.one-more-goes-in", ok, out(a, "second"))
    at_end(a, "second")
    typed("a")
    ok = is_out(a, "second", "filled same")
    check("password.limit.in-the-other-too", ok, out(a, "second"))
    at_end(a, "first")
    forget(a)
    typed("bc")
    a.inspect.idle(5)
    check("password.limit.a-letter-too-many-does-not-go-in", out(a, "second") == "filled same", out(a, "second"))
    subprocess.run(["wtype", "-P", "g", "-s", "900", "-p", "g"], check=True, timeout=10)
    key("ctrl+v")
    a.inspect.idle(5)
    check("password.limit.nor-a-held-one-nor-a-paste", out(a, "second") == "filled same", out(a, "second"))
    left_over = [h for h in heard(a) if h not in ("first:v", "page:v", "window:v")]
    check("password.limit.what-is-left-over-is-heard-by-nobody", left_over == [], left_over)
    clear(a)
    copied(a, 1025)
    click(a, "first")
    key("ctrl+v")
    a.inspect.idle(5)
    check("password.limit.a-paste-of-1025-goes-in-not-at-all", out(a, "first") == "empty", out(a, "first"))


def disabled(a):
    for id in ("second", "first"):
        click(a, id)
        typed("ab")
    before = is_out(a, "second", "filled same")
    forget(a)
    a.inspect.act("do-disable")
    ok = is_out(a, "disabled", "yes")
    check("password.disabled.control-disabled-with-the-same-in-both", before and ok, (out(a, "second"), out(a, "disabled")))
    typed("xyz")
    key("BackSpace", "ctrl+s")
    ok = is_out(a, "heard", "window:s")
    a.inspect.idle(5)
    seen = (heard(a), out(a, "first"), out(a, "second"), out(a, "third"))
    check("password.disabled.what-is-typed-on-goes-nowhere", ok and seen == (["window:s"], "filled", "filled same", "empty"), seen)
    a.inspect.act("do-disable")
    is_out(a, "disabled", "no")
    clear(a)
    click(a, "third")
    typed("ab")
    ok = is_out(a, "third", "filled") and not is_focused(a, "first")
    forget(a)
    a.inspect.act("do-disable")
    ok = ok and is_out(a, "disabled", "yes")
    key("Return", "ctrl+s")
    wait_for(lambda: "window:s" in heard(a))
    seen = heard(a)
    a.inspect.act("do-disable")
    is_out(a, "disabled", "no")
    forget(a)
    key("Return")
    wait_for(lambda: heard(a))
    check("password.disabled.return-sends-nothing-until-it-is-enabled", ok and "window:s" in seen and not any("submit" in h for h in seen) and heard(a) == ["third:submit()"], (seen, heard(a)))
    clear(a)
    a.inspect.act("do-focus")
    ok = wait_for(lambda: is_focused(a, "first")) and is_out(a, "third", "empty")
    check("password.clear.empties-and-focus-gives-the-keyboard", ok and out(a, "first") == "empty", (out(a, "first"), out(a, "third"), node(a, "first").get("states")))


def scan(pid, words={"plain": PLAIN, "secret": SECRET}):
    """How often each of `words` is in the process's own memory, from its first six letters on: as a JavaScript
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
            for name, word in words.items():
                for wide, start in ((1, word[:6].encode()), (2, word[:6].encode("utf-16-le"))):
                    for m in re.finditer(re.escape(start), bytes(data)):
                        length = struct.unpack("<i", data[m.start() - 4:m.start()])[0] if m.start() >= 4 else 0
                        found[f"{name}"] += 1
                        found[f"{name} js"] += 6 <= length <= len(word) or wide == 2
    return {k: found[k] for name in words for k in (name, f"{name} js")}, size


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


def picture(a, name, letters):
    """The window with `letters` in the first field, the keyboard off it: no caret to blink."""
    clear(a)
    click(a, "first")
    typed(letters)
    is_out(a, "first", "filled")
    click(a, "out-open")
    a.inspect.idle(5)
    path = os.path.join(os.environ.get("TMPDIR", "/tmp"), f"password-{os.getpid()}-{name}.png")
    a.inspect.snapshot(path)
    with open(path, "rb") as f:
        data = f.read()
    os.remove(path)
    return data


def reveal(a, want):
    a.inspect.act("do-reveal")
    is_out(a, "revealed", want)
    a.inspect.idle(5)


def revealed(a):
    """The letters are drawn, and nothing else of the field's secrecy goes."""
    dots = [picture(a, f"dots{n}", word) for n, word in enumerate((PLAIN, SECRET))]
    check("password.revealed.control-dots-tell-nothing", dots[0] == dots[1], [len(d) for d in dots])
    reveal(a, "yes")
    letters = [picture(a, f"letters{n}", word) for n, word in enumerate((PLAIN, SECRET))]
    check("password.revealed.the-letters-are-drawn", letters[0] != letters[1] and dots[1] != letters[1], [len(d) for d in letters])
    tree = json.dumps(a.tree())
    check("password.revealed.the-tree-has-no-text", SECRET[:6] not in tree and "filled" in (node(a, "first").get("states") or []), node(a, "first").get("states"))
    copied(a, 1023)
    click(a, "first")
    key("ctrl+a", "ctrl+c", "ctrl+x")
    a.inspect.act("do-fill-1025")
    is_out(a, "plain", "1025")
    click(a, "plain")
    key("ctrl+a", "ctrl+v")
    ok = is_out(a, "plain", "1023")
    check("password.revealed.nothing-is-copied-or-cut", ok and out(a, "first") == "filled", (out(a, "plain"), out(a, "first")))
    forget(a)
    click(a, "first")
    key("End")
    typed("a")
    key("BackSpace", "Left")
    a.inspect.idle(5)
    check("password.revealed.keys-heard-by-nobody", heard(a) == [], heard(a))
    reveal(a, "no")
    # A pair of its own: the page has changed since the first.
    again = [picture(a, f"again{n}", word) for n, word in enumerate((PLAIN, SECRET))]
    check("password.revealed.dots-again", again[0] == again[1], [len(d) for d in again])


def revealed_memory(a, before_limit):
    """What shaping the letters leaves behind once the field is gone: measured, since the renderer promises
    nothing of the shaping library's scratch memory."""
    pid = a.p.pid
    reveal(a, "yes")
    click(a, "first")
    typed(SECRET)
    is_out(a, "first", "filled")
    a.inspect.idle(5)
    if before_limit != "0":
        check("password.revealed.no-dumps-while-shown", core_limit(pid) == "0", core_limit(pid))
    found, _ = scan(pid)
    check("password.revealed.memory-never-javascript", found["secret js"] == 0, found)
    a.inspect.act("do-close")
    is_out(a, "open", "no")
    a.inspect.idle(5)
    found, size = scan(pid)
    print(f"password.revealed: copies of the first six letters once closed: {found['secret']} (in {size >> 20} MB)")
    check("password.revealed.memory-nowhere-once-closed", found["secret"] == 0, found)


def expires(a):
    click(a, "first")
    for letter in SECRET:
        typed(letter)
        time.sleep(0.3)
    check("password.expires.not-while-typed-in", out(a, "expired") == "nothing" and out(a, "first") == "filled", (out(a, "expired"), out(a, "first")))
    click(a, "second")
    typed(SECRET)
    ok = is_out(a, "second", "filled same")
    check("password.expires.control-both-hold-the-same", ok and out(a, "expired") == "nothing", (out(a, "second"), out(a, "expired")))
    wait_for(lambda: out(a, "expired") != "nothing", tries=40)
    check("password.expires.emptied-and-not-the-same-by-then", out(a, "expired") == "other" and out(a, "first") == "empty", (out(a, "expired"), out(a, "first")))
    ok = is_out(a, "second", "empty")
    check("password.expires.each-of-two", ok, out(a, "second"))
    # Longer than between two looks at the clock (five seconds): it would have been said again by now.
    time.sleep(6)
    check("password.expires.said-once", out(a, "expired") == "other", out(a, "expired"))
    click(a, "first")
    typed("a")
    ok = is_out(a, "first", "filled")
    check("password.expires.takes-another", ok, out(a, "first"))


def main():
    hard = resource.getrlimit(resource.RLIMIT_CORE)[1]
    resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
    steps = [(0, {}, (told, keys, limit, disabled)), (1, {}, (memory,)), (2, {"KIT_PASSWORD_LIFE": "3000"}, (expires,)), (3, {}, (revealed,)), (4, {}, (revealed_memory,))]
    for n, env, parts in steps:
        a = start(n, **env)
        try:
            for part in parts:
                part(a, core_limit(a.p.pid)) if part in (memory, revealed_memory) else part(a)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"password.{part.__name__}.ran-to-its-end", False, repr(e))
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
