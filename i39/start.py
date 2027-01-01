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
    home = f"/home/g38/user"
    verdict("setup: image 39, desktop 89", f["pin"].startswith("58d9383cfd"), **f)
    good = (len(m) == 2 and not payload(disk) and not records(disk) and set(disk["trash"]) == {"files", "info"}
            and sorted(disk["home"]) == ["Documents", "Downloads", "Projects"])
    if not verdict("setup: a new account with no files, a clean private Trash and the two mounts", good,
                   mounts=m, home=sorted(disk["home"]), trash=sorted(disk["trash"])):
        raise Lost("the private Trash is not as it should be")
    print(d.sh("cat ~/config/desktop/keyboard.json 2>/dev/null || echo no keyboard.json"))
    time.sleep(6)
    return Person(d)
