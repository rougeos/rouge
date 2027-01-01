"""Whether the test account's session is the one in front. Every press, move and key asks first.
Nothing here fails open: no answer, a late one, a strange one or an unknown state all mean stop."""
import json
import socket
import subprocess


class Stop(BaseException):
    """No input from here on: the run ends. A BaseException, so that no check swallows it."""


def run(*cmd, timeout=10):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)


def exchange(path, request, timeout=1.5):
    """One request on a new connection of the compositor's control socket, and its answer."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall(json.dumps(request).encode() + b"\n")
        data = b""
        while not data.endswith(b"\n"):
            got = s.recv(65536)
            if not got:
                raise RuntimeError("the control socket closed")
            data += got
    answer = json.loads(data)
    if answer.get("ok") is not True:
        raise RuntimeError(f"the compositor refused {request.get('cmd')}")
    return answer


def graphical_sessions():
    """Every login session of a person with a screen: [(user, terminal)]."""
    out = []
    listed = run("loginctl", "list-sessions", "--no-legend")
    if listed.returncode:
        raise Stop("the login service does not say which sessions there are")
    for line in listed.stdout.split("\n"):
        if not line.split():
            continue
        shown = run("loginctl", "show-session", line.split()[0], "-p", "Name", "-p", "VTNr", "-p", "Class", "-p", "Type")
        if shown.returncode:
            continue  # it ended between the two calls
        got = dict(x.split("=", 1) for x in shown.stdout.split("\n") if "=" in x)
        if got.get("Class") == "user" and got.get("Type") in ("wayland", "x11"):
            out.append((got.get("Name"), got.get("VTNr")))
    return out


class Front:
    def __init__(self, account, control):
        self.account, self.control = account, control
        mine = [vt for user, vt in graphical_sessions() if user == account]
        others = [user for user, _ in graphical_sessions() if user != account]
        if others:
            raise Stop("another account has a session with a screen")
        if len(mine) != 1 or not mine[0] or mine[0] == "0":
            raise Stop(f"the test account has {len(mine)} sessions with a screen, one wanted")
        self.tty = "tty" + mine[0]

    def others(self):
        """Another account with a session with a screen is a reason to stop too. Asked every few
        seconds: it takes the login service several calls."""
        try:
            if any(user != self.account for user, _ in graphical_sessions()):
                raise Stop("another account has a session with a screen")
        except Stop:
            raise
        except Exception as e:  # noqa: BLE001
            raise Stop(f"cannot tell who else is signed in ({type(e).__name__})") from None

    def check_own_lock(self):
        """The one case where a locked screen takes keys: the test account's own lock, its session in
        front and no other account's session with a screen. For typing its password, after a sleep."""
        try:
            with open("/sys/class/tty/tty0/active") as f:
                active = f.read().strip()
            if active != self.tty:
                raise Stop("another session is in front")
            lock = exchange(self.control, {"cmd": "lock_state"})["lock"]
            if lock.get("stage") != "locked" or lock.get("in_front") is not True:
                raise Stop(f"not the test session's own lock (stage {lock.get('stage')!r})")
        except Stop:
            raise
        except Exception as e:  # noqa: BLE001
            raise Stop(f"cannot tell whose lock this is ({type(e).__name__})") from None

    def check(self):
        try:
            with open("/sys/class/tty/tty0/active") as f:
                active = f.read().strip()
            if active != self.tty:
                raise Stop("another session is in front")
            lock = exchange(self.control, {"cmd": "lock_state"})["lock"]
            if lock.get("stage") != "open":
                raise Stop(f"the screen is locked (stage {lock.get('stage')!r})")
            if lock.get("in_front") is not True:
                raise Stop("the compositor says that its session is not in front")
        except Stop:
            raise
        except Exception as e:  # noqa: BLE001 - not knowing is a reason to stop
            raise Stop(f"cannot tell whether the test session is in front ({type(e).__name__})") from None
