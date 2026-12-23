"""Menus out of a bar of the shell (T879; docs/shell-surfaces.md, "Menus"). Under our compositor,
headless with its test input: a bar 28 points tall that never takes the keyboard
(test/app/shellMenus.tsx), run as a piece of the shell, and an ordinary window with a field. The
switch for ordinary windows (KIT_OVERLAY_SURFACES) is not set: in a shell surface a menu always
opens in a surface of its own.

- `shell-menus.opens`: a press on a title opens its menu under the bar, on screen;
- `shell-menus.keys`: Down then Return picks its first row, and the window has the keyboard again;
- `shell-menus.press`: a press on its second row picks it;
- `shell-menus.escape`: Escape closes it, and what is typed next is typed in the window;
- `shell-menus.outside`: a press on the window closes it and is not the window's; the window has the
  keyboard;
- `shell-menus.title`: a press on the open menu's title closes it; `shell-menus.bar`: so does one on
  the bar where nothing is;
- `shell-menus.slide`: with a menu open, the pointer on the next title opens that one's menu in its
  place, with no press, and the keyboard is in it (Down, Return);
- `shell-menus.side`: Right goes to the next title's menu, its first row highlighted (Return);
- `shell-menus.alone`: a menu that is not a menu bar's opens, picks and closes the same way;
- `shell-menus.second`: a menu out of the program's other surface, at the bottom of the screen, opens
  above it, as far from its title as one under the bar, and picks by a press and by keys;
- `shell-menus.across`: a press on the one surface, on its menu's title, closes the menu open out of
  the other and does nothing more; both ways, and the next press opens that surface's menu;
- `shell-menus.dock-gone`: the other surface taken away with its menu open: the menu goes with it,
  the window has the keyboard, and the next press on the bar opens its menu and is not lost;
- `shell-menus.scale`: the display's scale changed with a menu open: it closes, the window has the
  keyboard, and the next one opens;
- `shell-menus.opaque`: nothing shows through the menu's material, light and dark: a pixel of it is
  the same over the dark desktop as over the white window;
- `shell-menus.hidden`: the bar taken away with a menu open: the menu goes with it, the window has the
  keyboard; brought back, its menu opens and picks. ROUNDS times;
- `shell-menus.alive`: through all of it the app was started once, and nothing logged a protocol
  error.

Whether a menu is open is read from the backend's trace, and its place from the compositor's
answer to it (KIT_OVERLAY_TRACE), as in overlay_surfaces.py: a popup's items are in no tree yet
(T535, P2).

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Each check prints PASS or FAIL with what it saw; the exit status is
the number of failures.

    python3 packages/components/test/shell_menus.py   # after building test/app/shellMenus.tsx and shell.tsx"""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
from overlay_surfaces import DOWN, ENTER, ESC, RIGHT, fields, glide  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402

