#!/usr/bin/env python3
"""Root's side of the first account's trial, in the machine (T1817). Run by the
base's test G30 (os/tests/integrity.py):

    python3 -I guest.py at-key          machine 1. The power is then cut
    python3 -I guest.py signed-in       machine 1, the start after it
    python3 -I guest.py confirm-ended   machine 2
    python3 -I guest.py signin-ended    machine 3
    python3 -I guest.py faults          a machine of its own, once: the checks
                                        are seen red

In the machine before the setup comes on: a folder that the setup's user can
read, with package.json, trial/program.mjs, trial/guest.py and
src/firstAccountOperation.ts of one tree. A drop-in has the setup's unit start
`/usr/bin/node .../program.mjs` as the compositor's --shell, and changes
nothing else.

The program is ended with SIGABRT: SIGKILL never leaves a dump, and the search
for one would prove nothing.

Each check is a line `check NAME: True|False ...`. No line has the password or
the key: they are read from the program's one file, kept in this process and
only counted.
"""
import base64
import hashlib
import json
import os
import pwd
import re
import signal
import stat
import subprocess
import sys
import time
import traceback

FOLDER = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OPERATION = f"{FOLDER}/src/firstAccountOperation.ts"
UNIT = "rouge-setup-first.service"
SERVICE = "rouge-accounts.service"
GREETER = "rouge-greeter.service"
PROGRESS = "/var/lib/rouge/area/services/rouge-setup"
HOME = "/run/rouge-setup"
SECRETS = f"{HOME}/trial-secrets"
ORDERS = "/run/first-account-trial"
DUMPS = "/var/lib/systemd/coredump"
# The TEST image's service stops at a step that the first file names, and says
# so with the second (os/accounts/src/own.rs, TestHook).
PAUSE, PAUSED = "/run/rouge/accounts/test-pause", "/run/rouge/accounts/test-paused"
SAID = "first-account-trial: "
# The operation asks for 30 s whether the computer is new.
STAYS = 60

# What the program's file said at each key, the last one last.
shown = []
results = {}
# What a line begins with. With a fault put in, a red one is no result of the test's.
word = "check"


def sh(*args, **env):
    p = subprocess.run(args, capture_output=True, text=True, timeout=120, env={**os.environ, **env})
    return p.returncode, p.stdout.strip()


def forms():
    """The password and the keys in every form in which something could have
    written them down: as they are, without their dashes, and both in base64,
    but for its end, which depends on what follows."""
    found = set()
    for one in shown:
        for secret in (one["password"], one["key"]):
            for text in (secret, secret.replace("-", "")):
                found |= {text, base64.b64encode(text.encode()).decode()[:-4]}
    return found


def clean(text, most):
    """Its first `most` characters without the secrets, and without anything of
    a key's or the password's form: one that this process has not read yet is
    left out too. Cut last, or half of one could stay."""
    for secret in forms():
        text = text.replace(secret, "[a secret]")
    return re.sub(r"\b[a-z0-9]{8}(-[a-z0-9]{4,12}){4,7}\b", "[a secret's form]", text)[:most]


def check(name, ok, detail=""):
    results[name] = bool(ok)
    print(f"{word} {name}: {bool(ok)} {clean(str(detail), 400)}", flush=True)


def show_journal():
    lines = {*journal("-t", "rouge-setup"), *journal("-u", UNIT, "-u", SERVICE)}
    for at, text in sorted(lines)[-40:]:
        print(f"log {at:.1f} {clean(text, 200)}", flush=True)


def wait(cond, limit):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if got := cond():
            return got
        time.sleep(0.1)
    return cond()


def active(unit):
    return sh("systemctl", "is-active", unit)[1] == "active"


def journal(*match):
    """This start's lines: (seconds since the start, text)."""
    out = sh("journalctl", "-b", "-o", "json", "--no-pager", *match)[1]
    lines = [json.loads(line) for line in out.splitlines()]
    return [(int(x["__MONOTONIC_TIMESTAMP"]) / 1e6, x["MESSAGE"]) for x in lines if isinstance(x.get("MESSAGE"), str)]


def states():
    start = f"{SAID}state "
    return [(at, text[len(start):]) for at, text in journal("-t", "rouge-setup") if text.startswith(start)]


def labels(since):
    return [label for _, label in states()[since:]]


def until(since, wanted, limit):
    """The first state after the first `since` ones that `wanted` takes, with
    its moment; or None."""
    return wait(lambda: next((s for s in states()[since:] if wanted(s[1])), None), limit)


def ends():
    return [at for at, text in journal("-u", SERVICE) if text.startswith(f"{SERVICE}: Main process exited")]


def end_service():
    """Killed. When, by the journal."""
    before = len(ends())
    sh("systemctl", "kill", "-s", "KILL", SERVICE)
    if not wait(lambda: len(ends()) > before, 30):
        raise RuntimeError("the journal has no end of the service")
    return ends()[-1]


