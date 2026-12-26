"""TRIAL ONLY (T1594): one character into two toolkits and a terminal, both keymaps, with the control."""
import time
from rig import App, Compositor, K, A, report, show

EMOJI = "\U0001F389"
checked = 0
for name in (A.only or "gtk4,qt,foot").split(","):
    comp = app = other = None
    try:
        comp = Compositor(name)
        # A program that does not have the keyboard, to see what reaches it.
        other = App(comp, "qt" if name != "qt" else "gtk3", "bystander")
        app = App(comp, name)
        before = other.events("keymap"), app.events("keymap")
        for code in (195, 84):
            for kind in ("own", "added"):
                for send in (False, True):
                    app.clear(); comp.key(K["a"])
                    r = comp.ask(cmd="test_type", text=EMOJI, keymap=kind, codes=[code], send=send)
                    comp.key(K["b"]); time.sleep(0.8)
                    got = app.text(); want = "a" + (EMOJI if send else "") + "b"; checked += 1
                    report(app=name, keymap=kind, code=code, send=send, ok=got == want, got=show(got), reads_as=show(r["reads_as"]),
                           keyboards=r["keyboards"], remembered=r["remembered"], us=r["us"])
        report(app=name, keymaps_focused=app.events("keymap") - before[1], keymaps_other=other.events("keymap") - before[0])
    except Exception as e:
        report(app=name, error=repr(e)[:800])
    finally:
        for x in (app, other):
            if x: x.stop()
        if comp: comp.stop()
print(f"DONE: {checked} cases", flush=True)
raise SystemExit(0 if checked else 1)
