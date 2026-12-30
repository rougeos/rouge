"""A trial, not a check (T2743): the locked and the sign-in screen as the program draws them under our compositor,
at scale 2, into $KIT_JOB_FILES. Removed before the branch is handed over."""
import base64, json, os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import signIn  # noqa: E402  (puts kit/tests/lib on the path)
import lock  # noqa: E402
from compositor import ask, start, wait_for  # noqa: E402
from upower import FAKE_POWER, UPower  # noqa: E402

OUT = os.environ["KIT_JOB_FILES"]
SIZE = (1280, 800)


def shot(name, is_greeter, people=1, others=False, listed=None):
    work = tempfile.mkdtemp(prefix="t2743-", dir="/tmp")
    state = {"version": 1, "kept": True, "saved": 1, "internet": "unknown", "cable": "unplugged", "wifi": {"on": True, "joined": {
        "name": {"text": "Home", "bytes": base64.b64encode(b"Home").decode()}, "security": "password", "bars": 3, "network": "7f3a90c2"}}}
    with open(os.path.join(work, "state.json"), "w") as f:
        json.dump(state, f)
    lists = os.path.join(work, "lists")
    os.mkdir(lists, 0o700)
    if listed:
        rows = [{"account": n, "revision": 1, "name": n, "administrator": i == 0, "own": i == 0, "may": []} for i, n in enumerate(listed)]
        with open(os.path.join(lists, f"{os.getuid()}.json"), "w") as f:
            json.dump({"version": 1, "complete": True, "accounts": rows}, f)
    built = open(signIn.BUNDLE).read().replace(lock.NETWORK, os.path.join(work, "state.json")).replace("/run/rouge/accounts-list/", lists + "/")
    bundle = os.path.join(signIn.APP, "dist", "shot.mjs")
    with open(bundle, "w") as f:
        f.write(built)
    bus = f"unix:path={work}/no-bus"
    if FAKE_POWER:
        upower = UPower()
        upower.start()
        bus = upower.address
    folder = os.path.join(work, "shell.d")
    os.mkdir(folder)
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS={bus} {shutil.which('node')} {signIn.CLI} start --app {signIn.APP} --bundle {bundle}\nlock = yes\n")
    env = {"KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts")}
    if is_greeter:
        accounts = signIn.Accounts(os.path.join(work, "accounts"))
        accounts.people = [signIn.someone(n) for n in (signIn.ANN, signIn.MEI, signIn.TOM)[:people]]
        accounts.last = signIn.ANN
        home = os.path.join(work, "home")
        os.mkdir(home)
        env.update(XDG_SESSION_CLASS="greeter", HOME=home, USER="greeter-of-the-check")
        os.environ.pop("DBUS_SESSION_BUS_ADDRESS", None)
    else:
        from between import Accounts
        accounts = Accounts(os.path.join(work, "accounts"))
        accounts.others = others
        env.update(USER="annwyl")
    comp, log, log_path, ctl = start(2, work, "shot", "/bin/true", env, SIZE, more=("--shell-folders", folder, "--start", "locked"))

    def seen():
        answer = ask(ctl, {"cmd": "lock_state"})
        p = answer["program"]
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and p["shown"] == 1
    try:
        ok = wait_for(lambda: os.path.exists(ctl), 15) and wait_for(seen, 40)
        time.sleep(6)
        png = ask(ctl, {"cmd": "picture"})["png"]
        with open(os.path.join(OUT, f"{name}.png"), "wb") as f:
            f.write(png)
        print(name, "seen" if ok else "NOT SEEN", "battery" if FAKE_POWER else "no stand-in power service", flush=True)
    finally:
        comp.kill()
        log.close()
        shutil.copy(log_path, os.path.join(OUT, f"{name}.log"))


for args in (("sign-in-one", True, 1), ("sign-in-three", True, 3), ("locked-one-account", False, 1, True, ("annwyl",)), ("locked-two-accounts", False, 1, True, ("annwyl", "meifang"))):
    try:
        shot(*args)
    except Exception as e:  # noqa: BLE001
        print(args[0], "failed:", repr(e), flush=True)
