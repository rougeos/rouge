#!/usr/bin/env python3
"""G25's part in the guest (task T1776): a person's own language and keyboard
reach their session, the computer's hold for a person who has none, and the
image's language where nobody chose any. Run as
root in the TEST image, on a machine without accounts, beside ag.py (os/tests/
accounts-guest.py), whose setup screen makes the first account. Each check is a
line `check NAME: True|False ...`.
"""

import json
import os
import subprocess
import time

import ag

KEYBOARDS = "/run/rouge/keyboard"
LIST = "/run/rouge-computer/answered.json"
COMPOSITOR = "/usr/libexec/rouge-compositor"
PASSWORD = "g25-trial-12345"
# mia has her own; noa has none, so the computer's holds for her. All three
# differ, the image's (en_US.UTF-8, us) too.
MIA, NOA = "mia", "noa"
OWN, COMPUTERS, IMAGES = "fr_CH.UTF-8", "de_DE.UTF-8", "en_US.UTF-8"


def sh(cmd, timeout=120, env=None):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout,
                       env=dict(os.environ, **(env or {})))
    return p.returncode, p.stdout.strip()


def out(cmd):
    return sh(cmd)[1]


# What a check's name ends with while somebody is signed in.
STATE = ""


def check(name, ok, detail=""):
    print(f"check {name}{STATE}: {bool(ok)} {' | '.join(str(detail).splitlines())[-400:]}", flush=True)


def wait(cond, limit):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if cond():
            return True
        time.sleep(0.1)
    return cond()


def languages(lines):
    """LANG, LANGUAGE and what begins with LC_, of an environment's lines."""
    return dict(x.split("=", 1) for x in lines if x.startswith(("LANG=", "LANGUAGE=", "LC_")))


def of_process(pid):
    try:
        with open(f"/proc/{pid}/environ") as f:
            return languages(f.read().split("\0"))
    except OSError:
        return None


def everywhere(user, uid, lang):
    """Each way into a session of `user`, and each process it has: `lang`, and
    neither LANGUAGE nor an LC_ of any kind."""
    want = {"LANG": lang}
    got = of_process(out(f"systemctl show -P MainPID user@{uid}.service"))
    check(f"{user}'s service manager", got == want, got)
    got = languages(out(f"setpriv --reuid={uid} --regid={uid} --init-groups env -i PATH=/usr/bin XDG_RUNTIME_DIR=/run/user/{uid} "
                        "systemd-run --user -q --pipe --wait env").splitlines())
    check(f"a program that {user}'s manager starts", got == want, got)
    got = of_process(out(f"systemctl show -P MainPID rouge-session@{user}.service"))
    check(f"{user}'s compositor", got == want, got)
    for stack in ("login", "sshd"):
        got = languages(out(f"systemd-run -q --pipe --wait -p User={user} -p PAMName={stack} env").splitlines())
        check(f"a text sign-in of {user}'s through {stack}", got == want, got)
    seen = {}
    for pid in out(f"pgrep -u {uid}").split():
        got = of_process(pid)
        if got is not None:
            seen.setdefault(json.dumps(got), []).append(out(f"cat /proc/{pid}/comm"))
    # One that was started with an environment of its own has none.
    check(f"no process of {user}'s has another", json.dumps(want) in seen and set(seen) <= {json.dumps(want), "{}"}, seen)


def typed(user, uid):
    """The compositor names no layout in its log: it says that it took another
    than the image's, or that it could not use the person's."""
    if sh(f"grep -qaF {KEYBOARDS} {COMPOSITOR}")[0] != 0:
        print("note: this image's compositor does not read a person's keyboard yet", flush=True)
        return
    def said():
        return [x for x in out(f"journalctl -b -o cat --no-pager -t rouge-compositor _UID={uid}").splitlines() if "layout" in x]

    wait(said, 10)
    check(f"{user}'s compositor took another layout than the image's",
          any("layout has changed" in x for x in said()) and not any("the person's keyboard" in x for x in said()), said())


def files():
    return {n: (open(f"{KEYBOARDS}/{n}").read(), os.stat(f"{KEYBOARDS}/{n}").st_ino) for n in sorted(os.listdir(KEYBOARDS))}


