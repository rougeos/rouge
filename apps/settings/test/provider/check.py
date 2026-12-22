"""Run in a Kit test session with assistive on and the two bundles beside one another."""
from pathlib import Path
import sys

KIT = Path(__file__).resolve().parents[4] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
sys.path.insert(0, str(KIT / "packages/components/test"))
from atspi import Client
from kitapp import App, find
from behaviour import key, wait_for

# AT-SPI state numbers. Role 62 is the toggle button in Kit's controls fixture.
CHECKED, FOCUSED = 4, 12


def verify(app, client, path, expected, checked):
    def snapshot():
        tree = app.tree()
        status = find(tree, "status")
        if status and status.get("label") == expected:
            return find(tree, "mail")

    switch = wait_for(snapshot, tries=30)
    assert switch and switch["role"] == "switch" and switch["label"] == "Mail", app.tree()
    assert "focused" in switch["states"] and ("checked" in switch["states"]) == checked, switch
    # Query the very same accessible object after every transition.
    control = client.node(path)
    assert control["name"] == "Mail" and control["role"] == "62" and "Action" in control["ifaces"], control
    assert FOCUSED in control["states"] and (CHECKED in control["states"]) == checked, control
    assert client.find(expected), client.tree()
    print("PASS", expected, control, flush=True)


def exercise(scenario, result):
    app = App(bundle=sys.argv[1], size="360x200", env={"TRIAL_SCENARIO": scenario})
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        client = Client(app.p.pid)
        mail = wait_for(lambda: client.find("Mail"))
        assert mail, client.tree()
        app.action("mail", "focus")
        app.inspect.idle(5)
        verify(app, client, mail["path"], "Off", False)
        key("space")
        if scenario == "stall":
            verify(app, client, mail["path"], "Pending", True)
        verify(app, client, mail["path"], result, result == "On")
    finally:
        app.stop()


for scenario, result in [("confirm", "On"), ("refuse", "Refused"), ("stall", "Unavailable")]:
    exercise(scenario, result)
