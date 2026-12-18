"""Helpers the conformance suite's groups share (run.py): the session's assistive client, pictures, light mode, a fresh database."""
import os, subprocess

from kitapp import RESULTS, RUN, screenshot  # noqa: E402


SESSION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib", "session.sh")


def assistive_now():
    """Whether the session says an assistive client reads (tests/lib/session.sh), for windows
    started now."""
    try:
        return open(os.path.join(os.environ["SESS_STATE"], "assistive")).read().strip() == "on"
    except (KeyError, OSError):
        return False


def set_assistive(on):
    subprocess.run([SESSION, "assistive", "on" if on else "off"], check=True, timeout=20)


def shot(a, name):
    screenshot(a, os.path.join(RESULTS, f"{name}.png"))


def light(a):
    """Start in light, as the proof's reference screenshots are. Without this the window follows
    the session's colour scheme, and the build machine's desktop portal answers late (about
    10 s), so the first seconds are drawn dark (the proof's build does the same)."""
    a.probe({"op": "appearance", "dark": False})


def fresh_db(name):
    db = os.path.join(RUN, name)
    for f in (db, db + "-wal", db + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    return db
