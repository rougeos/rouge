#!/usr/bin/env python3
"""The arrow of a quick tile (src/quickTile.tsx, T2373) keeps the look of a press while its menu is
open, in test/app/cardMenu.tsx. For a tile that is on and one that is off, and for each way of
closing the menu:

- `card-menu.TILE.open-before-WAY`: with the menu open, the arrow is drawn as pressed.
- `card-menu.TILE.after-WAY`: after `choice`, `escape`, `elsewhere` or `arrow` (a second press on
  it) the menu is gone and the arrow is drawn at rest.

Linux, in the headless session: python3 card_menu.py. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, centre, pointer, results_folder, screenshot  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from png import read  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "cardMenu.mjs")


def settled(a):
    # Past the press's own minimum hold and the picture a closed menu leaves for a moment.
    time.sleep(0.6)
    a.inspect.idle(5)


def pictured(a, name):
    path = os.path.join(results_folder(), f"card-menu-{name}.png")
    screenshot(a, path)
    return read(path)[2]


def near(a, b):
    return all(abs(p - q) <= 2 for p, q in zip(a, b))


def tile_checks(a, tile, looks):
    arrow, menu = f"{tile}-detail", f"{tile}-detail-menu"
    # A point of the arrow clear of its glyph, its edge and the tile's rounded corner.
    x, y, _, _ = find(a.tree(), arrow)["bounds"]
    at = (int(x) + 6, int(y) + 8)
    on_arrow = centre(a, arrow)
    rest, pressed = looks
    is_open = lambda: bool(find(a.tree(), menu))

    def drawn(name):
        return pictured(a, f"{tile}-{name}")[at[1]][at[0]]

    def press(point):
        pointer("move", int(point[0]), int(point[1]))
        pointer("click")

    ways = {
        "choice": lambda: click(a, f"{menu}-pick"),
        "escape": lambda: key("Escape"),
        # Low on the page, far from the tiles and their menus.
        "elsewhere": lambda: press((on_arrow[0], on_arrow[1] + 200)),
        "arrow": lambda: press(on_arrow),
    }
    for way, close in ways.items():
        press(on_arrow)
        opened = wait_for(is_open)
        settled(a)
        seen = drawn(f"open-{way}")
        check(f"card-menu.{tile}.open-before-{way}", opened and near(seen, pressed), {"open": opened, "seen": seen, "pressed": pressed, "rest": rest})
        close()
        gone = wait_for(lambda: not is_open())
        settled(a)
        seen = drawn(f"after-{way}")
        check(f"card-menu.{tile}.after-{way}", gone and near(seen, rest), {"gone": gone, "seen": seen, "rest": rest})


def main():
    a = App(bundle=BUNDLE, size="400x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        settled(a)
        rows = pictured(a, "rest")

        def swatch(id):
            x, y, w, h = find(a.tree(), id)["bounds"]
            return rows[int(y + h / 2)][int(x + w / 2)]

        for tile in ("on", "off"):
            looks = (swatch(f"{tile}-rest"), swatch(f"{tile}-pressed"))
            check(f"card-menu.{tile}.looks-differ", not near(*looks), looks)
            tile_checks(a, tile, looks)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
