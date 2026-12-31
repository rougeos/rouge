#!/usr/bin/env python3
"""The sound menu (src/soundMenu.ts, T2222) under the bar's item and the column's tile, in
test/app/soundMenu.tsx, over the system helper and its stand-in sound server
(desktop/system/tests/standin, following every write).

- `sound-menu.item`: the bar's item says the volume.
- `sound-menu.lists`: the outputs with a check on the one in use, a note with no microphone, and no
  Settings row on a computer without Settings.
- `sound-menu.appears`: microphones that come are listed in the open menu, the one in use checked.
- `sound-menu.output`, `sound-menu.input`: a press on another device asks the session manager for it,
  and the check moves.
- `sound-menu.gone`: a device that goes while the menu is open keeps its row, which takes no press.
- `sound-menu.keys`: the arrows reach the volume; Left and Right step it, and the menu stays.
- `sound-menu.swipe`: two fingers swiped sideways over the volume's row move it (T2900).
- `sound-menu.slider`: a press in the middle of the slider sets half, the menu stays, and the keys
  still reach it after.
- `sound-menu.tile`: the tile says the output in use; a press mutes, and both say so.
- `sound-menu.tile-menu`: the tile's chevron opens the same menu.
- `sound-menu.settings`: with Settings installed the menu ends in its row.
- `sound-menu.settings-press`: a press on it asks Settings for its page on sound, and for no other.
- `sound-menu.names`: in German, a socket of the computer has the German word for its kind, with its
  number, and what has a name of its own keeps it, also one named "Speakers" (T2492).
- `sound-menu.tile-name`: the tile names the output in use the same way.
- `sound-menu.no-server`: with no sound server there is no item and no tile.

Linux, in the headless session: python3 sound_menu.py. Exit status: the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from kitapp import App, centre, find, pointer, send_input  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import node  # noqa: E402
from menubar import HELPER, HELPERS, STANDIN, figure, sound_control, sound_state, settings_env, settings_stand_in, writes  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "soundMenu.mjs")
# The menu gives its trigger its own testID (PressableContext).
ITEM, MENU = "menu-bar-sound", "menu-bar-sound-menu"
ROW = MENU + "-"


class Run:
    def __init__(self, has_server=True, language="en"):
        self.sound = sound_state()
        if not has_server:
            open(os.path.join(self.sound, "no-server"), "w").close()
        self.image = tempfile.mkdtemp(prefix="sound-menu-image-")
        self.a = App(bundle=BUNDLE, size="800x600", env={
            "KIT_SYSTEM_HELPER": HELPER or HELPERS[-1], "KIT_SYSTEM_TOOLS": STANDIN, "FAKE_SOUND": self.sound,
            "KIT_LANG": language, "KIT_SYSTEM_IMAGE": self.image, "FLATPAK_SYSTEM_DIR": os.path.join(self.image, "flatpak"),
            **settings_env(self.image)})
        self.a.wait_first_frame()
        self.a.wait_sockets()
        self.a.inspect.idle(5)

    def has(self, id):
        return bool(find(self.a.tree(), id))

    def label(self, id):
        # A name of a device's own stands in an isolate, which is not drawn.
        words = node(self.a, id).get("label")
        return words and words.replace("\u2068", "").replace("\u2069", "")

    def states(self, value):
        return node(self.a, ROW + value).get("states") or []

    def checked(self, *values):
        return [value for value in values if "checked" in self.states(value)]

    def open(self):
        click(self.a, ITEM)
        return bool(wait_for(lambda: self.has(ROW + "volume")))

    def shut(self):
        key("Escape")
        return bool(wait_for(lambda: not self.has(MENU)))

    def wrote(self, line):
        return bool(wait_for(lambda: line in writes(self.sound)))

    def stop(self):
        self.a.stop()
        shutil.rmtree(self.sound, ignore_errors=True)
        shutil.rmtree(self.image, ignore_errors=True)


def menu_checks():
    r = Run()
    try:
        said = wait_for(lambda: r.label(ITEM) == "Volume 100%", 40)
        check("sound-menu.item", bool(said), r.label(ITEM))

        is_open = r.open()
        rows = [r.label(ROW + v) for v in ("output:29", "output:30", "no-input")]
        check("sound-menu.lists", is_open and rows == ["Speakers", "Headphones", "No Input Devices"]
              and r.checked("output:29", "output:30") == ["output:29"] and not r.has(ROW + "settings"),
              {"rows": rows, "checked": r.checked("output:29", "output:30"), "settings": r.has(ROW + "settings")})

        sound_control(r.sound, "mics")
        came = wait_for(lambda: r.has(ROW + "input:61"))
        check("sound-menu.appears", bool(came) and r.label(ROW + "input:61") == "Headset Microphone"
              and r.checked("input:60", "input:61") == ["input:60"] and not r.has(ROW + "no-input"),
              {"came": bool(came), "checked": r.checked("input:60", "input:61"), "note": r.has(ROW + "no-input")})

        click(r.a, ROW + "output:30")
        asked = r.wrote("set-default 30")
        r.open()
        moved = wait_for(lambda: r.checked("output:29", "output:30") == ["output:30"])
        check("sound-menu.output", asked and bool(moved), {"writes": writes(r.sound), "checked": r.checked("output:29", "output:30")})

        click(r.a, ROW + "input:61")
        asked = r.wrote("set-default 61")
        r.open()
        moved = wait_for(lambda: r.checked("input:60", "input:61") == ["input:61"])
        check("sound-menu.input", asked and bool(moved), {"writes": writes(r.sound), "checked": r.checked("input:60", "input:61")})

        sound_control(r.sound, "default 29")
        sound_control(r.sound, "gone 30")
        grayed = wait_for(lambda: "disabled" in r.states("output:30") or "enabled" not in r.states("output:30"))
        before = len(writes(r.sound))
        stays = r.has(ROW + "output:30")
        if stays:
            click(r.a, ROW + "output:30")
        time.sleep(0.4)
        check("sound-menu.gone", stays and bool(grayed) and len(writes(r.sound)) == before,
              {"stays": stays, "states": r.states("output:30"), "writes": writes(r.sound)[before:]})
        r.shut()

        r.open()
        key("Down")
        key("Left")
        stepped = r.wrote("set-volume 29 " + figure(0.95))
        said = wait_for(lambda: r.label(ITEM) == "Volume 95%" or r.has(ROW + "volume") and node(r.a, ROW + "volume").get("value") == "95%")
        key("Right")
        back = wait_for(lambda: writes(r.sound)[-1:] == ["set-volume 29 " + figure(1.0)])
        check("sound-menu.keys", stepped and bool(said) and bool(back) and r.has(MENU),
              {"writes": writes(r.sound), "row": node(r.a, ROW + "volume"), "menu": r.has(MENU)})

        # Two fingers over the row: the fingers go left (the content's way: positive amounts), 60
        # points along a knob's travel of the row's width less its padding and the knob (T2900).
        time.sleep(0.4)
        was = float(node(r.a, ROW + "volume").get("value", "-1").rstrip("%"))
        place = node(r.a, ROW + "volume")["bounds"]
        pointer("move", *(int(v) for v in centre(r.a, ROW + "volume")))
        time.sleep(0.2)
        send_input("swipe2 12 0 5 30 350\n")
        now = wait_for(lambda: float(node(r.a, ROW + "volume").get("value", "-1").rstrip("%")) < was - 5) and float(node(r.a, ROW + "volume")["value"].rstrip("%"))
        check("sound-menu.swipe", bool(now) and 100 * 40 / place[2] < was - now < 100 * 80 / (place[2] - 60) and r.has(MENU)
              and bool(wait_for(lambda: writes(r.sound)[-1:] == ["set-volume 29 " + figure(now / 100)])),
              {"from": was, "to": now, "row": place[2], "writes": writes(r.sound)[-3:], "menu": r.has(MENU)})

        # The slider fills the row but its padding, the same at both ends.
        click(r.a, ROW + "volume")
        halved = r.wrote("set-volume 29 " + figure(0.5))
        stays = r.has(ROW + "volume")
        time.sleep(0.4)
        # The pointer lights no control's row, so an arrow lights it again first.
        key("Down")
        key("Left")
        after = r.wrote("set-volume 29 " + figure(0.45))
        check("sound-menu.slider", halved and stays and after and r.has(MENU),
              {"writes": writes(r.sound), "menu": r.has(MENU)})
        r.shut()

        name = wait_for(lambda: "Speakers" in (r.label("tile") or ""))
        before_words = r.label("tile")
        click(r.a, "tile")
        muted = r.wrote("set-mute 29 1")
        said = wait_for(lambda: r.label(ITEM) == "Sound, muted" and "Muted" in (r.label("tile") or ""))
        check("sound-menu.tile", bool(name) and muted and bool(said), {"before": before_words, "tile": r.label("tile"), "item": r.label(ITEM)})

        click(r.a, "tile-detail")
        opened = wait_for(lambda: r.has("tile-detail-menu-output:29"))
        check("sound-menu.tile-menu", bool(opened) and r.has("tile-detail-menu-input:61") and r.has("tile-detail-menu-volume"), bool(opened))
    finally:
        r.stop()


def settings_checks():
    r = Run()
    try:
        wait_for(lambda: r.has(ITEM), 40)
        with settings_stand_in(r.image) as heard:
            r.open()
            shown = wait_for(lambda: r.has(ROW + "settings"), 40)
            check("sound-menu.settings", bool(shown) and r.label(ROW + "settings") == "Sound Settings…", r.label(ROW + "settings"))
            click(r.a, ROW + "settings")
            wait_for(heard, 40)
            check("sound-menu.settings-press", heard() == ["rouge-settings:sound"], heard())
    finally:
        r.stop()


def names_checks():
    r = Run(language="de")
    try:
        wait_for(lambda: r.has(ITEM), 40)
        sound_control(r.sound, "kinds")
        r.open()
        wait_for(lambda: r.has(ROW + "input:85"))
        want = {
            "output:70": "Kopfhörer", "output:71": "Line-Ausgang", "output:72": "Lautsprecher", "output:73": "Digitalausgang",
            "input:74": "Digitaleingang", "input:75": "Mikrofon", "input:76": "Headset-Mikrofon", "input:77": "Line-Eingang",
            "output:78": "Bildschirm", "output:79": "Internes Audio", "output:80": "Kopfhörer 2", "output:81": "Speakers",
            "output:82": "DELL U2720Q", "output:83": "DELL U2720Q 2", "output:84": "Rear Panel", "input:85": "Mikrofon 3"}
        got = {value: r.label(ROW + value) if r.has(ROW + value) else None for value in want}
        check("sound-menu.names", got == want, {value: words for value, words in got.items() if words != want[value]} or "all as wanted")
        r.shut()

        sound_control(r.sound, "default 80")
        said = wait_for(lambda: "Kopfhörer 2" in (r.label("tile") or ""))
        second = r.label("tile")
        sound_control(r.sound, "default 81")
        own = wait_for(lambda: "Speakers" in (r.label("tile") or ""))
        check("sound-menu.tile-name", bool(said) and bool(own), {"by its kind": second, "of its own": r.label("tile")})
    finally:
        r.stop()


def no_server_checks():
    r = Run(has_server=False)
    try:
        # The helper has said so by now: the other runs have their item within this.
        time.sleep(3)
        check("sound-menu.no-server", not r.has(ITEM) and not r.has("tile"), [r.has(ITEM), r.has("tile")])
    finally:
        r.stop()


def main():
    for part in (menu_checks, settings_checks, names_checks, no_server_checks):
        try:
            part()
        except Exception as e:  # a check that cannot run is a failure, and the others still run
            check(f"sound-menu.{part.__name__}", False, repr(e))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
