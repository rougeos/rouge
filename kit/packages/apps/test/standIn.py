"""Stand-ins on the session bus of this folder's tests, for what no test container has.

    python3 standIn.py manager FILE [ANSWER ...]
    python3 standIn.py documents FILE MOUNT [ANSWER ...]
    python3 standIn.py ending ID MS
    python3 standIn.py closing ID FILE
    python3 standIn.py taking ID FILE
    python3 standIn.py busy ID FILE
    python3 standIn.py leaving ID
    python3 standIn.py service

- `manager`: the person's service manager, for the one call that starts a program: it writes what it
  was asked to FILE, as JSON, starts the program as it was told, and says how that went once its
  answer is sent, after the same for a job that is not ours. Each ANSWER is for one call, in order, and
  then it starts nothing: `silent` never answers, `error:NAME` answers with that error, `job:RESULT` with
  a job that ends so, and `job` with one whose end is never told.
- `documents`: the document portal, for the one call that gives an app a file: each is a line of FILE, as
  JSON: the app, the flags, the rights and what the descriptors lead to. Each ANSWER is for one call, in
  order, and then every other gives a document of MOUNT: `silent` never answers, `refused` answers with
  an error, `none` with no document, `badId` with an id that is a path, `noMount` without saying where.
- `ending`: an app that is asked to open a file as it ends. It answers so after MS milliseconds, and
  its name is free again.
- `closing`: an app that was started by the bus and closes before it is loaded. It prints "asked" as a launch
  comes, and once FILE is there answers that it did not start.
- `taking`: an app that takes every launch. Each is a line of FILE, as JSON: its files' addresses (null
  when it is only asked to come forward) and the token it carries; one that asks for an action has its
  name as `action`.
- `leaving`: an app whose first thread ends once it owns its name, while another goes on and holds the
  name. A crashed or killed program is so for a moment; this one stays until it is killed.
- `busy`: the same, but it answers every one that it is judging another open.
- `service`: the desktop's portal service, as it asks Files for a dialog. It does what each line of its
  input says, as JSON: `{"owns": true}` takes the service's name and false lets it go;
  `{"n": 1, "member": "Choose", "args": "('1', 'open', @a{sv} {})"}` calls Files, with GVariant's text. Its
  output has a line for each: `{"owns": true}`, and `{"n": 1}` with the answer's `body` and the facts of the
  descriptors that came with it, or with the name of the `error`. It does not wait for one answer before the
  next call.

Prints "ready" once it owns its name (`service`: once it is on the bus). Built on GIO through ctypes, as tests/lib/fake_portal.py."""
import ctypes, fcntl, json, os, select, subprocess, sys, threading, time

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
numbers = {
    b"b": declare(glib, "g_variant_get_boolean", I, P),
    b"y": declare(glib, "g_variant_get_byte", ctypes.c_ubyte, P),
    b"u": uint_of,
    b"h": declare(glib, "g_variant_get_handle", I, P),
    b"t": declare(glib, "g_variant_get_uint64", ctypes.c_uint64, P),
}
inside = declare(glib, "g_variant_get_variant", P, P)
count = declare(glib, "g_variant_n_children", ctypes.c_size_t, P)
child = declare(glib, "g_variant_get_child_value", P, P, ctypes.c_size_t)
iterate = declare(glib, "g_main_context_iteration", I, P, I)
Answered = ctypes.CFUNCTYPE(None, P, P, P)
begin = declare(gio, "g_dbus_connection_call_with_unix_fd_list", None, P, S, S, S, S, P, P, I, I, P, P, Answered, P)
finish = declare(gio, "g_dbus_connection_call_with_unix_fd_list_finish", P, P, P, P, P)
steal = declare(gio, "g_unix_fd_list_steal_fds", ctypes.POINTER(I), P, P)
error_name = declare(gio, "g_dbus_error_get_remote_error", S, P)
message_of = declare(gio, "g_dbus_method_invocation_get_message", P, P)
fds_of = declare(gio, "g_dbus_message_get_unix_fd_list", P, P)

