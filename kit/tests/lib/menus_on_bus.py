"""The menus of an app's windows as the desktop reads them from the session bus (T741), for a check that
stands for the desktop or for another program: where the app said they are, and the calls. Needs PyGObject."""
from gi.repository import Gio, GLib

from wayland_log import OBJECT, requests

DESKTOP = "com.rougeos.Menus"
MENU = "com.canonical.dbusmenu"
BUS = "org.freedesktop.DBus"
DENIED = "org.freedesktop.DBus.Error.AccessDenied"
INVALID = "org.freedesktop.DBus.Error.InvalidArgs"
GONE = "org.freedesktop.DBus.Error.UnknownObject"


class Refused(Exception):
    """A call was answered with an error, by this name."""


class Program:
    """A connection to the bus, and the changes of menus that come to it: those that are sent to it, and to everyone."""

    def __init__(self, address):
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        self.bus = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)
        self.signals, self.sent_to = [], set()
        self.bus.add_filter(self.passes)
        self.bus.signal_subscribe(None, MENU, None, None, None, Gio.DBusSignalFlags.NONE,
                                  lambda _bus, _from, path, _of, member, args: self.signals.append((member, path, args.unpack())))

    def passes(self, _bus, message, is_incoming):
        if is_incoming and message.get_interface() == MENU:
            self.sent_to.add(message.get_destination())
        return message

    def call(self, to, path, interface, member, args=None):
        try:
            return self.bus.call_sync(to, path, interface, member, args, None, Gio.DBusCallFlags.NONE, 5000, None).unpack()
        except GLib.Error as e:
            raise Refused(Gio.DBusError.get_remote_error(e) or str(e)) from e

    def ask(self, member, *args):
        """Of the bus itself."""
        sig = "".join("u" if isinstance(a, int) else "s" for a in args)
        return self.call(BUS, "/org/freedesktop/DBus", BUS, member, GLib.Variant(f"({sig})", args))

    def take(self, name):
        """The name is this one's: whether it is now."""
        return self.ask("RequestName", name, 4) == (1,)

    def close(self):
        self.bus.close_sync(None)


def refusal(of):
    """The name of the error that a call is answered with; None where it is answered."""
    try:
        of()
    except Refused as e:
        return str(e)
    return None


class Of:
    """What `program` asks of the menus at an address."""

    def __init__(self, program, address):
        self.program, self.address = program, address

    def layout(self, id_, depth, names=()):
        return self.program.call(*self.address, MENU, "GetLayout", GLib.Variant("(iias)", (id_, depth, names)))[1]

    def about(self, id_):
        return self.program.call(*self.address, MENU, "AboutToShow", GLib.Variant("(i)", (id_,)))

    def event(self, id_, what):
        return self.program.call(*self.address, MENU, "Event", GLib.Variant("(isvu)", (id_, what, GLib.Variant("i", 0), 0)))

    def titles(self):
        """The bar's: each title with its number."""
        return {says["label"]: id_ for id_, says, _ in self.layout(0, 1)[2]}


def told_addresses(log):
    """Of each window of the app whose log (WAYLAND_DEBUG=client) this is, in the order they were made: what
    the compositor was told, and whether the address was taken back before the surface went."""
    of, by_surface, by_object = [], {}, {}
    for kind, id_, what, args in requests(log):
        ids = [m[1] for m in OBJECT.findall(args)]
        if what == "get_xdg_surface":
            by_surface[ids[1]] = {"told": [], "is_taken_back": None}
            of.append(by_surface[ids[1]])
        elif kind == "wl_surface" and what == "destroy" and (w := by_surface.pop(id_, None)) and w["told"]:
            w["is_taken_back"] = bool(w["is_taken_back"])
        elif kind == "org_kde_kwin_appmenu_manager" and what == "create":
            by_object[ids[0]] = by_surface[ids[1]]
        elif kind == "org_kde_kwin_appmenu" and what == "set_address":
            by_object[id_]["told"].append(tuple(args.split('"')[1::2]))
        elif kind == "org_kde_kwin_appmenu" and what == "release":
            by_object.pop(id_)["is_taken_back"] = True
    return of
