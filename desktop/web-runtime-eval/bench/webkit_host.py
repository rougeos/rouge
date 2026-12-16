#!/usr/bin/env python3
"""A shared WebKitGTK engine: one process, started once, that opens each app as a window on a
request written to its Unix socket ({"url", "app"} per line). One network process is shared by
all views of the default network session; WebKit gives each view its own web process.
    webkit_host.py SOCKET
"""
import json, os, socket, sys
import gi
gi.require_version("Gtk", "4.0")
gi.require_version("WebKit", "6.0")
from gi.repository import GLib, Gtk, WebKit  # noqa: E402

path = sys.argv[1]
Gtk.init()
keep = []


def open_app(url, name):
    win = Gtk.Window(title=name, default_width=800, default_height=600)
    view = WebKit.WebView()
    view.load_uri(url)
    win.set_child(view)
    win.present()
    keep.append(win)


def on_conn(fd, cond):
    conn, _ = srv.accept()
    data = b""
    while not data.endswith(b"\n"):
        chunk = conn.recv(4096)
        if not chunk:
            break
        data += chunk
    for line in data.decode().splitlines():
        req = json.loads(line)
        open_app(req["url"], req["app"])
    conn.sendall(b"ok\n")
    conn.close()
    return True


try:
    os.unlink(path)
except FileNotFoundError:
    pass
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(path)
srv.listen(8)
GLib.unix_fd_add_full(GLib.PRIORITY_DEFAULT, srv.fileno(), GLib.IOCondition.IN, on_conn)
print("listening", flush=True)
GLib.MainLoop().run()  # stays up with no window, as a system service would
