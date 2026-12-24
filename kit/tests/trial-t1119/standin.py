"""T1119's trial, never to land. In the place of a desktop's backend: takes the portal's Inhibit (or refuses it), and
the older screen saver name. Writes one line of JSON for each thing it hears.
    standin.py LOG [portal|refuse] [older]"""
import json, sys, time
import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

log, words = open(sys.argv[1], "a", buffering=1), sys.argv[2:]
PATH = "/org/freedesktop/portal/desktop"
IMPL = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.impl.portal.Inhibit">
<method name="Inhibit"><arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="a{sv}" direction="in"/></method>
<method name="CreateMonitor"><arg type="o" direction="in"/><arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="u" direction="out"/></method>
<method name="QueryEndResponse"><arg type="o" direction="in"/></method>
<signal name="StateChanged"><arg type="o"/><arg type="a{sv}"/></signal></interface></node>""").interfaces[0]
REQUEST = "org.freedesktop.impl.portal.Request"
SAVER = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.ScreenSaver">
<method name="Inhibit"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="u" direction="out"/></method>
<method name="UnInhibit"><arg type="u" direction="in"/></method><method name="SimulateUserActivity"/>
<method name="GetActive"><arg type="b" direction="out"/></method></interface></node>""").interfaces[0]
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
cookies = 0


def say(**what):
    log.write(json.dumps({"t": round(time.time(), 3), **what}) + "\n")


def portal(_, sender, path, interface, method, arguments, call):
    values = arguments.unpack()
    if method == "Inhibit":
        call.return_dbus_error("org.freedesktop.DBus.Error.Failed", "not held") if "refuse" in words else call.return_value(None)
    elif method == "CreateMonitor":
        say(what="monitor", app=values[2])
        call.return_value(GLib.Variant("(u)", (2,)))
    else:
        call.return_value(None)


def saver(_, sender, path, interface, method, arguments, call):
    global cookies
    values = arguments.unpack()
    if method == "Inhibit":
        cookies += 1
        say(what="hold", way="older", id=cookies, sender=sender, words=values, path=path)
        call.return_value(GLib.Variant("(u)", (cookies,)))
    elif method == "GetActive":
        call.return_value(GLib.Variant("(b)", (False,)))
    else:
        say(what="end" if method == "UnInhibit" else method, way="older", id=values[0] if values else 0)
        call.return_value(None)


if "portal" in words or "refuse" in words:
    bus.register_object(PATH, IMPL, portal, None, None)
    def on_message(connection, message, incoming):
        """In the bus's order: each Inhibit, and each Close, also of a request this never had."""
        if not incoming or message.get_message_type() != Gio.DBusMessageType.METHOD_CALL:
            return message
        if message.get_interface() == IMPL.name and message.get_member() == "Inhibit":
            handle, app, window, flags, options = message.get_body().unpack()
            say(what="refused" if "refuse" in words else "hold", way="portal", id=handle, app=app, window=window, flags=flags, options=options)
        if message.get_interface() == REQUEST:
            say(what="end", way="portal", id=message.get_path())
            connection.send_message(Gio.DBusMessage.new_method_reply(message), Gio.DBusSendMessageFlags.NONE)
            return None
        return message

    bus.add_filter(on_message)
    Gio.bus_own_name_on_connection(bus, "org.freedesktop.impl.portal.desktop.trial", 0, None, None)
if "older" in words:
    for place in ("/ScreenSaver", "/org/freedesktop/ScreenSaver"):
        bus.register_object(place, SAVER, saver, None, None)
    Gio.bus_own_name_on_connection(bus, "org.freedesktop.ScreenSaver", 0, None, None)
bus.signal_subscribe("org.freedesktop.DBus", "org.freedesktop.DBus", "NameOwnerChanged", None, None, 0,
                     lambda *a: a[5].unpack()[2] == "" and say(what="gone", sender=a[5].unpack()[0]))
say(what="ready")
GLib.MainLoop().run()
