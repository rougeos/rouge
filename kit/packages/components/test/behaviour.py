#!/usr/bin/env python3
"""Behaviour and accessibility of the components, with real pointer and keyboard input in a
headless session, read back through our inspect interface (test/app/main.tsx is the app).

    packages/components/test/behaviour.sh     # builds the app, starts a session, runs this

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures.
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, centre, pointer  # noqa: E402

failures = []


def check(name, ok, seen):
    print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(seen, ensure_ascii=False, default=str)[:300]}", flush=True)
    if not ok:
        failures.append(name)


def key(*names):
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", *names], check=True, timeout=10)
    time.sleep(0.25)


def typed(text):
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "type", text], check=True, timeout=10)
    time.sleep(0.3)


def out(a, name):
    # The output's name is "out-<name>=<value>" (never empty, so it does not fall back to its text).
    n = find(a.tree(), f"out-{name}")
    label = n and n.get("label")
    return label[len(f"out-{name}="):] if label and label.startswith(f"out-{name}=") else label


def click(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.25)


def node(a, id):
    return find(a.tree(), id) or {}


def walk(n, acc=None):
    acc = [] if acc is None else acc
    acc.append(n)
    for c in n.get("children", []):
        walk(c, acc)
    return acc


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "app.mjs"), size="720x960")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)

        # Accessibility: roles, names and states.
        t = a.tree()
        want = {
            "btn": ("button", "Press Me"), "btn-default": ("button", "Default"), "btn-disabled": ("button", "Disabled"),
            "icon-btn": ("button", "Search"), "switch": ("switch", "Wi-Fi"), "checkbox": ("checkbox", "Remember Me"),
            "radios": ("radiogroup", "Size"), "radios-a": ("radio", "Small"), "segments": ("radiogroup", "View"),
            "segments-one": ("radio", "One"), "field": ("textbox", "Name"), "area": ("textbox", "Notes"),
            "btn-cancel": ("button", "Cancel"), "mixed": ("checkbox", "Some"), "win": ("window", "Window"),
            "win-close": ("button", "Close"), "win-zoom": ("button", "Zoom"),
        }
        seen = {k: (find(t, k) or {}).get("role") and ((find(t, k) or {})["role"], (find(t, k) or {}).get("label")) for k in want}
        check("a11y.roles-and-names", all(seen[k] == v for k, v in want.items()), seen)
        check("a11y.disabled-state", "disabled" in node(a, "btn-disabled").get("states", []), node(a, "btn-disabled").get("states"))
        check("a11y.mixed", "mixed" in json.dumps(node(a, "mixed").get("states", [])), node(a, "mixed").get("states"))
        check("a11y.default-button", "default" in json.dumps(node(a, "btn-default").get("states", [])), node(a, "btn-default").get("states"))
        check("a11y.radio-checked", "checked" in node(a, "radios-a").get("states", []) and "checked" not in node(a, "radios-b").get("states", []),
              [node(a, "radios-a").get("states"), node(a, "radios-b").get("states")])

        # Button: activation on release inside, not when released outside.
        click(a, "btn")
        check("button.click", out(a, "presses") == "1", out(a, "presses"))
        x, y = centre(a, "btn")
        pointer("move", int(x), int(y))
        pointer("down")
        pointer("move", int(x), int(y) + 60)
        pointer("up")
        time.sleep(0.25)
        check("button.release-outside-cancels", out(a, "presses") == "1", out(a, "presses"))
        click(a, "btn-disabled")
        check("button.disabled-ignores-click", out(a, "disabled") == "0", out(a, "disabled"))
        click(a, "icon-btn")
        check("icon-button.click", out(a, "icon") == "1", out(a, "icon"))

        # Keyboard (classic macOS): Space presses the focused button; Return presses the default
        # button whatever has focus; Escape presses the cancel button.
        a.action("btn", "focus")
        key("space")
        check("button.space", out(a, "presses") == "2", out(a, "presses"))
        key("Return")
        check("button.return-goes-to-default", out(a, "presses") == "2" and out(a, "defaults") == "1", [out(a, "presses"), out(a, "defaults")])
        a.action("switch", "focus")
        key("Return")
        check("button.default-action", out(a, "defaults") == "2", out(a, "defaults"))
        key("Escape")
        check("button.escape-presses-cancel", out(a, "cancels") == "1", out(a, "cancels"))

        # Window controls: pressable, not Tab stops.
        click(a, "win-close")
        check("window.close-click", out(a, "closes") == "1", out(a, "closes"))
        a.action("btn", "focus")
        stops = []
        for _ in range(3):
            key("shift+Tab")
            stops += [n.get("id") for n in walk(a.tree()) if "focused" in (n.get("states") or [])]
        check("window.controls-not-tab-stops", not any(str(s).startswith("win-") for s in stops), stops)

        # Switch and checkbox.
        click(a, "switch")
        check("switch.click", out(a, "switch") == "true" and "checked" in node(a, "switch").get("states", []), [out(a, "switch"), node(a, "switch").get("states")])
        a.action("switch", "focus")
        key("space")
        check("switch.space", out(a, "switch") == "false", out(a, "switch"))
        # Motion, sampled from what is drawn: the thumb travels on its spring when the app's
        # state changes, and a pressed control keeps its size and place.
        def sample(ids, span=0.5):
            seen, t0 = [], time.time()
            while time.time() - t0 < span:
                seen.append(a.inspect.call("drawn", ids=ids))
                time.sleep(0.012)
            return seen
        before = a.inspect.call("drawn", id="switch-thumb")["bounds"][0]
        a.action("switch", "focus")
        subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", "space"], check=True, timeout=10)
        xs = [d["switch-thumb"]["bounds"][0] for d in sample(["switch-thumb"]) if d.get("switch-thumb")]
        after = xs[-1] if xs else None
        between = [x for x in xs if after is not None and min(before, after) + 0.5 < x < max(before, after) - 0.5]
        check("switch.thumb-moves-on-spring", after is not None and abs(after - before) > 10 and len(between) >= 2,
              {"from": before, "to": after, "frames_between": len(between)})
        sx, sy = centre(a, "btn")
        rest = a.inspect.call("drawn", id="btn")["bounds"]
        pointer("move", int(sx), int(sy))
        pointer("down")
        pressed = [d["btn"]["bounds"] for d in sample(["btn"], 0.3) if d.get("btn")]
        pointer("up")
        moved = [b for b in pressed if max(abs(p - q) for p, q in zip(b, rest)) > 0.01]
        check("press.stays-put", pressed and not moved, {"rest": rest, "moved": moved[:2]})
        time.sleep(0.3)

        click(a, "checkbox")
        check("checkbox.click", out(a, "checkbox") == "true", out(a, "checkbox"))
        a.action("checkbox", "focus")
        key("space")
        check("checkbox.space", out(a, "checkbox") == "false", out(a, "checkbox"))

        # Radio group: a click selects; arrows move the selection.
        click(a, "radios-b")
        check("radio.click", out(a, "radio") == "b", out(a, "radio"))
        a.action("radios-b", "focus")
        key("Down")
        check("radio.arrow-selects", out(a, "radio") == "c", out(a, "radio"))

        # Segmented control: arrows move focus, Space selects.
        click(a, "segments-two")
        check("segmented.click", out(a, "seg") == "two", out(a, "seg"))
        a.action("segments-two", "focus")
        key("Right")
        check("segmented.arrow-moves-focus-only", out(a, "seg") == "two", out(a, "seg"))
        key("space")
        check("segmented.space-selects", out(a, "seg") == "three", out(a, "seg"))

        # Text field: typing, Return submits, Escape cancels and stops at the field.
        click(a, "field")
        typed("Hello")
        check("field.typing", out(a, "text") == "Hello", out(a, "text"))
        key("Return")
        # The field uses Return, so the default button does not also run.
        check("field.return-submits", out(a, "submitted") == "Hello" and out(a, "defaults") == "2", [out(a, "submitted"), out(a, "defaults")])
        key("Escape")
        check("field.escape-cancels", out(a, "cancelled") == "1" and out(a, "cancels") == "1", [out(a, "cancelled"), out(a, "cancels")])

        # Clear button: absent while empty, shown with text, not a Tab stop, clears.
        check("clear.hidden-when-empty", not find(a.tree(), "search-clear"), bool(find(a.tree(), "search-clear")))
        click(a, "search")
        typed("abc")
        check("clear.shown-with-text", bool(find(a.tree(), "search-clear")), out(a, "search"))
        # The field keeps focus when the clear button appears: every character lands in it.
        check("clear.field-keeps-focus", out(a, "search") == "abc" and out(a, "area") == "0", [out(a, "search"), out(a, "area")])
        key("Tab")
        focused = [n.get("id") for n in walk(a.tree()) if "focused" in (n.get("states") or [])]
        check("clear.not-a-tab-stop", "search-clear" not in focused, focused)
        click(a, "search-clear")
        # An empty value has no label of its own, so the tree reports the element's text.
        check("clear.clears", out(a, "search") == "" and not find(a.tree(), "search-clear"), out(a, "search"))
        click(a, "area")
        typed("one")
        key("Return")
        typed("two")
        check("textarea.multiline", out(a, "area") == "7", [out(a, "area"), out(a, "defaults")])
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
