"""A stand-in for the desktop's Settings portal on the test session's bus (T330): it owns
org.freedesktop.portal.Desktop and answers org.freedesktop.portal.Settings for the system's
appearance (org.freedesktop.appearance color-scheme: 0 no preference, 1 dark, 2 light; and
reduced-motion, 1 on, and accent-color, where the state gives them) and our desktop's key for
shortcuts (com.rougeos.desktop.keyboard shortcut-key).

    python3 tests/lib/fake_portal.py STATE

STATE is a JSON file, read again every 50 ms (a question is answered as it comes):

    {"scheme": 2, "delay": 0}

- `scheme`: the color-scheme answered; a new value is sent as SettingChanged, as a desktop does
  when its appearance is switched. `null` at the start: no Settings interface at all, as a portal
  with no backend (the image's case): every call fails with "No such interface".
- `shortcut`: the shortcut-key answered, a string; a new value is sent as SettingChanged. Without
  it the key is NotFound.
- `shortcutDelay`: seconds before the first answer about that key (a portal that is late); read at
  the start only. Nothing else is answered meanwhile.
- `tells`: at the start, sends SettingChanged for the value once the name is owned, as our desktop's
  portal does when the front end comes back (T2124); read at the start only.
- `motion`: the reduced-motion answered, sent as SettingChanged when it changes; absent at the
  start, the key is NotFound.
- `accent`: the accent-color answered, "#rrggbb"; as `motion` for a change and without it.
- `delay`: seconds before the first answer to each client (an answer that comes after its first
  frame); read at the start only.

Prints "fake-portal: ready" once it owns the name. Any other key is answered NotFound.

Built on GIO through ctypes, because the test container has GLib but no D-Bus module for Python."""
import ctypes, json, sys, time

gio = ctypes.CDLL("libgio-2.0.so.0")
glib = ctypes.CDLL("libglib-2.0.so.0")

P = ctypes.c_void_p
gio.g_bus_get_sync.restype = P
gio.g_bus_get_sync.argtypes = [ctypes.c_int, P, P]
gio.g_dbus_node_info_new_for_xml.restype = P
gio.g_dbus_node_info_new_for_xml.argtypes = [ctypes.c_char_p, P]
gio.g_dbus_node_info_lookup_interface.restype = P
gio.g_dbus_node_info_lookup_interface.argtypes = [P, ctypes.c_char_p]
gio.g_dbus_connection_register_object.restype = ctypes.c_uint
gio.g_dbus_connection_register_object.argtypes = [P, ctypes.c_char_p, P, P, P, P, P]
gio.g_dbus_connection_call_sync.restype = P
gio.g_dbus_connection_call_sync.argtypes = [P, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, P, P, ctypes.c_int, ctypes.c_int, P, P]
gio.g_dbus_connection_emit_signal.restype = ctypes.c_int
gio.g_dbus_connection_emit_signal.argtypes = [P, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, P, P]
gio.g_dbus_connection_flush_sync.argtypes = [P, P, P]
gio.g_dbus_method_invocation_return_value.argtypes = [P, P]
gio.g_dbus_method_invocation_return_dbus_error.argtypes = [P, ctypes.c_char_p, ctypes.c_char_p]
glib.g_variant_parse.restype = P
glib.g_variant_parse.argtypes = [P, ctypes.c_char_p, P, P, P]
glib.g_variant_get_child_value.restype = P
glib.g_variant_get_child_value.argtypes = [P, ctypes.c_size_t]
glib.g_variant_get_string.restype = ctypes.c_char_p
glib.g_variant_get_string.argtypes = [P, P]
glib.g_variant_get_uint32.restype = ctypes.c_uint32
glib.g_variant_get_uint32.argtypes = [P]
glib.g_main_context_iteration.argtypes = [P, ctypes.c_int]
Tick = ctypes.CFUNCTYPE(ctypes.c_int, P)
glib.g_timeout_add.argtypes = [ctypes.c_uint, Tick, P]

PATH = b"/org/freedesktop/portal/desktop"
IFACE = b"org.freedesktop.portal.Settings"
XML = b"""<node><interface name="org.freedesktop.portal.Settings">
<method name="ReadAll"><arg type="as" direction="in"/><arg type="a{sa{sv}}" direction="out"/></method>
<method name="Read"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<method name="ReadOne"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<signal name="SettingChanged"><arg type="s"/><arg type="s"/><arg type="v"/></signal>
</interface></node>"""

MethodCall = ctypes.CFUNCTYPE(None, P, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, P, P, P)


class VTable(ctypes.Structure):
    _fields_ = [("method_call", MethodCall), ("get_property", P), ("set_property", P), ("padding", P * 8)]


def variant(text):
    v = glib.g_variant_parse(None, text.encode(), None, None, None)
    if not v:
        raise RuntimeError("bad variant: " + text)
    return v


