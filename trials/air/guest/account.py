"""The test account, as the Mac coordinator makes it: `rouge-accounts create / signin`, `rouge-session
start`, and afterwards signout and wipe. The password goes to them in the environment alone."""
import os
import subprocess

from front import Stop, graphical_sessions
from report import check, fact, hide, say, skip
from session import PASSWORD_FILE, Person, password, run, until

# In the account's own runtime folder, so that it is this account's alone and goes with it: the
# accessibility bus says from its start that a screen reader reads, so that the desktop's program can be
# asked what its bar and dock hold (os/tests/system-menu-guest.py).
READS = "[Service]\nExecStartPost=busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status IsEnabled b true\n"


def accounts(word, name, *more, env=None, why=False):
    p = subprocess.run(["rouge-accounts", word, name, *more], capture_output=True, text=True, timeout=600,
                       env={**os.environ, **(env or {})}, stdin=subprocess.DEVNULL)
    if why and p.returncode:
        say(word, p.stderr[-300:])  # of signout and wipe alone: create's answer holds a recovery key
    return p.returncode


def open_(name):
    """Makes the account if there is none, signs it in and starts its session."""
    secret = password()
    hide(secret)
    if any(user != name for user, _ in graphical_sessions()):
        raise Stop("another account has a session with a screen: nothing is started over it")
    if run("id", name).returncode:
        rc = accounts("create", name, "--admin", "--size", "32G", env={"NEWPASSWORD": secret})
        if not check("account: made, an administrator, of at most 32 GB", rc == 0, f"status {rc}"):
            return
    if run("mountpoint", "-q", f"/home/{name}").returncode:
        rc = accounts("signin", name, env={"PASSWORD": secret})
        if not check("account: signed in", rc == 0, f"status {rc}"):
            return
    person = Person(name)
    run("systemctl", "start", f"user@{person.uid}.service")
    active = run("systemctl", "is-active", f"rouge-session@{name}.service").stdout.strip() == "active"
    if active and enabled(person):
        check("account: its session runs", True, "already")
        return
    if active:
        run("rouge-session", "stop", name, timeout=60)
    person.run("sh", "-c", 'mkdir -p "$XDG_RUNTIME_DIR/systemd/user/at-spi-dbus-bus.service.d" && '
               'cat > "$XDG_RUNTIME_DIR/systemd/user/at-spi-dbus-bus.service.d/90-rouge-air.conf"', input=READS)
    person.systemctl("daemon-reload")
    person.systemctl("stop", "at-spi-dbus-bus.service")
    started = run("rouge-session", "start", name, timeout=120)
    check("account: its session starts and is brought to the front", started.returncode == 0,
          (started.stdout + started.stderr)[-400:] if started.returncode else "")
    until(lambda: any(n.endswith(".control") for n in os.listdir(person.runtime)), 30)
    fact("account: accessibility bus enabled", enabled(person))


def enabled(person):
    rc, out = person.run("busctl", "--user", "get-property", "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Status", "IsEnabled")
    return rc == 0 and out.strip() == "b true"


def close(name):
    """Ends the session, signs out and removes the account and all it holds: for the rehearsal. On a
    real computer the one who made the account takes it away."""
    run("rouge-session", "stop", name, timeout=60)
    check("account: signed out", accounts("signout", name, why=True) == 0)
    p = subprocess.run(["rouge-accounts", "wipe", name], capture_output=True, text=True, timeout=600, stdin=subprocess.DEVNULL)
    if p.returncode and "last administrator" in p.stdout + p.stderr:
        skip("account: wiped", "it is the last administrator, which is never removed (D131)")
    else:
        check("account: wiped", p.returncode == 0 and run("id", name).returncode != 0, (p.stdout + p.stderr)[-200:] if p.returncode else "")
    left = [f"/home/{name}"] if os.path.ismount(f"/home/{name}") else []
    check("account: nothing of it is left mounted", not left, left)