BAR_APP = os.path.join(HERE, "app", "dist", "shell_menus.mjs")
WINDOW_APP = os.path.join(HERE, "app", "dist", "shell.mjs")
OUT = os.path.join(KIT, "tests", "results", "shell-menus")
NAME = "kit-shell-menus"
BAR_HEIGHT, BAR = 28, (0xC0, 0x20, 0x40)
KEY_A = 30
ROUNDS = 3
# The program's other surface: 200 points wide and 28 tall, centered at the bottom of the screen.
DOCK_AT = (500, 772)
# Between a menu and its title, on the screen (menu.tsx).
GAP = 2


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("shell-menus.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED shell-menus: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-shell-menus-", dir="/tmp")
    rt = os.path.join(work, "run")
    os.mkdir(rt, 0o700)
    state = os.path.join(work, "state.json")
    bar_inspect = Inspect(inspect_path(os.path.join(rt, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SHELL="1", KIT_OVERLAY_TRACE="1",
               KIT_INSPECT=bar_inspect.path, SHELL_TEST_STATE=state, DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "KIT_OVERLAY_SURFACES"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    ctl = os.path.join(rt, NAME + ".control")
    window = None
    # The bar's standard error is the compositor's, so its trace and what it picked are in this log.
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", NAME,
                                 "--control", "--no-shell-folders", "--shell", f"{NODE} {CLI} start --bundle {BAR_APP}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        said = lambda what: [ln.strip() for ln in open(log_path, errors="replace") if what in ln]
        picture = lambda: png_rows(ask(ctl, {"cmd": "picture"})["png"])
        shown = lambda: near(pixel(picture(), 1000, 14), BAR)
        ready = wait_for(lambda: os.path.exists(ctl), 15) and wait_for(shown, 40)
        if not ready:
            check("shell-menus.start", False, {"log": open(log_path, errors="replace").read()[-2000:]})
            return len(failures)
        window = App(bundle=WINDOW_APP, size="600x400", n=0, painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": NAME, "SHELL_TEST_MODE": "window"})
        window.wait_first_frame(30)
        window.wait_sockets()

        def win():
            return next((w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")), None)

        def key(code):
            ask(ctl, {"cmd": "test_key", "code": code})

        def click(p):
            ask(ctl, {"cmd": "test_click", "x": p[0], "y": p[1]})

        def in_window(node):
            """The centre of one of the window's elements, on the screen."""
            w, b = win(), find(window.tree(), node)["bounds"]
            return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2

        def surface_at(node):
            """Where the surface that holds `node` is on the screen."""
            return DOCK_AT if node == "dock" else (0, 0)

        def title(node):
            (x, y), b = surface_at(node), find(bar_inspect.tree(), node)["bounds"]
            return x + b[0] + b[2] / 2, y + b[1] + b[3] / 2

        def menus():
            """The ids of the popups open now, oldest first."""
            open_ = []
            for ln in said("kit: overlay-"):
                m = re.search(r"overlay-(?:step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", ln)
                if m and m.group(1):
                    open_.append(m.group(1))
                elif m:
                    open_ = [i for i in open_ if i != (m.group(2) or m.group(3))]
            return open_

        def place(at=(0, 0)):
            """Where the one open menu is on the screen, once the compositor has said so; `at`: where
            its surface is."""
            def last():
                ids = menus()
                got = [fields(ln) for ln in said("overlay-placed") if ids and f"id={ids[-1]} " in ln]
                if len(ids) != 1 or not got:
                    return None
                x, y, w, h = (float(got[-1][k]) for k in ("x", "y", "w", "h"))
                return [at[0] + x, at[1] + y, w, h]
            return wait_for(last, 5, 0.02)

        def row(p, i, rows=3):
            """The centre of row `i` of a menu placed at `p`, all its rows of one height."""
            return p[0] + p[2] / 2, p[1] + p[3] / 2 + (i - (rows - 1) / 2) * (p[3] - 10) / rows

        def opened(node="bar-file"):
            """A press on a title; where its menu then is, or None."""
            wait_for(lambda: not menus(), 3)
            click(title(node))
            return place(surface_at(node))

        def closed():
            return bool(wait_for(lambda: not menus(), 3, 0.02))

        def picked(do):
            """What the bar's app said it picked after `do`."""
            n = len(said("shell-menus: picked="))
            do()
            got = wait_for(lambda: said("shell-menus: picked=")[n:], 3, 0.02) or []
            return [ln.split("picked=", 1)[1] for ln in got]

        def keyboard():
            """Whether the window has the keyboard, waited for a moment."""
            return bool(wait_for(lambda: (win() or {}).get("focused"), 2, 0.02))

        def typed():
            n = find(window.tree(), "sh-field") or {}
            return n.get("value") or n.get("text") or ""

        def pressed():
            return (find(window.tree(), "sh-press") or {}).get("label") or (find(window.tree(), "sh-press") or {}).get("name")

        def down_return():
            key(DOWN)
            key(ENTER)

        click(in_window("sh-field"))
        has = keyboard()

        # On the screen: what is drawn in the middle of the menu's place was not there before.
        before = picture()
        p = opened()
        at = p and (int(p[0] + 6), int(p[1] + p[3] / 2))
        drawn = bool(p) and bool(wait_for(lambda: not near(pixel(picture(), *at), pixel(before, *at)), 3))
        t = title("bar-file")
        check("shell-menus.opens", has and p and p[1] >= BAR_HEIGHT and p[3] > 40 and p[0] < t[0] < p[0] + p[2] and drawn,
              {"place": p, "drawn": drawn, "title": t, "window had the keyboard": has, "log": [] if p else said("kit:")[-6:]})
        if not p:
            return len(failures)

        got, shut, back = picked(down_return), closed(), keyboard()
        check("shell-menus.keys", got == ["file-one"] and shut and back, {"picked": got, "closed": shut, "keyboard": back})

        p = opened()
        got, shut, back = picked(lambda: click(row(p, 1))) if p else None, closed(), keyboard()
        check("shell-menus.press", got == ["file-two"] and shut and back, {"place": p, "picked": got, "closed": shut, "keyboard": back})

        p, text = opened(), typed()
        key(ESC)
        shut, back = closed(), keyboard()
        key(KEY_A)
        after = wait_for(lambda: typed() != text and typed(), 3, 0.05)
        check("shell-menus.escape", p and shut and back and after == text + "a", {"place": p, "closed": shut, "keyboard": back, "field": [text, after]})

        p, n = opened(), pressed()
        click(in_window("sh-press"))
        shut, back = closed(), keyboard()
        time.sleep(0.3)
        check("shell-menus.outside", p and shut and back and pressed() == n == "pressed 0", {"place": p, "closed": shut, "keyboard": back, "button": pressed()})

        for name, at in (("title", title("bar-file")), ("bar", (1000, 14))):
            p = opened()
            click(at)
            shut, back = closed(), keyboard()
            check(f"shell-menus.{name}", p and shut and back, {"place": p, "closed": shut, "keyboard": back})

        p, a, b = opened(), title("bar-file"), title("bar-edit")
        first = menus()
        glide(ctl, a, b)
        moved = wait_for(lambda: menus() and menus() != first, 3, 0.02)
        p2 = place()
        got = picked(down_return)
        shut, back = closed(), keyboard()
        check("shell-menus.slide", p and moved and p2 and p2[0] > p[0] + 40 and got == ["edit-one"] and shut and back,
              {"from": p, "to": p2, "picked": got, "closed": shut, "keyboard": back})

        p = opened()
        first = menus()
        key(RIGHT)
        moved = wait_for(lambda: menus() and menus() != first, 3, 0.02)
        p2 = place()
        got = picked(lambda: key(ENTER))
        shut, back = closed(), keyboard()
        check("shell-menus.side", p and moved and p2 and p2[0] > p[0] + 40 and got == ["edit-one"] and shut and back,
              {"from": p, "to": p2, "picked": got, "closed": shut, "keyboard": back})

        p = opened("status")
        got = picked(lambda: click(row(p, 2))) if p else None
        shut, back = closed(), keyboard()
        check("shell-menus.alone", p and got == ["status-three"] and shut and back, {"place": p, "picked": got, "closed": shut, "keyboard": back})

        p = opened("dock")
        got = picked(lambda: click(row(p, 1))) if p else None
        shut, back = closed(), keyboard()
        p2 = opened("dock")
        got2 = picked(down_return)
        shut2, back2 = closed(), keyboard()
        check("shell-menus.second", p and p[1] + p[3] == DOCK_AT[1] - GAP and p[1] > 400 and got == ["dock-two"] and shut and back and p2 == p
              and got2 == ["dock-one"] and shut2 and back2,
              {"place": p, "picked": [got, got2], "closed": [shut, shut2], "keyboard": [back, back2], "again": p2})

        crossed = []
        for here, there in (("bar-file", "dock"), ("dock", "bar-file")):
            r = {"open out of": here, "place": opened(here)}
            click(title(there))
            r.update(closed=closed(), keyboard=keyboard())
            time.sleep(0.3)
            r.update(nothing_more=not menus())
            r.update(then=opened(there), picked=picked(down_return))
            crossed.append(r)
        first_of = {"dock": ["dock-one"], "bar-file": ["file-one"]}
        check("shell-menus.across", all(r["place"] and r["closed"] and r["keyboard"] and r["nothing_more"] and r["then"] for r in crossed)
              and [r["picked"] for r in crossed] == [first_of["dock"], first_of["bar-file"]], crossed)

        p = opened("dock")
        with open(state, "w") as f:
            f.write(json.dumps({"isDockShown": False}))
        shut, back = closed(), keyboard()
        p2 = opened()
        got = picked(down_return)
        with open(state, "w") as f:
            f.write(json.dumps({}))
        p3 = wait_for(lambda: find(bar_inspect.tree(), "dock"), 5) and opened("dock")
        got3 = picked(down_return)
        check("shell-menus.dock-gone", p and shut and back and p2 and got == ["file-one"] and p3 and got3 == ["dock-one"],
              {"place": p, "closed": shut, "keyboard": back, "the bar's": p2, "picked": [got, got3], "brought back": p3})

        p = opened()
        ask(ctl, {"cmd": "set_scale", "scale": 1.5})
        shut, back = closed(), keyboard()
        wait_for(shown, 10)
        p2 = opened()
        got = picked(down_return)
        ask(ctl, {"cmd": "set_scale", "scale": 1})
        wait_for(shown, 10)
        check("shell-menus.scale", p and shut and back and p2 and got == ["file-one"], {"place": p, "closed": shut, "keyboard": back, "then": p2, "picked": got})

        # At scale 2 the menu lies over the window, at 1 over the desktop: its material is one color.
        tones = []
        for scale in (1, 2):
            ask(ctl, {"cmd": "set_scale", "scale": scale})
            time.sleep(1)  # the bar, made again at the new scale
            wait_for(shown, 10)
            for look in ("light", "dark"):
                bar_inspect.call("appearance", dark=look == "dark")
                time.sleep(0.5)
                bare = picture()
                p = opened()
                time.sleep(0.6)  # the menu's fade
                at = [round(v * scale) for v in (p[0] + p[2] - 10, p[1] + p[3] / 2)]
                tones.append((look, scale, tuple(pixel(bare, *at)), tuple(pixel(picture(), *at))))
                key(ESC)
                closed()
        bar_inspect.call("appearance", dark=False)
        ask(ctl, {"cmd": "set_scale", "scale": 1})
        wait_for(shown, 10)
        apart = lambda a, b: max(abs(x - y) for x, y in zip(a, b))
        pairs = [(a, b) for a in tones[:2] for b in tones[2:] if a[0] == b[0]]
        check("shell-menus.opaque", all(apart(a[2], b[2]) > 100 and a[3] == b[3] for a, b in pairs), {"look, scale, under it, the menu": tones})

        rounds = []
        for _ in range(ROUNDS):
            r = {"place": opened()}
            with open(state, "w") as f:
                f.write(json.dumps({"isShown": False}))
            gone = lambda: not near(pixel(picture(), 1000, 14), BAR)
            r.update(gone=bool(wait_for(gone, 5)), closed=closed(), keyboard=keyboard())
            with open(state, "w") as f:
                f.write(json.dumps({"isShown": True}))
            r.update(again=bool(wait_for(shown, 10)))
            r.update(then=opened(), picked=picked(down_return))
            rounds.append(r)
        check("shell-menus.hidden", all(r["place"] and r["gone"] and r["closed"] and r["keyboard"] and r["again"] and r["then"] and r["picked"] == ["file-one"] for r in rounds),
              rounds)

        # The compositor says each start of the bar's process, and starts one again that ends.
        started, errors = said("` started (pid "), [ln for ln in said("rror") if re.search(r"protocol error|panicked|wl_display", ln)]
        check("shell-menus.alive", len(started) == 1 and not errors and comp.poll() is None, {"started": len(started), "errors": errors[-4:]})
    finally:
        if window:
            window.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        os.makedirs(OUT, exist_ok=True)
        shutil.copy(log_path, os.path.join(OUT, "compositor.log"))
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
