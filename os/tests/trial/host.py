# Trial only (T2657): boot the installed TEST disk once and run guest.py.
#   sudo python3 host.py DISK KEYS OUT ARG...   (ARG: 'mini', 'who', 'full N [VARIANT]')
import argparse, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import accounts as ac  # noqa: E402
import vmtest  # noqa: E402

disk, keys, out, *cmds = sys.argv[1:]
work = "/var/tmp/t2657-work"
os.makedirs(work, exist_ok=True)
os.makedirs(out, exist_ok=True)
a = argparse.Namespace(disk=disk, out=out, keys=keys, arch="x86_64", accel="kvm", memory=4096, size="1G", seed="2902789693",
                       boot_timeout=300, work=work, secure=True)
a.code, _ = vmtest.firmware_x86(True)
a.vars_source = vmtest.enrolled_vars(keys, os.path.join(work, "vars-enrolled.fd"))
ac.share("A", a)
ac.share("COUNTS", ac.SHORT)
b = ac.new_box("CDE", disk="14G")
b.push(os.path.join(HERE, "guest.py"), "/run/ag/trial.py")
t0 = time.time()
# "full N [VARIANT]" is run five rounds at a time, so that each batch is
# printed as it ends, and no more are begun after 32 minutes.
todo = []
for c in cmds:
    w = c.split()
    if w[0] == "full":
        todo += [" ".join(["full", "5"] + w[2:])] * (int(w[1]) // 5 or 1)
    else:
        todo.append(c)
for c in todo:
    if time.time() - t0 > 32 * 60:
        print("out of time", flush=True)
        break
    b.push_state()
    rc, text = b.run(f"python3 /run/ag/trial.py {c} 2>&1", timeout=2400)
    print(f"##### {c} (exit {rc})\n{text}", flush=True)
    b.pull_state()
b.poweroff()
