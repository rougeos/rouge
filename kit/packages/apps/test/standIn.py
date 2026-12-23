"""Stand-ins on the session bus of openFile.test.mjs, for what no test container has.

    python3 standIn.py manager FILE [ANSWER ...]
    python3 standIn.py ending ID MS
    python3 standIn.py taking ID FILE
    python3 standIn.py busy ID FILE

- `manager`: the person's service manager, for the one call that starts a program: it writes what it
  was asked to FILE, as JSON, starts the program as it was told, and says how that went once its
  answer is sent, after the same for a job that is not ours. Each ANSWER is for one call, in order, and
  then it starts nothing: `silent` never answers, `error:NAME` answers with that error, `job:RESULT` with
  a job that ends so, and `job` with one whose end is never told.
- `ending`: an app that is asked to open a file as it ends. It answers so after MS milliseconds, and
  its name is free again.
- `taking`: an app that takes every launch. Each is a line of FILE, as JSON: its files' addresses (null
  when it is only asked to come forward) and the token it carries.
- `busy`: the same, but it answers every one that it is judging another open.

Prints "ready" once it owns its name. Built on GIO through ctypes, as tests/lib/fake_portal.py."""
import ctypes, json, os, subprocess, sys, time

gio = ctypes.CDLL("libgio-2.0.so.0")
glib = ctypes.CDLL("libglib-2.0.so.0")
P, S, I = ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int


def declare(lib, name, result, *args):
    f = getattr(lib, name)
    f.restype, f.argtypes = result, args
    return f


bus_get = declare(gio, "g_bus_get_sync", P, I, P, P)
node_for_xml = declare(gio, "g_dbus_node_info_new_for_xml", P, S, P)
interface_of = declare(gio, "g_dbus_node_info_lookup_interface", P, P, S)
register = declare(gio, "g_dbus_connection_register_object", ctypes.c_uint, P, S, P, P, P, P, P)
call = declare(gio, "g_dbus_connection_call_sync", P, P, S, S, S, S, P, P, I, I, P, P)
emit = declare(gio, "g_dbus_connection_emit_signal", I, P, S, S, S, S, P, P)
flush = declare(gio, "g_dbus_connection_flush_sync", I, P, P, P)
answer = declare(gio, "g_dbus_method_invocation_return_value", None, P, P)
refuse = declare(gio, "g_dbus_method_invocation_return_dbus_error", None, P, S, S)
parse = declare(glib, "g_variant_parse", P, P, S, P, P, P)
type_of = declare(glib, "g_variant_get_type_string", S, P)
string_of = declare(glib, "g_variant_get_string", S, P, P)
uint_of = declare(glib, "g_variant_get_uint32", ctypes.c_uint32, P)
inside = declare(glib, "g_variant_get_variant", P, P)
count = declare(glib, "g_variant_n_children", ctypes.c_size_t, P)
child = declare(glib, "g_variant_get_child_value", P, P, ctypes.c_size_t)
iterate = declare(glib, "g_main_context_iteration", I, P, I)

MANAGER = """<node><interface name="org.freedesktop.systemd1.Manager">
<method name="StartTransientUnit"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a(sv)" direction="in"/><arg type="a(sa(sv))" direction="in"/><arg type="o" direction="out"/></method>
<signal name="JobRemoved"><arg type="u"/><arg type="o"/><arg type="s"/><arg type="s"/></signal>
</interface></node>"""
APPLICATION = """<node><interface name="org.freedesktop.Application">
<method name="Activate"><arg type="a{sv}" direction="in"/></method>
<method name="Open"><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/></method>
</interface></node>"""

Method = ctypes.CFUNCTYPE(None, P, S, S, S, S, P, P, P)


class VTable(ctypes.Structure):
    _fields_ = [("method_call", Method), ("get_property", P), ("set_property", P), ("padding", P * 8)]