def visit(user, uid, lang):
    """One sign-in of `user`, with a session, and the sign-out."""
    global STATE
    STATE = f" ({lang})"
    ok = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD})[0] == 0
    rc, said = sh(f"rouge-session start {user} 2>&1")
    check(f"{user} is signed in, with a session", ok and rc == 0, said)
    everywhere(user, uid, lang)
    if lang != IMAGES:
        typed(user, uid)
    got = languages(out("systemctl show-environment").splitlines())
    check(f"nothing of it is the system's, with {user} signed in", got == {"LANG": IMAGES}, got)
    rc, said = sh(f"rouge-accounts signout {user}")
    check(f"{user} is signed out, and the sign-in screen is back",
          rc == 0 and wait(lambda: sh("systemctl -q is-active rouge-greeter")[0] == 0, 30), said)
    STATE = ""


def sign_in_screen(lang, when):
    got = of_process(out("systemctl show -P MainPID rouge-greeter.service"))
    check(f"the sign-in screen {when}", got == {"LANG": lang}, got)


def order():
    """The program that lists the computer's answers, then the account service.
    What that costs a start is told beside it, for whoever reads the run."""
    begun, done = {}, {}
    for line in out("journalctl -b -o json --no-pager _PID=1 UNIT=rouge-machine-area.service + _PID=1 UNIT=rouge-computer.service "
                    "+ _PID=1 UNIT=rouge-accounts.service + _PID=1 UNIT=systemd-user-sessions.service").splitlines():
        x = json.loads(line)
        # The first run of each: the program runs again whenever something is changed.
        (done if x.get("JOB_RESULT") else begun).setdefault(x["UNIT"].split(".")[0], int(x["__MONOTONIC_TIMESTAMP"]) / 1e6)
    listed, service = done.get("rouge-computer"), begun.get("rouge-accounts")
    check("the account service begins after the computer's answers are listed", listed and service and listed <= service,
          f"seconds since the start: begun {begun}, done {done}")


def main():
    order()
    ag.first_setup_user()
    s = ag.SetupScreen()
    made = s.create(PASSWORD, user=MIA, name="Mia", language=OWN, layout="ch", variant="fr").get("answer"), s.ask({"op": "confirm"})
    s.close()
    check("the first account, with a language and a keyboard", made == ("key", {"answer": "done"}), made)
    rc, _ = sh(f"rouge-accounts create {NOA} --admin --size 1G", env={"NEWPASSWORD": PASSWORD})
    check("the second, with none", rc == 0)
    mia, noa = out(f"id -u {MIA}"), out(f"id -u {NOA}")

    # Nobody chose anything for the computer yet.
    wait(lambda: sh("systemctl -q is-active rouge-greeter")[0] == 0, 30)
    sign_in_screen(IMAGES, "with nothing chosen has the image's language")
    visit(NOA, noa, IMAGES)
    # From here the computer has its own, and the account service is not told.
    call = "busctl --timeout=20 call org.freedesktop.locale1 /org/freedesktop/locale1 org.freedesktop.locale1"
    said = out(f"{call} SetLocale asb 1 LANG={COMPUTERS} false 2>&1; {call} SetX11Keyboard ssssbb de '' '' '' true false 2>&1")

    def kept():
        try:
            with open(LIST) as f:
                return json.load(f)["kept"]
        except (OSError, ValueError, KeyError):
            return {}

    wait(lambda: {"language", "keyboard"} <= set(kept()), 20)
    check("the computer's own are kept", kept() == {"language": COMPUTERS, "keyboard": {"layout": "de", "variant": ""}}, (said, kept()))

    st, sf = os.stat(KEYBOARDS), os.stat(f"{KEYBOARDS}/{mia}.json")
    before = files()
    check("before a sign-in, one file: hers", list(before) == [f"{mia}.json"]
          and before[f"{mia}.json"][0] == '{"layout":"ch","variant":"fr"}', before)
    check("root's, and anyone reads it", (oct(st.st_mode & 0o7777), st.st_uid, oct(sf.st_mode & 0o7777), sf.st_uid) == ("0o755", 0, "0o644", 0))

    sh("systemctl restart rouge-greeter")
    sign_in_screen(COMPUTERS, "started again has the computer's")
    visit(MIA, mia, OWN)
    sign_in_screen(COMPUTERS, "after a person with her own has the computer's still")
    visit(NOA, noa, COMPUTERS)

    check("a sign-in and a sign-out leave the file as it was", files() == before, files())
    sh("systemctl stop rouge-accounts")
    check("and so does the service's end", files() == before, files())
    sh("systemctl start rouge-accounts")
    up = wait(lambda: sh("rouge-accounts ping")[0] == 0, 30)
    check("and its next start", up and files() == before, files())
    rc, said = sh(f"rouge-accounts wipe {MIA}")
    check("wiped, the account has no file any more", rc == 0 and files() == {}, (said, files()))


main()
