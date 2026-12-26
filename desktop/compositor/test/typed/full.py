"""TRIAL ONLY (T1594): an emoji typed into each program, among the things a person does around it.
Each case runs with nothing sent (the control) and then with each keymap: what arrived must be the
control's text with the emoji in it once."""
import os, signal, time
from rig import A, App, Compositor, K, report, show, SHIFT, CTRL, COMPOSE, DEAD, CAPS

E = {"one": "\U0001F389", "vs16": "\u2764\uFE0F", "tone": "\U0001F44D\U0001F3FD",
     "family": "\U0001F468\u200D\U0001F469\u200D\U0001F467\u200D\U0001F466", "flag": "\U0001F1EF\U0001F1F5",
     "kiss": "\U0001F468\U0001F3FB\u200D\u2764\uFE0F\u200D\U0001F48B\u200D\U0001F468\U0001F3FF"}
CODES = [195, 196, 197, 198, 199, 84, 240, 241, 242, 243]
MENU, RCTRL = 127, 97
os.environ.update(XKB_DEFAULT_LAYOUT="us,de", XKB_DEFAULT_VARIANT="intl,", XKB_DEFAULT_OPTIONS="compose:rctrl,grp:menu_toggle")


def cases(comp, app, emoji):
    k = lambda *cs: [comp.key(K[c]) for c in cs]

    def plain(name):
        return lambda e: (k("a"), e(E[name]), k("b"))

    def fast(e):
        comp.key(K["a"], gap=0); comp.key(K["b"], gap=0); e(E["one"]); comp.key(K["c"], gap=0); comp.key(K["d"], gap=0)

    def pace(e):
        for c in "ab": comp.key(K[c], gap=0.12)
        e(E["one"]); time.sleep(0.12)
        for c in "cd": comp.key(K[c], gap=0.12)

    def dead(e):
        comp.key(DEAD); e(E["one"]); k("e", "x")

    def compose(e):
        comp.key(COMPOSE_KEY); k("o"); e(E["one"]); k("c", "x")

    def held(e):
        comp.key(K["a"], "press"); time.sleep(1.0); e(E["one"]); time.sleep(1.0); comp.key(K["a"], "release"); k("b")

    def shift(e):
        comp.key(SHIFT, "press"); k("a"); e(E["one"]); k("b"); comp.key(SHIFT, "release"); k("c")

    def caps(e):
        comp.key(CAPS); k("a"); e(E["one"]); k("b"); comp.key(CAPS); k("c")

    def layout(e):
        comp.key(MENU); k("y"); e(E["one"]); k("y"); comp.key(MENU); k("y")

    def shortcut(e):
        k("a", "b"); e(E["one"]); comp.chord(CTRL, K["a"]); k("x")

    def stalled(e):
        os.killpg(app.p.pid, signal.SIGSTOP)
        try:
            comp.key(K["a"], gap=0); e(E["one"]); comp.key(K["b"], gap=0); time.sleep(0.5)
        finally:
            os.killpg(app.p.pid, signal.SIGCONT)

    COMPOSE_KEY = RCTRL
    out = {name: plain(name) for name in E}
    out.update(fast=fast, pace=pace, dead=dead, compose=compose, held=held, shift=shift, caps=caps, layout=layout, shortcut=shortcut, stalled=stalled)
    return out


def judge(case, control, got, emoji):
    if case == "shortcut":
        return got == control  # selected and typed over, the emoji with the rest
    if case == "held":
        # How often a held key repeats differs from run to run.
        squeeze = lambda t: __import__("re").sub("a+", "a", t)
        control, got = squeeze(control), squeeze(got)
        return got.count(emoji) == 1 and squeeze(got.replace(emoji, "")) == control
    return got.count(emoji) == 1 and got.replace(emoji, "", 1) == control


apps = (A.only or "gtk4,gtk3,qt,firefox,chromium,electron,kit,foot,alacritty,kitty,konsole,ptyxis,xfce4-terminal,sdl2,sdl3,libreoffice").split(",")
checked = wrong = 0
for name in apps:
    comp = app = other = None
    try:
        comp = Compositor(name)
        other = App(comp, "qt" if name != "qt" else "gtk3", "bystander")
        app = App(comp, name)
        before = None if name == "kit" else (other.events("keymap"), app.events("keymap"))
        sent_times = 0
        for case, run in cases(comp, app, E).items():
            if A.cases and case not in A.cases.split(","):
                continue
            emoji = E.get(case, E["one"])
            control, row = None, {}
            for kind in (None, "own", "added"):
                app.clear(); told = {}

                def typed(text, kind=kind):
                    global sent_times
                    r = comp.ask(cmd="test_type", text=text, keymap=kind or "own", codes=CODES, send=kind is not None)
                    told.update(r)
                run(typed)
                got = app.settle(most=10.0 if case == "stalled" else 6.0)
                if case == "shortcut" and app.terminal:
                    pass
                if kind is None:
                    control = got; row["control"] = show(got)
                else:
                    ok = judge(case, control, got, emoji); checked += 1; wrong += not ok
                    row[kind] = "ok" if ok else {"got": show(got)}
                    if case == "held":  # how often the key repeated before the emoji and after it
                        row[kind + " held"] = [part.count("a") for part in got.partition(emoji)[::2]]
                    row.setdefault("remembered", 0); row["remembered"] += told.get("remembered", 0)
                    if told.get("reads_as") != emoji: row[kind + " reads_as"] = show(told.get("reads_as", ""))
                time.sleep(0.2)
            report(app=name, case=case, **row)
            if case == "one" and not control:
                print("SAID", "\n".join(app.said[-30:]) or open(app.log, errors="replace").read()[-1500:], flush=True)
                raise RuntimeError("input does not arrive: nothing counted")
        # The evdev code: one unused, one named, the highest.
        for code in () if A.cases else (84, 240, 247):
            app.clear(); r = comp.ask(cmd="test_type", text=E["one"], keymap="own", codes=[code], send=True)
            report(app=name, case=f"code {code}", got=show(app.settle()), keys=app.keys[-2:])
        # How long until it is there, beside a plain key.
        for kind in () if name == "libreoffice" or A.cases else ("plain", "own", "added"):
            times = []
            for _ in range(5):
                app.clear(); time.sleep(0.1); t0 = time.monotonic()
                if kind == "plain": comp.key(K["a"], gap=0)
                else: comp.ask(cmd="test_type", text=E["one"], keymap=kind, codes=CODES, send=True)
                want = "a" if kind == "plain" else E["one"]
                while want not in app.text() and time.monotonic() - t0 < 3: time.sleep(0.002)
                times.append(round((time.monotonic() - t0) * 1000, 1) if want in app.text() else None)
                time.sleep(0.2)
            report(app=name, case="ms " + kind, ms=times)
        if before:
            report(app=name, case="keymaps", focused=app.events("keymap") - before[1], bystander=other.events("keymap") - before[0])
    except Exception as e:
        report(app=name, error=repr(e)[:800])
    finally:
        for x in (app, other):
            if x: x.stop()
        if comp: comp.stop()
print(f"DONE: {checked} cases, {wrong} not as the control", flush=True)
raise SystemExit(0 if checked else 1)
