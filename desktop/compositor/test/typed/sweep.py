"""TRIAL ONLY (T1594): which evdev codes carry the emoji into a program, and what the program
takes each for. `a`, the emoji on that code, `b`."""
import time
from rig import A, App, Compositor, K, BACK, CTRL, report, show

EMOJI = "\U0001F389"
# Shift, Control, Alt, Super, Caps Lock.
MODIFIERS = {29, 42, 54, 56, 58, 97, 100, 125, 126}
checked = 0
for name in (A.only or "chromium,electron,firefox,sdl3,sdl2,gtk4,qt").split(","):
    comp = app = None
    good, dropped, odd, names = [], [], {}, {}
    restarts = 0

    def start():
        global comp, app
        if app: app.stop()
        if comp: comp.stop()
        comp = Compositor(f"{name}-{restarts}"); app = App(comp, name)

    try:
        start()
        for code in range(1, 248):
            if code in MODIFIERS:
                continue
            app.clear()
            comp.key(K["a"], gap=0.01)
            comp.ask(cmd="test_type", text=EMOJI, keymap="own", codes=[code], send=True)
            comp.key(K["b"], gap=0.01)
            got = app.settle(quiet=0.15, most=2.0); checked += 1
            if got == "a" + EMOJI + "b": good.append(code)
            elif got == "ab": dropped.append(code)
            else: odd[code] = show(got)
            # What the program says the key was: a page's key and code, SDL's scancode.
            for k in app.keys:
                if (k[0] in (EMOJI, "Process", "Unidentified") if len(k) == 3 else k[-1] == str(ord(EMOJI))):
                    names[code] = k[1] if len(k) == 3 else k[0]
            # A code that did something else leaves the program in another state.
            if got not in ("a" + EMOJI + "b", "ab"):
                restarts += 1; start()
    except Exception as e:
        report(app=name, error=repr(e)[:600], at=len(good) + len(dropped) + len(odd))
    finally:
        if app: app.stop()
        if comp: comp.stop()
    report(app=name, good=good, dropped=dropped if len(dropped) < len(good) else f"{len(dropped)} others", odd=odd)
    report(app=name, names=names)
print(f"DONE: {checked} cases", flush=True)
raise SystemExit(0 if checked else 1)
