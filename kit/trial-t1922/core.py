"""A trial, never lands (T1922): whether a program that takes core dumps through a pipe is started for a process with a core limit of 0, and of 1. As root, on a machine of its own."""
import os, resource, signal, subprocess, tempfile, time
d = tempfile.mkdtemp(); h = d + "/takes"; os.chmod(d, 0o755)
open(h, "w").write(f"#!/bin/sh\nn=$(wc -c)\necho \"$1 $n\" >> {d}/said\n"); os.chmod(h, 0o755)
was = open("/proc/sys/kernel/core_pattern").read()
try:
    open("/proc/sys/kernel/core_pattern", "w").write(f"|{h} %P")
    for limit in (0, 1):
        p = subprocess.Popen(["sleep", "60"], preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_CORE, (limit, limit)))
        time.sleep(0.2); p.send_signal(signal.SIGSEGV); p.wait(); time.sleep(1)
        said = open(d + "/said").read() if os.path.exists(d + "/said") else ""
        print(f"CORE limit {limit}: ended by signal {-p.returncode}; the program that takes them was {'started and got ' + said.split()[-1] + ' bytes' if str(p.pid) in said else 'not started'}", flush=True)
finally: open("/proc/sys/kernel/core_pattern", "w").write(was)
