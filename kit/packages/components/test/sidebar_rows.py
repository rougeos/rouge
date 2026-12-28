#!/usr/bin/env python3
"""The one row of a sidebar's list whose items have a line under their title (T1593). The app is
app/sidebarRows.tsx. Places are in points, from the row's own box, which is its highlight.

- `sidebar-rows.plain.height`: 52, also for the item with no subtitle, and though the list is given a
  small size and a row height.
- `.plain.title`: 13 pt in medium, 12 in from the highlight; `.plain.end`: the time and the count end
  12 before its end; `.plain.lines`: the time on the title's line, though asked at the row's middle;
  `.plain.no-subtitle`: the title of an item without one stands where the others' do.
- `.pictured`, `.icons`: 52, the title after the disc or the icon, 6 before the end.
- `.details.height`: 67 for every row; `.details.lines`: the three lines 15 and 16 apart;
  `.details.ink`: the subject in the title's ink, on the selection too.
- `.content`: a list outside a sidebar keeps 40, regular weight and 6.
- `.grows`: a second line given to a list that is on screen makes its rows 67 and is drawn.

It goes through the inspect interface alone. Exit status: the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "sidebarRows.mjs")


def near(x, y):
    return abs(x - y) <= 0.6


def walk(node):
    yield node
    for child in node.get("children", []):
        yield from walk(child)


class Row:
    """One row as drawn: its box, and its texts by what they say, from the box's corner."""

    def __init__(self, a, id):
        placed = {e["id"]: e for e in a.inspect.call("layout")["elements"]}
        node = next(n for root in a.inspect.call("nodes") for n in walk(root) if n.get("id") == id)
        x, y, self.width, self.height = placed[id]["rect"]
        self.texts, self.ids, self.places = {}, {}, {}
        for n in walk(node):
            text, e = n.get("text"), placed.get(n.get("id"))
            if text and e:
                left, top, width, height = e["rect"]
                self.texts[text] = {"left": left - x, "end": x + self.width - left - width, "top": top - y, "font": e.get("font") or {}}
                self.ids[text] = n["id"]

    def at(self, text, key):
        return self.texts.get(text, {}).get(key, -999)

    def font(self, text, key):
        return self.texts.get(text, {}).get("font", {}).get(key, -999)

    def __repr__(self):
        return f"{self.width}x{self.height} " + " ".join(f"{t!r}@{v['left']:.1f},{v['top']:.1f} end {v['end']:.1f} {v['font'].get('weight')}" for t, v in self.texts.items())


def color(a, row, text):
    return a.inspect.call("node", id=row.ids[text])["style"].get("color") if text in row.ids else None


def run(a):
    plain = {k: Row(a, f"plain-{k}") for k in "abc"}
    p, q, c = plain["a"], plain["b"], plain["c"]
    check("sidebar-rows.plain.height", all(near(r.height, 52) for r in plain.values()), plain)
    check("sidebar-rows.plain.title", near(p.at("Alpha", "left"), 12) and p.font("Alpha", "weight") == 500 and p.font("Alpha", "size") == 13, p)
    # The count's text is inside its capsule, which is what ends at the 12: 4 pt more for the text.
    check("sidebar-rows.plain.end", near(p.at("4:12 PM", "end"), 12) and near(c.at("3", "end"), 16), (p, c))
    check("sidebar-rows.plain.lines", abs(p.at("4:12 PM", "top") - p.at("Alpha", "top")) <= 2 and near(p.at("Under alpha", "top") - p.at("Alpha", "top"), 16), p)
    check("sidebar-rows.plain.no-subtitle", near(q.at("Bravo", "top"), p.at("Alpha", "top")), (p, q))
    for name, left in (("pictured", 46), ("icons", 28)):
        r = Row(a, f"{name}-a")
        check(f"sidebar-rows.{name}", near(r.height, 52) and near(r.at("Alpha", "left"), left) and near(r.at("4:12 PM", "end"), 6) and r.font("Alpha", "weight") == 500, r)
    d, e = Row(a, "details-a"), Row(a, "details-b")
    check("sidebar-rows.details.height", near(d.height, 67) and near(e.height, 67) and near(e.at("Bravo", "top"), d.at("Alpha", "top")), (d, e))
    check("sidebar-rows.details.lines", near(d.at("A subject", "top") - d.at("Alpha", "top"), 16) and near(d.at("Its first words", "top") - d.at("A subject", "top"), 15), d)
    selected = color(a, d, "A subject"), color(a, d, "4:12 PM")
    rest = color(a, e, "Another subject"), color(a, e, "Monday")
    check("sidebar-rows.details.ink", None not in selected + rest and selected[0] == selected[1] and rest[0] != rest[1] and rest[0] != selected[0], {"selected": selected, "rest": rest})
    r = Row(a, "content-a")
    check("sidebar-rows.content", near(r.height, 40) and near(r.at("Alpha", "left"), 6) and r.font("Alpha", "weight") == 400, r)
    before = Row(a, "grows-a")
    a.action("grow")
    a.inspect.idle(5)
    after = Row(a, "grows-a")
    check("sidebar-rows.grows", near(before.height, 52) and near(after.height, 67) and "Its first words" in after.texts, (before, after))


def main():
    if not os.path.exists(BUNDLE):
        check("sidebar-rows.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="820x560", painter="cpu")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
