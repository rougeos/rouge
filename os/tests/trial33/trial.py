import os
import sys

sys.path.insert(0, "os/tools")
sys.path.insert(0, "os/tests")
import integrity
import integrity_lib as lib
import integrity_network as net

HERE = "os/tests/trial33"


def t_trial():
    with lib.vm(lib.overlay("ZZ"), "ZZ", memory=4096) as v:
        v.login(300)
        for f in ("network-radios.py", "network-service-guest.py", "network-cable-guest.py", "network-cables.py"):
            lib.push_file(v, f"os/tests/{f}", f"/run/{f}")
        lib.push_file(v, f"{HERE}/nc8.py", "/run/nc8.py")
        v.run("mkdir -p /run/g35 && chmod 755 /run/g35", check=True)
        for name, there in (("person-net-guest.py",) * 2, ("person-net-probe.py",) * 2, ("flatpak-repo.sh",) * 2, ("flatpak-guest.py", "fg.py")):
            lib.push_file(v, f"os/tests/{name}", f"/run/g35/{there}")
        lib.push_file(v, f"{HERE}/g35.py", "/run/g35/trial.py")
        v.run("chmod 644 /run/g35/*.py /run/g35/*.sh", check=True)
        for i in range(5):
            _, out = v.run("python3 -I /run/network-cable-guest.py changes 2>&1 | grep 'another range' ", timeout=900)
            print(f"ROW run {i + 1}\n{out}", flush=True)
        print(v.run("python3 -I /run/nc8.py 3 2>&1", timeout=900)[1], flush=True)
        print(v.run("python3 -I /run/g35/person-net-guest.py setup 2>&1 | tail -5", timeout=900)[1], flush=True)
        print(v.run("python3 -I /run/g35/trial.py 12 2>&1", timeout=1500)[1].replace("\r", ""), flush=True)
        v.poweroff()
    integrity.record("ZZ", "trial", "-", True, "")


integrity.TESTS["ZZ"] = t_trial
integrity.selected = lambda only: ["ZZ"]
sys.argv = ["integrity.py"] + sys.argv[1:]
integrity.main()
