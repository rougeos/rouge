#!/usr/bin/env python3
"""The last row of the menus that lead to a page of Settings (src/useSettingsRow.ts of shell-controls,
T2533), in test/app/settingsRows.tsx, with a stand-in of Settings on the bus.

- `settings-rows.not-built`: with Settings as it is, the battery's menu has its row, and the menus of
  Wi-Fi (the item's and the tile's), Bluetooth and typing have none: Settings lacks their pages.
- `settings-rows.wifi`, `.tile`, `.bluetooth`, `.typing`, `.battery`: where Settings has the pages too,
  the menu ends in its row, and a press asks Settings for that page and for no other.

Linux, in the headless session: python3 settings_rows.py. Exit status: the number of failures."""
import os, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import node  # noqa: E402
from menubar import settings_env, settings_stand_in  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "settingsRows.mjs")
# Each menu: what opens it, its id, and the page and the words of its row.
MENUS = {
    "battery": ("menu-bar-battery", "menu-bar-battery-menu", "battery", "Battery Settings…"),
    "wifi": ("menu-bar-wifi", "menu-bar-wifi-menu", "wifi", "Wi-Fi Settings…"),
    "tile": ("tile-detail", "tile-detail-menu", "wifi", "Wi-Fi Settings…"),
    "bluetooth": ("menu-bar-bluetooth", "menu-bar-bluetooth-menu", "bluetooth", "Bluetooth Settings…"),
    "typing": ("menu-bar-typing", "menu-bar-typing-menu", "keyboard", "Keyboard Settings…"),
}


def run(is_built_too):
    image = tempfile.mkdtemp(prefix="settings-rows-image-")
    env = {"KIT_LANG": "en", "KIT_SYSTEM_IMAGE": image, "FLATPAK_SYSTEM_DIR": os.path.join(image, "flatpak"), **settings_env(image)}
    if is_built_too:
        env["BUILT_TOO"] = "1"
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
            rows = {}
            for name, (opener, menu, page, words) in MENUS.items():
                is_open = opened(opener, menu)
                row = menu + "-settings"
                if name == "battery" or is_built_too:
                    wait_for(lambda: has(row), 40)
                if not is_built_too:
                    rows[name] = (bool(is_open), has(row))
                    shut(menu)
                    continue
                said = node(a, row).get("label") if has(row) else None
                before = len(heard())
                if said:
                    click(a, row)
                    wait_for(lambda: len(heard()) > before, 40)
                asked = heard()[before:]
                check("settings-rows." + name, said == words and asked == ["rouge-settings:" + page], {"row": said, "asked": asked})
                shut(menu)
            if not is_built_too:
                want = {name: (True, name == "battery") for name in MENUS}
                check("settings-rows.not-built", rows == want, rows)
        finally:
            a.stop()


def main():
    for is_built_too in (False, True):
        try:
            run(is_built_too)
        except Exception as e:  # a check that cannot run is a failure, and the others still run
            check(f"settings-rows.run-{is_built_too}", False, repr(e))
    sys.exit(failures())


main()
