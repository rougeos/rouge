import sys

sys.path.insert(0, "os/tools")
sys.path.insert(0, "os/tests")
import integrity
import integrity_lib as lib


def t_loop():
    with lib.vm(lib.overlay("ZZ"), "ZZ") as v:
        v.login(300)
        for f in ("network-radios.py", "network-service-guest.py", "network-cable-guest.py", "network-cables.py"):
            lib.push_file(v, f"os/tests/{f}", f"/run/{f}")
        lib.push_file(v, "os/tests/trial33/nc8b.py", "/run/nc8b.py")
        print(v.run("python3 -I /run/nc8b.py 30 8 2>&1", timeout=1500)[1].replace("\r", ""), flush=True)
        v.poweroff()
    integrity.record("ZZ", "trial", "-", True, "")


integrity.TESTS["ZZ"] = t_loop
integrity.selected = lambda only: ["ZZ"]
sys.argv = ["integrity.py"] + sys.argv[1:]
integrity.main()
