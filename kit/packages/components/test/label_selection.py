#!/usr/bin/env python3
"""Text that is not a field, selected with the pointer (`select-text`, T187; kit/docs/caret.md,
"Selection"), in test/app/labelSelection.tsx:

- a slow drag selects from the letter under the press to the letter under the pointer, and a double
  click takes the word: on one line, over a wrapped paragraph, across a bold run, in a row that is
  pressed. What is copied is what was selected (it is pasted into a field and read there);
- the highlight is seen: the design's `--color-selection` over the surface, light and dark, the
  whole line box tall, with square ends and no row of it bare between two lines;
- a double click on the same word in a field beside it, at the same size, gives a highlight of the
  same width and height;
- `selection:bg-*` on the text wins over the design's color; text without `select-text` shows
  nothing and copies nothing.

The pictures are the compositor's (grim): the inspect interface's `snapshot` draws a field's
highlight and not a label's. They are kept in tests/results/label-selection and beside the CI logs.

Linux, in the shard's session, at its scale:

    python3 packages/components/test/label_selection.py
"""
import os, re, shutil, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import caret as C  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from behaviour import node  # noqa: E402
from kitapp import App, pointer, screenshot, window_rect  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "labelSelection.mjs")
SHOTS = os.path.join(KIT, "tests", "results", "label-selection")
APART_S = 0.6  # longer than the time of a double click
LINE = 16  # the line box of 13 pt text, in points
LETTER = 8  # no letter of the words is wider, in points
# Where the drag starts and ends, in points along the text and as a share of its height.
DRAG = {"line": ((45, 0.5), (120, 0.5)), "runs": ((45, 0.5), (120, 0.5)), "pressed": ((45, 0.5), (120, 0.5)), "wrap": ((45, 0.2), (120, 0.8))}
FULL = {"line": "Hold these three words here", "runs": "Hold these three words here", "pressed": "Hold these three words here",
        "wrap": "Hold these words that run on to a second line and to a third one here"}


def token(name):
    """A color of the design as [light, dark], each (r, g, b, alpha)."""
    css = open(os.path.join(KIT, "design", "theme.css")).read()
    v = re.search(rf"--{name}:\s*([^;]+);", css).group(1)
    out = []
    for m in re.finditer(r"#([0-9a-fA-F]{6})\b|rgb\((\d+) (\d+) (\d+)(?: / ([\d.]+))?\)", v):
        out.append((*(int(m[1][i:i + 2], 16) for i in (0, 2, 4)), 1.0) if m[1] else (int(m[2]), int(m[3]), int(m[4]), float(m[5] or 1)))
    return out if len(out) == 2 else out * 2


def over(top, under):
    return [round(top[i] * top[3] + under[i] * (1 - top[3])) for i in range(3)]


def close(a, b, by=3):
    return a is not None and all(abs(a[i] - b[i]) <= by for i in range(3))


