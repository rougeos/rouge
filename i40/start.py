"""Sign in, facts, the clean Trash. Used by each scenario."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403


def start(d, size="1G"):
    d.call("setup", size, timeout=600)
    f = d.call("facts")
    m = d.call("mounts")
    disk = d.disk()
    verdict("setup: image 40, desktop 90", f["pin"].startswith("72fe67ec1c"), **f)
    good = not payload(disk) and not records(disk) and set(disk["trash"]) >= {"files", "info"}
    if not verdict("setup: a new account with ~/files, ~/apps, ~/config, ~/trash and an empty Trash", good
                   and set(m["top"]) >= {"files", "apps", "config", "trash"}, home=m, files=sorted(disk["home"]), trash=sorted(disk["trash"])):
        raise Lost("the account is not as it should be")
    print(d.sh("cat ~/config/desktop/keyboard.json 2>/dev/null || echo no keyboard.json"))
    time.sleep(6)
    return Person(d)
