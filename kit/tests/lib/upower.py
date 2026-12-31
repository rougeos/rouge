"""The power service (UPower) for the checks of the desktop's battery (T2223): desktop/system's stand-in
(fake-power) on a system bus of its own. It starts with a battery at 57% on battery power, an hour and a
half left. FAKE_POWER is its program, None where it is not built."""
import json, os, shutil, signal, subprocess, tempfile

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
FAKE_POWER = next((h for h in (os.path.join(KIT, "target", "addon", "kit-system-fake-power"),
                               os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system-fake-power")) if os.access(h, os.X_OK)), None)


class UPower:
    """A bus and, between `start` and `stop`, the service on it. `address` is the bus's."""

    def __init__(self):
        self.folder = tempfile.mkdtemp(prefix="menubar-upower-")
        daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                                 f"--address=unix:path={self.folder}/bus"], capture_output=True, text=True, check=True)
        self.address, pid = daemon.stdout.split()
        self.bus, self.proc = int(pid), None

    def start(self):
        self.proc = subprocess.Popen([FAKE_POWER], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                     env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=self.address))
        self.hears("fake-power: ready")

    def hears(self, want):
        line = self.proc.stdout.readline().strip()
        if line != want:
            raise RuntimeError(f"the stand-in power service said {line!r}, not {want!r}")

    def tell(self, **display):
        self.proc.stdin.write(json.dumps({"display": display}) + "\n")
        self.proc.stdin.flush()
        self.hears("fake-power: set")

    def say(self, **change):
        """A change of any form fake-power takes: `machine`, `line`, `display`."""
        self.proc.stdin.write(json.dumps(change) + "\n")
        self.proc.stdin.flush()
        self.hears("fake-power: set")

    def stop(self):
        if self.proc is not None:
            self.proc.stdin.close()
            self.proc.wait(5)
            self.proc = None

    def close(self):
        self.stop()
        os.kill(self.bus, signal.SIGTERM)
        shutil.rmtree(self.folder, ignore_errors=True)