def main():
    if not os.path.exists(BUNDLE):
        check("label-selection.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=BUNDLE, size="520x420", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        window = window_rect(a.p.pid)

        def shot(name):
            a.inspect.idle(5)
            p = os.path.join(SHOTS, f"{name}.png")
            screenshot(a, p)
            return C.read_png(p)

        def move(id, along, share):
            x, y, _, h = node(a, id)["bounds"]
            pointer("move", round(window["x"] + x + along), round(window["y"] + y + h * share))

        def clear():
            """A press on the empty surface: nothing selected, no field focused."""
            pointer("move", window["x"] + window["width"] - 20, window["y"] + window["height"] - 20)
            pointer("click")
            time.sleep(APART_S)

        def twice():
            for i, step in enumerate(("down", "up", "down", "up")):
                time.sleep(0.03 if i else 0)
                pointer(step)
            time.sleep(0.2)

        def highlight(id, rest, sel, inset=0.0):
            """What the selection changed in the picture of `id`: the box, in points from the text's
            corner, the commonest changed color, the surface's color, and that color's rows."""
            w, _, before = rest
            after = sel[2]
            s = w / window["width"]
            x, y, bw, bh = node(a, id)["bounds"]
            x0, x1 = round((x + inset) * s), round((x + bw - inset) * s)
            y0, y1 = round((y + inset) * s), round((y + bh - inset) * s)
            if not inset:  # a label's highlight must not reach out of its lines either
                y0, y1 = y0 - round(3 * s), y1 + round(3 * s)
            seen = {}
            for j in range(y0, y1):
                for i in range(x0, x1):
                    if max(abs(before[j][i][c] - after[j][i][c]) for c in range(3)) > 6:
                        seen.setdefault(tuple(after[j][i][:3]), []).append((i, j))
            if not seen:
                return None
            color = max(seen, key=lambda c: len(seen[c]))
            at = seen[color]
            xs, ys = [p[0] for p in at], sorted({p[1] for p in at})
            return {"x": [round(min(xs) / s - x, 1), round((max(xs) + 1) / s - x, 1)], "height": round((ys[-1] + 1 - ys[0]) / s, 1),
                    "top": round(ys[0] / s - y, 1), "bare rows": ys[-1] + 1 - ys[0] - len(ys), "color": list(color), "surface": list(before[at[0][1]][at[0][0]][:3])}

        def copied():
            """What Copy took, pasted into the field at the bottom, which is emptied first."""
            key("ctrl+c")
            time.sleep(APART_S)
            x, y, w, h = node(a, "pasted")["bounds"]
            pointer("move", round(window["x"] + x + w / 2), round(window["y"] + y + h / 2))
            pointer("click")
            time.sleep(0.2)
            key("ctrl+a", "BackSpace")
            wait_for(lambda: not node(a, "pasted").get("value"))
            key("ctrl+v")
            return wait_for(lambda: node(a, "pasted").get("value"), tries=4) or ""

        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            mode = "dark" if dark else "light"
            want = token("color-selection")[dark]

            for id, (start, end) in DRAG.items():
                clear()
                rest = shot("rest")
                move(id, *start)
                time.sleep(0.1)
                pointer("down")
                for k in range(1, 11):
                    move(id, *(start[i] + (end[i] - start[i]) * k / 10 for i in (0, 1)))
                    time.sleep(0.03)
                pointer("up")
                time.sleep(0.2)
                h = highlight(id, rest, shot(f"{mode}.drag.{id}"))
                text = copied()
                lines = 2 if id == "wrap" else 1
                ok = h is not None and close(h["color"], over(want, h["surface"])) and h["height"] == LINE * lines and h["top"] == 0 and h["bare rows"] == 0
                if lines == 1:
                    ok = ok and abs(h["x"][0] - start[0]) <= LETTER and abs(h["x"][1] - end[0]) <= LETTER
                check(f"label-selection.{mode}.drag.{id}", ok and len(text) > 8 and text in FULL[id],
                      {"highlight": h, "wanted color": over(want, h["surface"]) if h else None, "copied": text})

            words = {}
            for id in ("field", *DRAG):
                clear()
                rest = shot("rest")
                move(id, 55, 0.2 if id == "wrap" else 0.5)
                time.sleep(0.1)
                twice()
                words[id] = h = highlight(id, rest, shot(f"{mode}.word.{id}"), 3 if id == "field" else 0)
                text = copied()
                if id == "field":
                    check(f"label-selection.{mode}.word.field", h is not None and text == "these", {"highlight": h, "copied": text})
                    continue
                f = words["field"]
                same = h is not None and f is not None and h["height"] == f["height"] == LINE
                if id != "runs":  # the word is bold there, and wider
                    same = same and abs((h["x"][1] - h["x"][0]) - (f["x"][1] - f["x"][0])) <= 1
                check(f"label-selection.{mode}.word.{id}", same and close(h["color"], over(want, h["surface"])) and text == "these",
                      {"label": h, "field": f, "copied": text})

            clear()
            rest = shot("rest")
            move("own", 55, 0.5)
            twice()
            h = highlight("own", rest, shot(f"{mode}.word.own"))
            check(f"label-selection.{mode}.its-own-color", h is not None and close(h["color"], over(token("color-danger")[dark], h["surface"])), h)

            clear()
            rest = shot("rest")
            move("plain", 55, 0.5)
            twice()
            h = highlight("plain", rest, shot(f"{mode}.word.plain"))
            check(f"label-selection.{mode}.not-selectable", h is None, h)
    finally:
        a.stop()
    logs = os.path.join(KIT, "..", "build", "ci-logs")
    if os.path.isdir(logs):
        shutil.copytree(SHOTS, os.path.join(logs, "label-selection"), dirs_exist_ok=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