MANAGER = """<node><interface name="org.freedesktop.systemd1.Manager">
<method name="StartTransientUnit"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a(sv)" direction="in"/><arg type="a(sa(sv))" direction="in"/><arg type="o" direction="out"/></method>
<signal name="JobRemoved"><arg type="u"/><arg type="o"/><arg type="s"/><arg type="s"/></signal>
</interface></node>"""
DOCUMENTS = """<node><interface name="org.freedesktop.portal.Documents">
<method name="AddFull"><arg type="ah" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="as" direction="out"/><arg type="a{sv}" direction="out"/></method>
</interface></node>"""
APPLICATION = """<node><interface name="org.freedesktop.Application">
<method name="Activate"><arg type="a{sv}" direction="in"/></method>
<method name="Open"><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/></method>
<method name="ActivateAction"><arg type="s" direction="in"/><arg type="av" direction="in"/><arg type="a{sv}" direction="in"/></method>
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
    if kind in numbers:
        return bool(numbers[kind](v)) if kind == b"b" else numbers[kind](v)
    return value(inside(v)) if kind == b"v" else [value(child(v, i)) for i in range(count(v))]


def own(conn, name):
    # 4: owned now or not at all. 1: it is ours.
    reply = call(conn, b"org.freedesktop.DBus", b"/org/freedesktop/DBus", b"org.freedesktop.DBus", b"RequestName", variant("('%s', uint32 4)" % name), None, 0, 5000, None, None)
    if not reply or uint_of(child(reply, 0)) != 1:
        sys.exit("no name")


def serve(name, path, xml, interface, on_call):
    """Owns `name` with one object, whose calls go to on_call(connection, parameters, invocation)."""
    conn = bus_get(2, None, None)  # G_BUS_TYPE_SESSION
    table = VTable(Method(lambda c, _s, _p, _i, _m, params, invocation, _d: on_call(c, params, invocation)), None, None)
    if not register(conn, path.encode(), interface_of(node_for_xml(xml.encode(), None), interface.encode()), ctypes.byref(table), None, None, None):
        sys.exit("no object")
    own(conn, name)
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


def facts(fd):
    """What a descriptor leads to, which it then closes."""
    about, to = os.fstat(fd), os.readlink("/proc/self/fd/%d" % fd)
    flags = fcntl.fcntl(fd, fcntl.F_GETFL)
    os.close(fd)
    return {"to": to, "leadsOnly": bool(flags & os.O_PATH), "device": about.st_dev, "inode": about.st_ino}


def documents(file, mount, answers):
    given = [0]

    def add(_conn, params, invocation):
        _handles, flags, app, permissions = value(params)
        count_of = I()
        files = fds_of(message_of(invocation))
        fds = steal(files, ctypes.byref(count_of)) if files else []
        with open(file, "a") as f:
            f.write(json.dumps({"app": app, "flags": flags, "permissions": permissions, "files": [facts(fds[i]) for i in range(count_of.value)]}) + "\n")
        kind = answers.pop(0) if answers else "given"
        if kind == "silent":
            return
        if kind == "refused":
            refuse(invocation, b"org.freedesktop.portal.Error.NotAllowed", b"as the test asks")
            return
        given[0] += 1
        ids = {"none": "@as []", "badId": "['a/b']"}.get(kind, "['d%d']" % given[0])
        where = "@a{sv} {}" if kind == "noMount" else "{'mountpoint': <b'%s'>}" % mount
        answer(invocation, variant("(%s, %s)" % (ids, where)))

    serve("org.freedesktop.portal.Documents", "/org/freedesktop/portal/documents", DOCUMENTS, "org.freedesktop.portal.Documents", add)


def ending(name, ms):
    def open_file(conn, _params, invocation):
        time.sleep(ms / 1000)
        refuse(invocation, b"com.rougeos.Launch.Ending", b"it is ending")
        flush(conn, None, None)
        os._exit(0)

    serve(name, "/" + name.replace(".", "/"), APPLICATION, "org.freedesktop.Application", open_file)


def closing(name, file):
    def open_file(conn, _params, invocation):
        print("asked", flush=True)
        while not os.path.exists(file):
            time.sleep(0.02)
        refuse(invocation, b"com.rougeos.Launch.DidNotStart", name.encode())
        flush(conn, None, None)

    serve(name, "/" + name.replace(".", "/"), APPLICATION, "org.freedesktop.Application", open_file)


def taking(name, file, is_busy=False):
    def open_file(_conn, params, invocation):
        *files, data = value(params)
        # An action's name and its input come before its data; addresses come alone.
        action = {"action": files[0]} if len(files) == 2 else {}
        files = [] if action else files
        # Under both of its names, or each when they differ (T1296).
        new, old = (dict(data).get(name) for name in ("activation-token", "desktop-startup-id"))
        with open(file, "a") as f:
            is_new = {"isInNewWindow": True} if dict(data).get("x-rouge-new-window") is True else {}
            f.write(json.dumps({"files": files[0] if files else None, "token": new if new == old else [new, old], **is_new, **action}) + "\n")
        if is_busy:
            refuse(invocation, b"com.rougeos.Launch.Busy", b"it judges another")
        else:
            answer(invocation, None)

    serve(name, "/" + name.replace(".", "/"), APPLICATION, "org.freedesktop.Application", open_file)


def leaving(name):
    own(bus_get(2, None, None), name)
    threading.Thread(target=time.sleep, args=(60,)).start()
    print("ready", flush=True)
    ctypes.CDLL(None).pthread_exit(None)


def service():
    conn = bus_get(2, None, None)
    name = "org.freedesktop.impl.portal.desktop.rouge"

    def say(line):
        print(json.dumps(line), flush=True)

    def hold(is_ours):
        method, args = (b"RequestName", "('%s', uint32 4)") if is_ours else (b"ReleaseName", "('%s',)")
        call(conn, b"org.freedesktop.DBus", b"/org/freedesktop/DBus", b"org.freedesktop.DBus", method, variant(args % name), None, 0, 5000, None, None)
        say({"owns": is_ours})

    def answered(_conn, result, n):
        files, error, count_of = P(), P(), I()
        body = finish(conn, ctypes.byref(files), result, ctypes.byref(error))
        if not body:
            say({"n": n, "error": (error_name(error) or b"none").decode()})
            return
        fds = steal(files, ctypes.byref(count_of)) if files else []
        say({"n": n, "body": value(body), "files": [facts(fds[i]) for i in range(count_of.value)]})

    on_answer = Answered(answered)
    print("ready", flush=True)
    rest = b""
    while True:
        while iterate(None, 0):
            pass
        if not select.select([0], [], [], 0.005)[0]:
            continue
        read = os.read(0, 1 << 16)
        if not read:
            return
        *lines, rest = (rest + read).split(b"\n")
        for line in map(json.loads, lines):
            if "owns" in line:
                hold(line["owns"])
                continue
            path, interface = b"/com/rougeos/Files", b"com.rougeos.FileDialogs1"
            # It starts nothing (1), and has no bound of its own: a person takes the time they take.
            begin(conn, b"com.rougeos.Files", path, interface, line["member"].encode(), variant(line["args"]), None, 1, 0x7FFFFFFF, None, None, on_answer, line["n"])


if sys.argv[1] == "manager":
    manager(sys.argv[2], sys.argv[3:])
elif sys.argv[1] == "documents":
    documents(sys.argv[2], sys.argv[3], sys.argv[4:])
elif sys.argv[1] == "service":
    service()
elif sys.argv[1] == "closing":
    closing(sys.argv[2], sys.argv[3])
elif sys.argv[1] == "leaving":
    leaving(sys.argv[2])
elif sys.argv[1] in ("taking", "busy"):
    taking(sys.argv[2], sys.argv[3], sys.argv[1] == "busy")
else:
    ending(sys.argv[2], int(sys.argv[3]))