def to_key(what, since, was_shown, limit=120):
    """The first page and a key, after the first `since` states."""
    found = until(since, lambda label: label == "key", limit)
    seen = labels(since)
    right, wrong = ("ready undone", "ready") if was_shown else ("ready", "ready undone")
    page = "says that the key shown before opens nothing" if was_shown else "says nothing of a key"
    check(f"{what}: the first page {page}", right in seen and wrong not in seen, seen)
    if not found:
        check(f"{what}: a key is shown", False, f"not in {limit} s: {seen}")
        raise RuntimeError("nothing goes on without a key")
    with open(SECRETS) as f:
        new = json.load(f)
    is_new = new["key"] not in [one["key"] for one in shown]
    shown.append(new)
    took = found[0] - states()[since][0]
    check(f"{what}: a key is shown, and not one that was", is_new and len(new["key"]) == 71, f"{took:.1f} s after the first of {seen}")


def confirm():
    since = len(states())
    os.makedirs(ORDERS, exist_ok=True)
    open(f"{ORDERS}/confirm", "w").close()
    if not until(since, lambda label: label == "confirming", 30):
        raise RuntimeError(f"the program did not confirm: {labels(since)}")
    os.unlink(f"{ORDERS}/confirm")


def ended_at(what, step, stage):
    """The key confirmed, the service held at `step` and killed there. Returns
    the number of states before that, and when the service ended."""
    with open(PAUSE, "w") as f:
        f.write(step)
    confirm()
    is_held = wait(lambda: os.path.exists(PAUSED), 60) and wait(lambda: labels(-1)[0].split()[0] == stage, 10)
    since = len(states())
    check(f"{what}: held there, the state is {stage}", is_held, labels(-3))
    return since, end_service()


def goes_on(what, stage, wanted, since, end):
    """The operation's own next state, after the service has ended in `stage`."""
    left = until(since, lambda label: label.split()[0] != stage, STAYS)
    took = f"after {max(0, left[0] - end):.1f} s" if left else f"nothing else in {STAYS} s"
    check(f"{what}: the state goes on to {wanted}", left and left[1] == wanted, f"{labels(since)}, {took}")


def to_sign_in_screen(what, since, end):
    """With an account there, the service ends the setup as soon as it is back
    (os/accounts/src/first.rs, `start`): the program may not get to say that
    it is over, but it may say nothing else."""
    came = wait(lambda: active(GREETER) and not active(UNIT), 120)
    check(f"{what}: the sign-in screen comes", came, f"after {time.monotonic() - end:.1f} s" if came else "not in 120 s")
    check(f"{what}: the setup says nothing else before it", set(labels(since)) <= {"over"}, labels(since))
    check(f"{what}: the account is there", '"not-new"' in sh("rouge-accounts", "computer-state")[1])


def key_opens():
    """At a later sign-in. One letter off, it does not: so it was the key."""
    user, key = shown[-1]["user"], shown[-1]["key"]

    def is_open():
        return sh("mountpoint", "-q", f"/home/{user}")[0] == 0

    def sign_out():
        return sh("rouge-accounts", "signout", user)[0] == 0 and not is_open()

    def sign_in(secret):
        code, out = sh("rouge-accounts", "signin", user, PASSWORD=secret)
        return code == 0, json.loads(out).get("error", "") if out.startswith("{") else "no answer"

    check("the folder is closed before", not is_open() or sign_out())
    ok, error = sign_in(key)
    check("the key that was shown opens the folder", ok and is_open(), error)
    check("and it closes", sign_out())
    ok, error = sign_in(key[:-1] + ("b" if key[-1] != "b" else "c"))
    check("the key with one letter changed does not", not ok and error.startswith("BadPassword:") and not is_open(), error)


def search(when):
    """Neither secret is in the journal, the setup's folders or a dump. Each
    place also has to show something that is known to be there."""
    sh("journalctl", "--sync")
    everything = subprocess.run(["journalctl", "--no-pager", "-a", "-o", "export"], capture_output=True, timeout=120).stdout
    secrets = [s.encode() for s in forms()]

    def count(data):
        return sum(s in data for s in secrets)

    found, has_ours = count(everything), f"{SAID}state key".encode() in everything
    check(f"{when}: neither secret is in the journal", secrets and has_ours and not found,
          f"{found} of {len(secrets)} forms; a line of the program's is {'there' if has_ours else 'missing'}")

    files = {}
    for top in (PROGRESS, HOME):
        for folder, _, names in os.walk(top):
            for path in (f"{folder}/{name}" for name in names):
                if stat.S_ISREG(os.lstat(path).st_mode):
                    with open(path, "rb") as f:
                        files[path] = f.read()
    # The one file that has them, where the same count has to find them.
    own = files.pop(SECRETS, None)
    found = sum(count(path.encode() + data) for path, data in files.items())
    is_read = any(path in files for path in (f"{PROGRESS}/key-shown", f"{PROGRESS}/.done"))
    check(f"{when}: neither secret is in the setup's folders", is_read and not found and (own is None or count(own) == 2),
          f"{found}; left out: {SECRETS}, {'gone with the setup' if own is None else f'which has {count(own)}'}; read: {sorted(files)}")

    uid = pwd.getpwnam("rouge-setup").pw_uid
    dumps = [n for n in os.listdir(DUMPS) if f".{uid}." in n or "rouge-accounts" in n] if os.path.isdir(DUMPS) else []
    check(f"{when}: no dump of the program or the service", not dumps, dumps)


