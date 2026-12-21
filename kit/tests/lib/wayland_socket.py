"""Runs a command on a Wayland connection handed over as a descriptor, as our compositor starts the
shell's processes (T241): connects to the session's display ($XDG_RUNTIME_DIR/$WAYLAND_DISPLAY),
passes the connected socket to the command as WAYLAND_SOCKET, and takes WAYLAND_DISPLAY out of its
environment, so the command cannot open a connection of its own.

    python3 -I tests/lib/wayland_socket.py COMMAND [ARG...]

Exits with the command's status (it replaces this process).
"""
import os, socket, sys

if len(sys.argv) < 2:
    sys.exit("usage: wayland_socket.py COMMAND [ARG...]")
display = os.environ.get("WAYLAND_DISPLAY")
runtime = os.environ.get("XDG_RUNTIME_DIR")
if not display:
    sys.exit("wayland_socket: WAYLAND_DISPLAY is not set")
path = display if display.startswith("/") else os.path.join(runtime or "", display)
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect(path)
fd = s.detach()
os.set_inheritable(fd, True)
env = dict(os.environ)
env.pop("WAYLAND_DISPLAY", None)
env["WAYLAND_SOCKET"] = str(fd)
os.execvpe(sys.argv[1], sys.argv[1:], env)
