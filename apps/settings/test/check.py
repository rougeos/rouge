"""Exercise the shipped Settings bundle in Kit's headless Linux session."""
import json
from pathlib import Path
import sys
import tempfile

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures
from driving import click, wait_for
from kitapp import App, window_rect
from reading import node


def reading(family, source, value):
    return {"lines": [
        {"family": family, "protocol": 1},
        {"source": source, "state": "noService" if value is None else "value", "value": value},
    ], "then": "wait"}


def expect(app, name, item, label):
    actual = lambda: node(app, "settings-" + item).get("label")
    check("settings." + name, wait_for(lambda: actual() == label, tries=40), actual())


def capture(app, name):
    folder = BUILD / "ci-logs" / "settings"
    folder.mkdir(parents=True, exist_ok=True)
    app.inspect.idle(5)
    app.inspect.present()
    app.inspect.snapshot(str(folder / f"{name}.png"))
    (folder / f"{name}.json").write_text(json.dumps(app.tree(), indent=2))


def exercise(home, desktop):
    # Exercise both sides of the distinction using Kit's existing test helper.
    # A missing service cannot tell us that the machine has no battery.
    data = home / "apps" / "com.rougeos.Settings" / "data"
    reserved = data.parent / "reserved"
    for folder in (data, reserved):
        folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    plan = home / "readings.json"
    plan.write_text(json.dumps({
        "power": reading("power", "power.battery", {"isPresent": False} if desktop else None),
        "sound": reading("sound", "sound.output", {
            "isPresent": True, "name": "Speakers", "volume": 0.4, "isMuted": False,
        } if desktop else None),
    }))
    app = App(bundle=str(APP / "dist/app.mjs"), cwd=APP, size=None, env={
        "HOME": str(home), "XDG_DATA_HOME": str(data), "KIT_LANG": "en",
        "KIT_APP_ID": data.parent.name, "ROUGE_RESERVED_DIR": str(reserved),
        "KIT_SYSTEM_HELPER": str(KIT / "packages/system/test/fakeHelper.mjs"),
        "FAKE_HELPER_PLAN": str(plan), "FAKE_HELPER_LOG": str(home / "readings.log"),
    })
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        if not desktop:
            rect = window_rect(app.p.pid)
            check("settings.size", rect and [rect["width"], rect["height"]] == [980, 680], rect)
            expect(app, "no-power", "battery-status-label", "Battery service unavailable")
            expect(app, "unknown-hardware", "title", "Battery")
            capture(app, "unavailable")
            click(app, "settings-area-sound")
            expect(app, "sound", "title", "Sound")
            expect(app, "no-sound", "sound-status-label", "Sound service unavailable")
            controls = [key for key in ("settings-sound-volume-knob", "settings-sound-mute") if node(app, key)]
            check("settings.no-controls", not controls, controls)
        else:
            expect(app, "reopen", "title", "Sound")
            expect(app, "level", "sound-volume-row-value", "40%")
            for key in ("settings-sound-volume-knob", "settings-sound-mute"):
                bounds = wait_for(lambda: node(app, key).get("bounds"), tries=40)
                check(key, bounds and min(bounds[2:]) > 0, bounds)
            capture(app, "sound")
            click(app, "settings-area-battery")
            expect(app, "desktop", "title", "Power")
            expect(app, "no-battery", "battery-status-label", "No battery detected")
            capture(app, "power")
    finally:
        app.stop()


if __name__ == "__main__":
    BUILD.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD, prefix="settings-") as root:
        exercise(Path(root), desktop=False)
        exercise(Path(root), desktop=True)
    sys.exit(len(failures))
