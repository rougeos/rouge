"""T482, a trial that never lands: our settings portal, which also answers KDE's names (org.kde.kdeglobals.*), from
kit/design's tokens. It answers from the same file as ours and says each change. `standin.py file`: the same values as
KDE's file (kdeglobals), once, and no service."""
import json, os, sys
from pathlib import Path

from gi.repository import Gio, GLib

STATE = Path(os.environ.get("STANDIN_STATE") or os.environ["XDG_CONFIG_HOME"] + "/desktop/appearance.json")
XML = """<node><interface name="org.freedesktop.impl.portal.Settings">
<method name="ReadAll"><arg type="as" direction="in"/><arg type="a{sa{sv}}" direction="out"/></method>
<method name="Read"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<signal name="SettingChanged"><arg type="s"/><arg type="s"/><arg type="v"/></signal>
<property name="version" type="u" access="read"/></interface></node>"""
TEXT = lambda v: GLib.Variant("s", v)
# Qt 6's sixteen fields. With ten it takes the weight for one of Qt 5's, and 400 for the blackest.
FONT, FIXED = "Inter Variable,9.75,-1,5,400,0,0,0,0,0,0,0,0,0,0,1", "Fira Code,9,-1,5,400,0,0,0,0,0,0,0,0,0,0,1"
# Token by token: chrome, surface-1, surface-2, material-control (dark: over the chrome), the two inks, accent-active as a link.
COLORS = {"light": dict(window="#e5e5e5", view="#ffffff", other="#fafafa", button="#ffffff", ink="#1a1a1a", faint="#6b6b6b", link="#956c00"),
          "dark": dict(window="#181818", view="#121212", other="#262626", button="#525252", ink="#e7e7e7", faint="#9b9b9b", link="#d08700")}
rgb = lambda color: ",".join(str(int(color[i:i + 2], 16)) for i in (1, 3, 5))


def values():
    try:
        state = json.loads(STATE.read_text())
    except (OSError, ValueError):
        state = {}
    is_dark, accent = state.get("colorScheme") == "dark", state.get("accentColor", "#f0b100")
    c = COLORS["dark" if is_dark else "light"]
    part = lambda i: int(accent[i:i + 2], 16) / 255
    lightness = 0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    on_accent = "#1a1a1a" if lightness > 0.3 else "#ffffff"
    group = lambda back, other, ink=c["ink"], faint=c["faint"]: {
        "BackgroundNormal": rgb(back), "BackgroundAlternate": rgb(other), "ForegroundNormal": rgb(ink), "ForegroundInactive": rgb(faint), "ForegroundActive": rgb(accent), "ForegroundLink": rgb(c["link"]),
        "ForegroundVisited": rgb(c["link"]), "ForegroundNegative": rgb("#e7000b"), "ForegroundNeutral": rgb("#f0b100"), "ForegroundPositive": rgb("#00a63e"), "DecorationFocus": rgb(accent), "DecorationHover": rgb(accent)}
    kde = {
        "General": {"font": FONT, "menuFont": FONT, "toolBarFont": FONT, "taskbarFont": FONT, "smallestReadableFont": FONT.replace("9.75", "8.25"), "fixed": FIXED, "ColorScheme": "RougeDark" if is_dark else "RougeLight"},
        "WM": {"activeFont": FONT},
        "Icons": {"Theme": "breeze-dark" if is_dark else "breeze"},
        "Colors:Window": group(c["window"], c["other"]), "Colors:Header": group(c["window"], c["other"]), "Colors:View": group(c["view"], c["other"]), "Colors:Button": group(c["button"], accent),
        "Colors:Tooltip": group(c["other"], c["view"]), "Colors:Complementary": group(c["window"], c["other"]), "Colors:Selection": group(accent, accent, on_accent, on_accent)}
    out = {f"org.kde.kdeglobals.{name}": {key: TEXT(value) for key, value in keys.items()} for name, keys in kde.items()}
    out["org.freedesktop.appearance"] = {"color-scheme": GLib.Variant("u", 1 if is_dark else 2), "accent-color": GLib.Variant("(ddd)", (part(1), part(3), part(5))), "contrast": GLib.Variant("u", 0), "reduced-motion": GLib.Variant("u", 0)}
    out["org.gnome.desktop.interface"] = {"font-name": TEXT("Inter Variable 9.75")}
    return out


def called(_connection, _sender, _path, _interface, method, given, call):
    given = given.unpack()
    if method == "ReadAll":
        wanted = lambda name: not given[0] or any(w in ("", name) or (w.endswith("*") and name.startswith(w[:-1])) for w in given[0])
        call.return_value(GLib.Variant("(a{sa{sv}})", ({name: keys for name, keys in values().items() if wanted(name)},)))
    elif given[1] in values().get(given[0], {}):
        call.return_value(GLib.Variant("(v)", (values()[given[0]][given[1]],)))
    else:
        call.return_dbus_error("org.freedesktop.portal.Error.NotFound", "Requested setting not found")


def there(connection, _name):
    connection.register_object("/org/freedesktop/portal/desktop", Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0], called, lambda *_: GLib.Variant("u", 1), None)
    last = [values()]

    def look():
        now = values()
        if str(now) != str(last[0]):
            # KDE's theme reads all of its colors again when the scheme's name changes: that name goes last.
            changed = [(n, k, v) for n, keys in now.items() for k, v in keys.items() if str(last[0].get(n, {}).get(k)) != str(v)]
            last[0] = now
            for name, key, value in sorted(changed, key=lambda c: c[1] == "ColorScheme"):
                connection.emit_signal(None, "/org/freedesktop/portal/desktop", "org.freedesktop.impl.portal.Settings", "SettingChanged", GLib.Variant("(ssv)", (name, key, value)))
        return True

    GLib.timeout_add(200, look)


if sys.argv[1:] == ["file"]:
    print("\n".join(f"[{name.removeprefix('org.kde.kdeglobals.')}]\n" + "".join(f"{key}={value.unpack()}\n" for key, value in keys.items()) for name, keys in values().items() if name.startswith("org.kde.")))
    sys.exit()
Gio.bus_own_name(Gio.BusType.SESSION, "org.freedesktop.impl.portal.desktop.rouge", Gio.BusNameOwnerFlags.NONE, there, None, lambda *_: os._exit(3))
GLib.MainLoop().run()
