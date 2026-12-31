"""What AddFull with `read` does to a right that the app has on the same file, with and without
reusing the document: printed, for the record."""
import os, sys
import gi

gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

app, path = sys.argv[1], sys.argv[2]
bus = Gio.bus_get_sync(Gio.BusType.SESSION)


def call(member, args, fds=None):
    reply = bus.call_with_unix_fd_list_sync("org.freedesktop.portal.Documents", "/org/freedesktop/portal/documents", "org.freedesktop.portal.Documents", member, args, None, 0, 5000, fds, None)
    return reply[0].unpack()


def add(flags, rights):
    fds = Gio.UnixFDList.new()
    handle = fds.append(os.open(path, os.O_PATH))
    return call("AddFull", GLib.Variant("(ahusas)", ([handle], flags, app, rights)), fds)[0][0]


def rights(doc):
    return call("Info", GLib.Variant("(s)", (doc,)))[1].get(app)


for flags, said in ((1, "reusing the document"), (0, "a document of its own, as the opener asks")):
    first = add(flags, ["read", "write"])
    second = add(flags, ["read"])
    print(f"{said}: the first document now has {rights(first)}; the second {'is the same one' if second == first else 'is another'}, with {rights(second)}")
