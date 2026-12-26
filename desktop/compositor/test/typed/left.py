"""TRIAL ONLY (T1594): what is left for a program that cannot be typed to every emoji."""
import ctypes, os, sys, time
from rig import A, App, Compositor, K, DEAD, report, show

EMOJI = {"astral": "\U0001F389", "bmp": "\u2615", "bmp-vs16": "\u2764\uFE0F",
         "family": "\U0001F468\u200D\U0001F469\u200D\U0001F467\u200D\U0001F466", "tone": "\U0001F44D\U0001F3FD"}
# Codes a browser knows as keys, that few keyboards have.
NAMED = [117, 89, 124, 121, 95]
x = ctypes.CDLL("libxkbcommon.so.0")
report(app="xkbcommon", surrogate_as_utf32=[x.xkb_keysym_to_utf32(0x0100D83C), x.xkb_keysym_to_utf32(0x0100DF89)])
checked = 0


def around(comp, app, send):
    app.clear(); comp.key(K["a"]); r = send(); comp.key(K["b"])
    return show(app.settle()), r


def run(name, label, env, cases, flags=()):
    global checked
    comp = app = None
    os.environ.pop("ROUGE_TRIAL_TEXT_INPUT", None)
    A.chromium_flags = list(flags)
    try:
        comp = Compositor(f"{name}-{label}", env); app = App(comp, name)
        for what, send in cases(comp):
            got, r = around(comp, app, send); checked += 1
            report(app=name, way=label, case=what, got=got, to=r.get("to"))
        app.clear(); comp.key(DEAD); comp.key(K["e"])
        report(app=name, way=label, case="dead key after", got=show(app.settle()))
    except Exception as e:
        report(app=name, way=label, error=repr(e)[:600])
    finally:
        if app: app.stop()
        if comp: comp.stop()


typed = lambda comp: [(f"{n} {kind}", lambda e=e, kind=kind: comp.ask(cmd="test_type", text=e, keymap=kind, codes=NAMED, send=True)) for n, e in EMOJI.items() for kind in ("own", "added")]
pasted = lambda comp: [(n, lambda e=e: comp.ask(cmd="test_paste", text=e)) for n, e in EMOJI.items()]
inserted = lambda comp: [(n, lambda e=e: comp.ask(cmd="test_insert", text=e)) for n, e in EMOJI.items()]
for name in ("chromium", "electron"):
    run(name, "typed on named codes", {}, typed)
    run(name, "paste", {}, pasted)
    run(name, "text input", {"ROUGE_TRIAL_TEXT_INPUT": "1"}, inserted)
    run(name, "text input with the flag", {"ROUGE_TRIAL_TEXT_INPUT": "1"}, inserted, ["--enable-wayland-ime", "--wayland-text-input-version=3"])
for name in ("gtk4", "qt", "firefox", "foot"):
    run(name, "paste", {}, pasted)
print(f"DONE: {checked} cases", flush=True)
raise SystemExit(0 if checked else 1)