def kill_program():
    """At the key. The number of states before."""
    since = len(states())
    os.kill(shown[-1]["pid"], signal.SIGABRT)
    return since


def at_key():
    to_key("a new computer", 0, False, 180)
    check("that a key is shown is kept", os.path.exists(f"{PROGRESS}/key-shown"), os.listdir(PROGRESS))
    to_key("the program killed at the key", kill_program(), True)
    search("at the key")


def signed_in():
    to_key("after the power cut", 0, True, 180)
    confirm()
    session = f"rouge-session@{shown[-1]['user']}.service"
    start = time.monotonic()
    came = wait(lambda: active(session) and not active(UNIT), 240)
    took = f"after {time.monotonic() - start:.1f} s" if came else "not in 240 s"
    check("the person's session comes and the setup ends", came, f"{took}; {labels(0)}")
    front = sh("loginctl", "show-seat", "seat0", "-p", "ActiveSession", "--value")[1]
    check("the session is in front", front and sh("loginctl", "show-session", front, "-p", "Name", "--value")[1] == shown[-1]["user"])
    check("what the setup kept is gone", wait(lambda: os.listdir(PROGRESS) == [".done"], 60), os.listdir(PROGRESS))
    key_opens()
    search("signed in")


def confirm_ended():
    to_key("a new computer", 0, False, 180)
    user = shown[-1]["user"]
    # The steps of `publish` (os/accounts/src/steps.rs): the record of the account is written between them.
    what = "the service ended in confirm, before the record"
    since, end = ended_at(what, f"create {user} 5", "confirming")
    goes_on(what, "confirming", "ready undone", since, end)
    to_key(what, since, True)
    search(what)
    what = "the service ended in confirm, after the record"
    since, end = ended_at(what, f"create {user} 6", "confirming")
    to_sign_in_screen(what, since, end)
    key_opens()
    search(what)


def signin_ended():
    to_key("a new computer", 0, False, 180)
    what = "the service ended in signin"
    since, end = ended_at(what, f"signin {shown[-1]['user']} 1", "signingIn")
    goes_on(what, "signingIn", "over", since, end)
    to_sign_in_screen(what, since, end)
    key_opens()
    search(what)


def faults():
    """The checks of the operation, each with a fault that has to turn it red."""
    with open(OPERATION) as f:
        good = f.read()

    def seen_red(fault, old, new, run, name):
        global word
        if good.count(old) != 1:
            raise RuntimeError(f"not once in the operation: {fault}")
        with open(OPERATION, "w") as f:
            f.write(good.replace(old, new))
        word = "faulty"
        try:
            run()
        finally:
            word = "check"
        check(f"with {fault}, red: {name}", results.pop(name) is False)

    def after_start_again(what, step, stage, wanted):
        def run():
            to_key("started again", kill_program(), True)
            goes_on(what, stage, wanted, *ended_at(what, step, stage))
        return run

    to_key("a new computer", 0, False, 180)
    user = shown[-1]["user"]
    seen_red("no mark of a key that was shown", "isKeyConfirmed || keyMark?.isThere() ?", "isKeyConfirmed ?",
             lambda: to_key("no mark", kill_program(), True),
             "no mark: the first page says that the key shown before opens nothing")
    seen_red("a connection lost in confirm not acted on", 'case "confirming": return onAnswerToConfirm(undefined);', 'case "confirming": return;',
             after_start_again("lost in confirm", f"create {user} 5", "confirming", "ready undone"),
             "lost in confirm: the state goes on to ready undone")
    seen_red("a connection lost in signin not acted on", 'case "signingIn":\n          note("the sign-in ended with no answer");\n          return endByState({ kind: "undone" });',
             'case "signingIn": return;',
             after_start_again("lost in signin", f"signin {user} 1", "signingIn", "over"),
             "lost in signin: the state goes on to over")


PARTS = {"at-key": at_key, "signed-in": signed_in, "confirm-ended": confirm_ended, "signin-ended": signin_ended, "faults": faults}


def main():
    # The operation's own name in git, so that a green belongs to a version.
    for path in (OPERATION, f"{FOLDER}/trial/program.mjs", os.path.abspath(__file__)):
        with open(path, "rb") as f:
            data = f.read()
        print(f"blob {hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest()} {os.path.basename(path)}", flush=True)
    try:
        PARTS[sys.argv[1]]()
    except Exception as e:  # noqa: BLE001 - said without its trace, which a secret could be in
        check("ran to its end", False, f"{type(e).__name__} at line {traceback.extract_tb(e.__traceback__)[-1].lineno}: {e}")
    is_good = bool(results) and all(results.values())
    if not is_good:
        show_journal()
    print(f"trial {sys.argv[1]}: {sum(results.values())} of {len(results)}", flush=True)
    sys.exit(0 if is_good else 1)


if __name__ == "__main__":
    main()
