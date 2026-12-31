"""A pretend desktop portal on the session bus, for the folder dialog's checks (chooseFolder.test.mjs
and packages/components/test/folder_choice.py). Not the real front end: it does what each check says,
also what no real one does.

    python3 -I portalStandIn.py [no-chooser]

It takes the name org.freedesktop.portal.Desktop. Each line of its input is a command, as JSON, and
each line of its output an event:

    {"do": "respond", "code": 0, "uris": [...]}   the answer to the last call
    {"do": "spoof", "code": 0, "uris": [...]}     the same, sent by another connection
    {"do": "next", "how": [...]}                  how the next call is served (below)
    {"do": "release"} / {"do": "own"}             gives the name up, takes it again
    {"do": "chooser", "on": false}                takes the file chooser away, or back
    {"do": "exit"}

How: "early" answers before the call's own reply, with "uris"; "otherPath" serves the request on a
path of its own, as a portal from before `handle_token`; "silent" never replies.

Events: {"ready": true}, {"call": {parent, title, options, path, sender}}, {"closed": path},
{"asked": "version"}, {"registered": app id}, and {"done": command} once a command is carried out.
"""
import json
import sys
import threading

from gi.repository import Gio, GLib

NAME, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
NODE = Gio.DBusNodeInfo.new_for_xml("""<node>
<interface name="org.freedesktop.portal.FileChooser">
<method name="OpenFile"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="o" direction="out"/></method><property name="version" type="u" access="read"/></interface>
<interface name="org.freedesktop.portal.Request"><method name="Close"/></interface>
<interface name="org.freedesktop.host.portal.Registry">
<method name="Register"><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/></method></interface>
</node>""")
CHOOSER, REQUEST, REGISTRY = NODE.interfaces


def say(event):
    print(json.dumps(event), flush=True)


def connect():
    address = Gio.dbus_address_get_for_bus_sync(Gio.BusType.SESSION, None)
    flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
    return Gio.DBusConnection.new_for_address_sync(address, flags, None, None)


class Portal:
    def __init__(self, has_chooser):
        self.connection, self.other = connect(), connect()
        self.chooser, self.request, self.sender, self.how, self.requests = None, None, None, {"how": []}, {}
        self.connection.register_object(PATH, REGISTRY, self.call, None, None)
        if has_chooser:
            self.set_chooser(True)
        self.own()

    def own(self):
        # 4: do not wait in line. 1: the name is ours; else another stand-in was left running.
        if self.name("RequestName", GLib.Variant("(su)", (NAME, 4))) != (1,):
            sys.exit("portalStandIn: another one has the name")

    def name(self, method, arguments):
        answer = self.connection.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", method, arguments, None, 0, 5000, None)
        return answer.unpack()

    def set_chooser(self, is_on):
        if is_on and not self.chooser:
            self.chooser = self.connection.register_object(PATH, CHOOSER, self.call, self.property, None)
        elif not is_on and self.chooser:
            self.connection.unregister_object(self.chooser)
            self.chooser = None

    def property(self, *_):
        say({"asked": "version"})
        return GLib.Variant("u", 4)

    def answer(self, connection, path, code, uris):
        results = {"uris": GLib.Variant("as", uris)} if code == 0 else {}
        connection.emit_signal(self.sender, path, REQUEST.name, "Response", GLib.Variant("(ua{sv})", (code, results)))
        connection.flush_sync(None)

    def call(self, _connection, sender, path, _interface, method, arguments, invocation):
        if method == "Register":
            say({"registered": arguments.unpack()[0]})
            return invocation.return_value(None)
        if method == "Close":
            say({"closed": path})
            return invocation.return_value(None)
        parent, title, options = arguments.unpack()
        if "current_folder" in options:
            options["current_folder"] = list(bytes(options["current_folder"]))
        how, self.how = self.how, {"how": []}
        self.sender = sender
        token = options.get("handle_token", "")
        handle = f"{PATH}/request/{sender[1:].replace('.', '_')}/{token}"
        if "otherPath" in how["how"]:
            handle = f"{PATH}/request/of_its_own/{token}"
        self.request = handle
        if handle not in self.requests:
            self.requests[handle] = self.connection.register_object(handle, REQUEST, self.call, None, None)
        say({"call": {"parent": parent, "title": title, "options": options, "path": handle, "sender": sender}})
        if "silent" in how["how"]:
            self.silent = invocation
            return None
        if "early" in how["how"]:
            self.answer(self.connection, handle, 0, how["uris"])
        invocation.return_value(GLib.Variant("(o)", (handle,)))

    def serve(self, command):
        what = command["do"]
        if what == "respond":
            self.answer(self.connection, self.request, command["code"], command.get("uris", []))
        elif what == "spoof":
            self.answer(self.other, self.request, command["code"], command.get("uris", []))
        elif what == "next":
            self.how = command
        elif what == "release":
            self.name("ReleaseName", GLib.Variant("(s)", (NAME,)))
        elif what == "own":
            self.own()
        elif what == "chooser":
            self.set_chooser(command["on"])
        elif what == "exit":
            loop.quit()
        say({"done": what})


portal = Portal("no-chooser" not in sys.argv)
loop = GLib.MainLoop()


def read():
    for line in sys.stdin:
        GLib.idle_add(lambda command=json.loads(line): portal.serve(command) and False)
    GLib.idle_add(loop.quit)


threading.Thread(target=read, daemon=True).start()
say({"ready": True})
loop.run()
