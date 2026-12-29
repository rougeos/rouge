#!/usr/bin/env python3
"""The last row of the menus that lead to a page of Settings (src/useSettingsRow.ts of shell-controls,
T2533), in test/app/settingsRows.tsx, with a stand-in of Settings on the bus.

- `settings-rows.not-built`: where Settings has the battery's page alone (a list of the check's own), the
  battery's menu has its row, and the menus of Wi-Fi (the item's and the tile's), Bluetooth and typing
  have none.
- `settings-rows.real`: with the list of pages as it is, whatever is in it, a menu has its row where the
  list has its page, and a press on it asks Settings for that page and for no other.
- `settings-rows.wifi`, `.tile`, `.bluetooth`, `.typing`, `.battery`: where Settings has every page, the
  menu ends in its row, and a press asks Settings for that page and for no other.

It needs the native module built with `test-hooks`, the system helper `kit-system`, and dbus-monitor and
dbus-test-tool.

Linux, in the headless session: python3 settings_rows.py. Exit status: the number of failures."""
import os, re, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import node  # noqa: E402
from menubar import HELPER, STANDIN, settings_env, settings_stand_in  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "settingsRows.mjs")
LIST = os.path.join(KIT, "packages", "apps", "src", "settingsLink.ts")
# Each menu: what opens it, its id, and the page and the words of its row.
MENUS = {
    "battery": ("menu-bar-battery", "menu-bar-battery-menu", "battery", "Battery Settings…"),
    "wifi": ("menu-bar-wifi", "menu-bar-wifi-menu", "wifi", "Wi-Fi Settings…"),
    "tile": ("tile-detail", "tile-detail-menu", "wifi", "Wi-Fi Settings…"),
    "bluetooth": ("menu-bar-bluetooth", "menu-bar-bluetooth-menu", "bluetooth", "Bluetooth Settings…"),
    "typing": ("menu-bar-typing", "menu-bar-typing-menu", "keyboard", "Keyboard Settings…"),
}


def real_pages():
    with open(LIST) as f:
        return re.findall(r'"([^"]+)"', re.search(r"BUILT_SETTINGS_PAGES = \[([^\]]*)\]", f.read()).group(1))


def run(pages):
    """The menus one after another, with Settings' pages as PAGES=`pages` makes them (None: the real list)."""
    image = tempfile.mkdtemp(prefix="settings-rows-image-")
    env = {"KIT_LANG": "en", "KIT_SYSTEM_HELPER": HELPER, "KIT_SYSTEM_TOOLS": STANDIN, "KIT_SYSTEM_IMAGE": image, "FLATPAK_SYSTEM_DIR": os.path.join(image, "flatpak"), **settings_env(image)}
    if pages:
        env["PAGES"] = pages
    built = real_pages()
    offered = {name: pages == "all" or menu[2] in (["battery"] if pages == "one" else built) for name, menu in MENUS.items()}
    with settings_stand_in(image) as heard:
        a = App(bundle=BUNDLE, size="900x500", env=env)
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)

            def has(id):
                return bool(find(a.tree(), id))

            def opened(opener, menu):
                click(a, opener)
                return wait_for(lambda: any(has(menu + "-" + row) for row in ("switch", "charge", "0")), 40)

            def shut(menu):
                key("Escape")
                wait_for(lambda: not has(menu), 40)
                a.inspect.idle(5)

            # The battery's first: its row says that the program knows of Settings by now.
            seen = {}
            for name, (opener, menu, page, words) in MENUS.items():
                is_open = bool(opened(opener, menu))
                row = menu + "-settings"
                if offered[name]:
                    wait_for(lambda: has(row), 40)
                said = node(a, row).get("label") if has(row) else None
                before = len(heard())
                if said and pages != "one":
                    click(a, row)
                    wait_for(lambda: len(heard()) > before, 40)
                asked = heard()[before:]
                seen[name] = (is_open, said, asked)
                if pages == "all":
                    check("settings-rows." + name, said == words and asked == ["rouge-settings:" + page], {"row": said, "asked": asked})
                shut(menu)
            if pages != "all":
                want = {name: (True, words if offered[name] else None,
                               ["rouge-settings:" + page] if offered[name] and not pages else [])
                        for name, (_, _, page, words) in MENUS.items()}
                check("settings-rows." + ("not-built" if pages else "real"), seen == want, seen)
        finally:
            a.stop()


def main():
    # The helper says which apps the computer has: without it no menu has a row, whatever the code does.
    if HELPER is None:
        check("settings-rows.helper", False, "no system helper: build desktop/system (kit-system) or set KIT_SYSTEM_HELPER")
        sys.exit(len(failures))
    for pages in ("one", None, "all"):
        try:
            run(pages)
        except Exception as e:  # a check that cannot run is a failure, and the others still run
            check(f"settings-rows.run-{pages}", False, repr(e))
    sys.exit(len(failures))


main()
