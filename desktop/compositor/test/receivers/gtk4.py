"""A GTK 4 receiver, run inside a Flatpak runtime by run.py: says what is dropped on it. `eager`: it reads as
the drag comes over, as Chromium does, and says it at the drop."""
import sys

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, Gio, GLib, Gtk  # noqa: E402

mode, kind = sys.argv[1], sys.argv[2]
MIME = {"files": "text/uri-list", "text": "text/plain;charset=utf-8", "picture": "image/png"}[kind]


def say(line):
    print(line, flush=True)


def read(drop, done):
    def opened(drop, result):
        stream, _ = drop.read_finish(result)
        out = Gio.MemoryOutputStream.new_resizable()

        def spliced(out, result):
            out.splice_finish(result)
            done(out.steal_as_bytes().get_size())

        out.splice_async(stream, Gio.OutputStreamSpliceFlags.CLOSE_SOURCE | Gio.OutputStreamSpliceFlags.CLOSE_TARGET,
                         GLib.PRIORITY_DEFAULT, None, spliced)

    drop.read_async([MIME], GLib.PRIORITY_DEFAULT, None, opened)


def activate(app):
    window = Gtk.ApplicationWindow(application=app, default_width=500, default_height=450, title="gtk4")
    area = Gtk.Box(hexpand=True, vexpand=True)
    window.set_child(area)
    if mode != "none":
        held = {}
        target = Gtk.DropTargetAsync.new(Gdk.ContentFormats.new([MIME]), Gdk.DragAction.COPY)

        def got(size, drop):
            say(f"GOT {size}")
            drop.finish(Gdk.DragAction.COPY)

        def entered(target, drop, x, y):
            if mode == "eager" and drop not in held:
                held[drop] = [None, False]

                def read_all(size):
                    held[drop][0] = size
                    if held[drop][1]:
                        got(size, drop)

                read(drop, read_all)
            return Gdk.DragAction.COPY

        def dropped(target, drop, x, y):
            if mode != "eager":
                read(drop, lambda size: got(size, drop))
            elif held[drop][0] is not None:
                got(held[drop][0], drop)
            else:
                held[drop][1] = True
            return True

        target.connect("drag-enter", entered)
        target.connect("drop", dropped)
        area.add_controller(target)
    window.present()
    say("READY")


app = Gtk.Application(application_id="org.rouge.Receiver", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", activate)
app.run([])
