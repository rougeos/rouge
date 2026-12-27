# A stand-in for the desktop's portal backend: the settings interface with one namespace of ours,
# and a method that changes its value and signals it. Also the one question the front end asks the
# document portal as it starts.
from gi.repository import Gio, GLib

OURS = "com.rougeos.desktop.keyboard"
value = ["command"]
XML = """<node>
 <interface name="org.freedesktop.impl.portal.Settings">
  <method name="ReadAll"><arg type="as" direction="in"/><arg type="a{sa{sv}}" direction="out"/></method>
  <method name="Read"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
  <signal name="SettingChanged"><arg type="s"/><arg type="s"/><arg type="v"/></signal>
  <property name="version" type="u" access="read"/>
 </interface>
 <interface name="com.rougeos.Trial"><method name="Flip"/></interface>
 <interface name="org.freedesktop.portal.Documents">
  <method name="GetMountPoint"><arg type="ay" direction="out"/></method>
  <property name="version" type="u" access="read"/>
 </interface>
</node>"""


def call(connection, sender, path, interface, method, arguments, invocation):
    if method == "ReadAll":
        invocation.return_value(GLib.Variant("(a{sa{sv}})", ({OURS: {"shortcut-key": GLib.Variant("s", value[0])}},)))
    elif method == "Read":
        namespace, key = arguments.unpack()
        if (namespace, key) == (OURS, "shortcut-key"):
            invocation.return_value(GLib.Variant("(v)", (GLib.Variant("s", value[0]),)))
        else:
            invocation.return_dbus_error("org.freedesktop.portal.Error.NotFound", "no such setting")
    elif method == "Flip":
        value[0] = "control" if value[0] == "command" else "command"
        connection.emit_signal(None, "/org/freedesktop/portal/desktop", "org.freedesktop.impl.portal.Settings", "SettingChanged",
                               GLib.Variant("(ssv)", (OURS, "shortcut-key", GLib.Variant("s", value[0]))))
        invocation.return_value(None)
    else:
        invocation.return_value(GLib.Variant("(ay)", (b"/nowhere\0",)))


node = Gio.DBusNodeInfo.new_for_xml(XML)
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
for path, wanted in (("/org/freedesktop/portal/desktop", node.interfaces[:2]), ("/org/freedesktop/portal/documents", node.interfaces[2:])):
    for interface in wanted:
        bus.register_object(path, interface, call, lambda *_: GLib.Variant("u", 1), None)
for name in ("org.freedesktop.impl.portal.desktop.rouge", "org.freedesktop.portal.Documents"):
    bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
                  GLib.Variant("(su)", (name, 4)), None, 0, 5000, None)
print("ready", flush=True)
GLib.MainLoop().run()
