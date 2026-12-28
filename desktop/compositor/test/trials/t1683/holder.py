import sys, json, base64, gi
gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk, Gdk
def activate(app):
    win = Gtk.ApplicationWindow(application=app, title="holder"); win.set_default_size(220, 120)
    e = Gtk.Entry(); win.set_child(e); clip = Gdk.Display.get_default().get_clipboard()
    def cmd(ch, _):
        line = sys.stdin.readline()
        if line.startswith("copy "):
            d = json.loads(line[5:]); clip.set_content(Gdk.ContentProvider.new_union([Gdk.ContentProvider.new_for_bytes(k, GLib.Bytes.new(base64.b64decode(v))) for k, v in d.items()])); print("OK", flush=True)
        elif line.startswith("read"):
            def done(c, r):
                try: t = c.read_text_finish(r)
                except Exception as x: t = f"(none: {x})"
                print("TEXT " + json.dumps(t), flush=True)
            clip.read_text_async(None, done)
        return bool(line)
    GLib.io_add_watch(0, GLib.IO_IN, cmd); win.present()
app = Gtk.Application(application_id="org.example.Holder"); app.connect("activate", activate); sys.exit(app.run([]))