def variant(text):
    v = parse(None, text.encode(), None, None, None)
    if not v:
        raise RuntimeError("bad variant: " + text)
    return v


def value(v):
    kind = type_of(v)
    if kind in (b"s", b"o"):
        return string_of(v, None).decode()
    return value(inside(v)) if kind == b"v" else [value(child(v, i)) for i in range(count(v))]


def serve(name, path, xml, interface, on_call):
    """Owns `name` with one object, whose calls go to on_call(connection, parameters, invocation)."""
    conn = bus_get(2, None, None)  # G_BUS_TYPE_SESSION
    table = VTable(Method(lambda c, _s, _p, _i, _m, params, invocation, _d: on_call(c, params, invocation)), None, None)
    if not register(conn, path.encode(), interface_of(node_for_xml(xml.encode(), None), interface.encode()), ctypes.byref(table), None, None, None):
        sys.exit("no object")
    # 4: owned now or not at all. 1: it is ours.
    reply = call(conn, b"org.freedesktop.DBus", b"/org/freedesktop/DBus", b"org.freedesktop.DBus", b"RequestName", variant("('%s', uint32 4)" % name), None, 0, 5000, None, None)
    if not reply or uint_of(child(reply, 0)) != 1:
        sys.exit("no name")
    print("ready", flush=True)
    while True:
        iterate(None, 1)


def manager(file, answers):
    path = "/org/freedesktop/systemd1"
    interface = "org.freedesktop.systemd1.Manager"

    def start(conn, params, invocation):
        unit, mode, properties, _ = value(params)
        asked = dict(properties)
        with open(file, "w") as f:
            json.dump({"unit": unit, "mode": mode, "properties": asked}, f)
        kind, _, how = answers.pop(0).partition(":") if answers else ("start", "", "")
        if kind == "silent":
            return
        if kind == "error":
            refuse(invocation, how.encode(), b"as the test asks")
            return
        if kind == "start":
            program, args, _flags = asked["ExecStartEx"][0]
            try:
                subprocess.Popen(args, executable=program, cwd=asked["WorkingDirectory"], stdin=subprocess.DEVNULL)
                how = "done"
            except OSError:
                how = "failed"
        answer(invocation, variant("(objectpath '%s/job/7',)" % path))
        if not how:
            flush(conn, None, None)
            return
        for job, result in ((6, "failed" if how == "done" else "done"), (7, how)):
            text = "(uint32 %d, objectpath '%s/job/%d', '%s', '%s')" % (job, path, job, unit.replace("\\", "\\\\"), result)
            emit(conn, None, path.encode(), interface.encode(), b"JobRemoved", variant(text), None)
        flush(conn, None, None)

    serve("org.freedesktop.systemd1", path, MANAGER, interface, start)


def ending(name, ms):
    def open_file(conn, _params, invocation):
        time.sleep(ms / 1000)
        refuse(invocation, b"com.rougeos.Launch.Ending", b"it is ending")
        flush(conn, None, None)
        os._exit(0)

    serve(name, "/" + name.replace(".", "/"), APPLICATION, "org.freedesktop.Application", open_file)


def taking(name, file, is_busy=False):
    def open_file(_conn, params, invocation):
        *files, data = value(params)
        with open(file, "a") as f:
            f.write(json.dumps({"files": files[0] if files else None, "token": dict(data).get("activation-token")}) + "\n")
        if is_busy:
            refuse(invocation, b"com.rougeos.Launch.Busy", b"it judges another")
        else:
            answer(invocation, None)

    serve(name, "/" + name.replace(".", "/"), APPLICATION, "org.freedesktop.Application", open_file)


if sys.argv[1] == "manager":
    manager(sys.argv[2], sys.argv[3:])
elif sys.argv[1] in ("taking", "busy"):
    taking(sys.argv[2], sys.argv[3], sys.argv[1] == "busy")
else:
    ending(sys.argv[2], int(sys.argv[3]))
