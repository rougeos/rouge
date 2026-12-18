#!/usr/bin/env python3
"""Runs inside the GPU VM next to the canvas's sway (started by guest-canvas.sh).

Makes the guest's display follow the UTM window. When the window is resized or made full
screen, UTM asks for the new size through the SPICE agent channel; QEMU hands it to the
virtio-gpu device, and the kernel makes it the connector's preferred mode (first line of
/sys/class/drm/<connector>/modes). sway does not act on that by itself (wlroots keeps the mode
list it read at start), so this sets the preferred size on the output as a custom mode.

The SPICE agent channel opens only while a session agent is connected to spice-vdagentd, and
the stock session agent needs an X server whose size matches the display (Xwayland under a
scaled sway reports the logical size, which breaks the pointer). So this script is the session
agent: it connects to spice-vdagentd and reports the display's real pixel size, which is what
the daemon's virtual tablet (the pointer while the agent is connected) is scaled to.

    guest-display.py [--scale N]     runs until killed
"""
import glob
import json
import os
import socket
import struct
import subprocess
import sys
import time

VDAGENTD_SOCK = "/run/spice-vdagentd/spice-vdagent-sock"
VDAGENTD_GUEST_XORG_RESOLUTION = 0  # enum vdagentd_messages, first entry


def log(msg):
    sys.stderr.write(f"[display {time.strftime('%H:%M:%S')}] {msg}\n")
    sys.stderr.flush()


def connector():
    for path in sorted(glob.glob("/sys/class/drm/card*-*")):
        try:
            with open(os.path.join(path, "status")) as f:
                if f.read().strip() == "connected":
                    return path
        except OSError:
            pass
    return None


def preferred_size(conn):
    try:
        with open(os.path.join(conn, "modes")) as f:
            first = f.readline().strip()
    except OSError:
        return None
    if "x" not in first:
        return None
    w, h = first.split("x", 1)
    return int(w), int("".join(c for c in h if c.isdigit()))


def sway_output():
    try:
        out = subprocess.run(["swaymsg", "-t", "get_outputs", "-r"], capture_output=True, text=True, timeout=5)
        outputs = json.loads(out.stdout or "[]")
    except Exception:
        return None
    for o in outputs:
        if o.get("active"):
            m = o.get("current_mode") or {}
            return o["name"], (m.get("width"), m.get("height"))
    return None


class Agent:
    """The session-agent side of spice-vdagentd's socket: report the display's size."""

    def __init__(self):
        self.sock = None

    def send(self, size):
        if not os.path.exists(VDAGENTD_SOCK):
            return
        for _ in range(2):
            try:
                if self.sock is None:
                    self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                    self.sock.connect(VDAGENTD_SOCK)
                    log("connected to spice-vdagentd")
                w, h = size
                body = struct.pack("<5i", w, h, 0, 0, 0)  # width, height, x, y, display id
                self.sock.sendall(struct.pack("<4I", VDAGENTD_GUEST_XORG_RESOLUTION, w, h, len(body)) + body)
                return
            except OSError as e:
                log(f"spice-vdagentd: {e}")
                self.close()

    def drain(self):
        """Read and drop what the daemon sends (version, device info); notice a closed socket."""
        if self.sock is None:
            return True
        try:
            while True:
                data = self.sock.recv(65536, socket.MSG_DONTWAIT)
                if not data:
                    self.close()
                    return False
        except BlockingIOError:
            return True
        except OSError:
            self.close()
            return False

    def close(self):
        if self.sock is not None:
            self.sock.close()
            self.sock = None


def main():
    scale = None
    if "--scale" in sys.argv:
        scale = sys.argv[sys.argv.index("--scale") + 1]
    agent = Agent()
    seen = None  # the last size UTM asked for
    reported = None
    while True:
        conn = connector()
        want = preferred_size(conn) if conn else None
        out = sway_output()
        if want and out:
            name, current = out
            # Act on each new request from UTM (a mode set by hand stays until the next one).
            if want != seen:
                seen = want
                if want == current:
                    want = None
            else:
                want = None
            if want:
                log(f"UTM asks for {want[0]}x{want[1]} (now {current[0]}x{current[1]})")
                # At 60 Hz: without a rate the output runs at "0 Hz" and frames come about 10 %
                # slower (T186).
                subprocess.run(["swaymsg", f"output {name} mode --custom {want[0]}x{want[1]}@60Hz"],
                               capture_output=True, timeout=5)
                if scale:
                    subprocess.run(["swaymsg", f"output {name} scale {scale}"], capture_output=True, timeout=5)
            out = sway_output()
            if out and (out[1] != reported or not agent.drain()):
                agent.send(out[1])
                reported = out[1] if agent.sock else None
        time.sleep(0.25)


if __name__ == "__main__":
    main()