def written(key, value):
    """The value of a key of org.freedesktop.appearance, as GVariant writes it."""
    if key != "accent-color":
        return "uint32 %d" % value
    return "(%r, %r, %r)" % tuple(int(value[i:i + 2], 16) / 255 for i in (1, 3, 5))


def read_state(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def main():
    state_path = sys.argv[1]
    state = read_state(state_path) or {}
    scheme = state.get("scheme")
    motion = state.get("motion")
    conn = gio.g_bus_get_sync(2, None, None)  # G_BUS_TYPE_SESSION
    if not conn:
        sys.exit("fake-portal: no session bus")

    def method_call(_conn, sender, _path, _iface, method, params, invocation, _data):
        if sender not in answered:
            answered.add(sender)
            time.sleep(float(state.get("delay") or 0))
        if method == b"ReadAll":
            keys = ", ".join("'%s': <%s>" % (k, written(k, v)) for k, v in current.items())
            gio.g_dbus_method_invocation_return_value(invocation, variant("({'org.freedesktop.appearance': {%s}},)" % keys))
            return
        ns = glib.g_variant_get_string(glib.g_variant_get_child_value(params, 0), None)
        key = glib.g_variant_get_string(glib.g_variant_get_child_value(params, 1), None)
        if (ns, key) == (b"com.rougeos.desktop.keyboard", b"shortcut-key") and shortcut[0] is not None:
            if late:
                time.sleep(late.pop())
            text = "(<'%s'>,)" if method == b"ReadOne" else "(<<'%s'>>,)"
            gio.g_dbus_method_invocation_return_value(invocation, variant(text % shortcut[0]))
            return
        if ns != b"org.freedesktop.appearance" or key.decode() not in current:
            gio.g_dbus_method_invocation_return_dbus_error(invocation, b"org.freedesktop.portal.Error.NotFound", b"Requested setting not found")
            return
        # ReadOne answers the value; the older Read wraps it once more.
        text = "(<%s>,)" if method == b"ReadOne" else "(<<%s>>,)"
        gio.g_dbus_method_invocation_return_value(invocation, variant(text % written(key.decode(), current[key.decode()])))

    shortcut = [state.get("shortcut")]
    late = [float(state["shortcutDelay"])] if state.get("shortcutDelay") else []
    current = {"color-scheme": scheme}
    if motion is not None:
        current["reduced-motion"] = motion
    if state.get("accent"):
        current["accent-color"] = state["accent"]
    answered = set()
    keep = []
    if scheme is not None:
        node = gio.g_dbus_node_info_new_for_xml(XML, None)
        iface = gio.g_dbus_node_info_lookup_interface(node, IFACE)
        vtable = VTable(MethodCall(method_call), None, None)
        keep.append(vtable)
        if not gio.g_dbus_connection_register_object(conn, PATH, iface, ctypes.byref(vtable), None, None, None):
            sys.exit("fake-portal: could not register the object")
    # DBUS_NAME_FLAG_DO_NOT_QUEUE (4): owned now or not at all.
    reply = gio.g_dbus_connection_call_sync(conn, b"org.freedesktop.DBus", b"/org/freedesktop/DBus", b"org.freedesktop.DBus",
                                            b"RequestName", variant("('org.freedesktop.portal.Desktop', uint32 4)"),
                                            None, 0, 5000, None, None)
    # 1: the primary owner. Anything else: another portal has the name.
    if not reply or glib.g_variant_get_uint32(glib.g_variant_get_child_value(reply, 0)) != 1:
        sys.exit("fake-portal: could not own the name")
    def tell(key):
        gio.g_dbus_connection_emit_signal(conn, None, PATH, IFACE, b"SettingChanged",
                                          variant("('org.freedesktop.appearance', '%s', <%s>)" % (key, written(key, current[key]))), None)
        gio.g_dbus_connection_flush_sync(conn, None, None)

    if state.get("tells"):
        tell("color-scheme")
    # Ends a wait for a question every 50 ms, for the state.
    tick = Tick(lambda _data: 1)
    glib.g_timeout_add(50, tick, None)
    print("fake-portal: ready", flush=True)
    while True:
        glib.g_main_context_iteration(None, 1)
        now = read_state(state_path)
        if now is not None and shortcut[0] is not None and now.get("shortcut") not in (None, shortcut[0]):
            shortcut[0] = now["shortcut"]
            gio.g_dbus_connection_emit_signal(conn, None, PATH, IFACE, b"SettingChanged",
                                              variant("('com.rougeos.desktop.keyboard', 'shortcut-key', <'%s'>)" % shortcut[0]), None)
            gio.g_dbus_connection_flush_sync(conn, None, None)
            print("fake-portal: shortcut-key %s" % shortcut[0], flush=True)
        for field, key in (("scheme", "color-scheme"), ("motion", "reduced-motion"), ("accent", "accent-color")):
            if now is None or scheme is None or key not in current or now.get(field) is None or now[field] == current[key]:
                continue
            current[key] = now[field]
            tell(key)
            print("fake-portal: %s %s" % (key, current[key]), flush=True)


if __name__ == "__main__":
    main()
