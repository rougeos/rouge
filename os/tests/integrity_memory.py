"""integrity_memory.py: the memory guarantees, Node, fonts and the app repository. Part of
integrity.py, which lists its files."""
import contextlib
import json
import os
import re
import tempfile
import time

from integrity_lib import *  # noqa: E402,F401,F403
from integrity_questions import keys, strokes  # noqa: E402
import vmtest  # noqa: E402


def kv(out):
    """KEY=VALUE lines of a command's output, as a dict."""
    return dict(l.split("=", 1) for l in out.splitlines() if re.match(r"^[a-z_0-9]+=", l))


# The bounds of M1, from the measurements in spec 32 section 2.2.2.
M1_PROBE_WORST_MS = 500      # the session's stand-in: worst delay of one 50 ms wake
M1_SHELL_WORST_S = 10        # the root shell on the serial console: worst answer
M1_HOG_END_S = 180           # the hog's scope is ended within this many seconds
# What a web browser needs in one app's scope (T2808): 400 pages at about 27
# processes and threads each, on a computer of 8 GB (about 7600 MiB usable).
M1_BROWSER_TASKS = 400 * 27
M1_BROWSER_MEMORY_MIB = 7600


def tasks_limits_ok(limit, app_slice, peak, memtotal_mib):
    """M1's judgement of an app's tasks limit, as read in this machine: the
    bomb reached it, all apps together have more (so another app still starts),
    and, being a share of a limit that grows with memory, it holds the browser
    on an 8 GB computer."""
    return (0 < limit < app_slice and 0.9 * limit <= peak <= limit
            and limit * M1_BROWSER_MEMORY_MIB >= M1_BROWSER_TASKS * memtotal_mib)


def probe_beside(pk, answers):
    """M1's evidence on the probe's worst wake: what it was made of, and, of the
    serial shell's answers (the guest's time at the end, seconds), the nearest."""
    at = float(pk.get("probe_worst_at") or 0)
    if not at or not answers:
        return "the probe's worst wake: not known"
    near, worst = min(answers, key=lambda a: abs(a[0] - at)), max(answers, key=lambda a: a[1])
    return (f"the probe's worst wake (ms; steal, cpu and own: in the wake/in its second): {pk.get('probe_worst_why')}\n"
            f"the serial shell beside it: {near[1]:.2f} s, {abs(near[0] - at):.1f} s from it; "
            f"its own worst {worst[1]:.2f} s, {abs(worst[0] - at):.1f} s from it")


def t_memory():
    """M1: compressed memory and the session's layout under pressure (T085,
    spec 32 section 2), in a 4 GiB machine with no desktop."""
    crit = ("zram0 is the only swap, zstd, the size of memory (at most 16 GiB), zswap off, swappiness 100 "
            "and page-cluster 0; a test user signed in through PAM has session.slice (CPU weight 1000, not "
            "watched by systemd-oomd) and app.slice (watched for memory pressure and swap); a scope in "
            "app.slice that fills memory without end is ended as a whole by systemd-oomd (oomd's journal marks "
            "the scope, the user's manager logs that systemd-oomd killed its processes, result oom-kill) within {M1_HOG_END_S} s, two smaller app scopes and the stand-in in session.slice keep "
            f"running, the stand-in's worst delay stays under {M1_PROBE_WORST_MS} ms and the root shell answers "
            f"every command within {M1_SHELL_WORST_S} s; a fork bomb in an app scope stops at the scope's tasks "
            "limit, which is below all apps' together and, scaled to an 8 GB computer, at least a browser's "
            f"{M1_BROWSER_TASKS} tasks, and the session can still start a process")
    d = overlay("M1")
    ev, ok = [], True
    with vm(d, "M1", memory=4096) as v:
        v.login(300)
        _, z = v.run("/usr/libexec/rouge/test-memory zram")
        zk = kv(z)
        mem, size = int(zk.get("memtotal_mib", 0)), int(zk.get("disksize_mib", 0))
        z_ok = (zk.get("units", "").split() == ["active", "active"]
                and zk.get("swaps", "").startswith("/dev/zram0 partition 100;") and zk["swaps"].count(";") == 1
                and zk.get("algorithm") == "zstd" and abs(size - min(mem, 16384)) <= 1
                and zk.get("zswap") == "N" and zk.get("swappiness") == "100" and zk.get("page_cluster") == "0")
        ev.append(f"-- zram ({'ok' if z_ok else 'NOT OK'})\n{z}")
        ok &= z_ok

        # systemd-oomd alone, as in an image without the desktop: the memory
        # guard of this image would pause the hog first (MG1).
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "memory-guard-guest.py"), "/run/memory-guard-guest.py")
        v.run("python3 -I /run/memory-guard-guest.py pausing off", timeout=120, check=True)

        _, s = v.run("/usr/libexec/rouge/test-memory session", timeout=120)
        sk = kv(s)
        watches = [l for l in s.splitlines() if l.startswith("oomd_watches=")]
        s_ok = (sk.get("user_manager") == "active" and sk.get("logind_user_sessions") == "1"
                and "CPUWeight=1000" in s.split("session.slice:")[1].split("\n")[0]
                and any(w.endswith("/app.slice") for w in watches)
                and not any("session.slice" in w for w in watches))
        ev.append(f"-- session ({'ok' if s_ok else 'NOT OK'})\n{s}")
        ok &= s_ok

        # The memory pressure step runs in the background in the guest; the
        # serial shell is asked something every 2 s meanwhile, and timed.
        v.run("(/usr/libexec/rouge/test-memory pressure > /var/tmp/rouge-mtest-pressure.out 2>&1; "
              "echo done > /var/tmp/rouge-mtest-pressure.done) &")
        shell_worst, answers, t0 = 0.0, [], time.time()
        while time.time() - t0 < M1_HOG_END_S + 120:
            t = time.time()
            try:
                _, done = v.run("cat /var/tmp/rouge-mtest-pressure.done 2>/dev/null; cat /proc/loadavg >/dev/null; "
                                "echo at=$EPOCHREALTIME", timeout=60)
            except vmtest.Timeout:
                shell_worst = max(shell_worst, time.time() - t)
                ev.append("the serial shell did not answer within 60 s")
                break
            took = time.time() - t
            shell_worst = max(shell_worst, took)
            answers.append((float(kv(done).get("at") or 0), took))
            if "done" in done:
                break
            time.sleep(2)
        _, p = v.run("cat /var/tmp/rouge-mtest-pressure.out")
        pk = kv(p)
        hog = pk.get("scope_hog", "")
        p_ok = (hog in ("inactive oom-kill", "failed oom-kill")
                and int(pk.get("hog_ended_after_s", 9999)) <= M1_HOG_END_S
                and pk.get("hog_processes_left") == "0"
                and int(pk.get("oomd_marked_lines", 0)) >= 1 and int(pk.get("manager_oomd_lines", 0)) >= 1
                and pk.get("scope_small1", "").startswith("active") and pk.get("scope_small2", "").startswith("active")
                and pk.get("probe_unit", "").startswith("active")
                and float(pk.get("probe_worst_ms", 1e9)) < M1_PROBE_WORST_MS
                and int(pk.get("probe_seconds", 0)) > 20
                and shell_worst < M1_SHELL_WORST_S)
        ev.append(f"-- pressure ({'ok' if p_ok else 'NOT OK'}); serial shell worst answer {shell_worst:.1f} s\n"
                  f"{probe_beside(pk, answers)}\n{p}")
        ok &= p_ok

        _, f = v.run("/usr/libexec/rouge/test-memory forkbomb", timeout=180)
        fk = kv(f)
        app_slice = re.search(r"^app\.slice:.*\bTasksMax=(\d+)", s, re.M)
        f_ok = (fk.get("bomb_tasks_max", "").isdigit()
                and fk.get("service_tasks_max") == fk.get("bomb_tasks_max")
                and app_slice is not None
                and tasks_limits_ok(int(fk["bomb_tasks_max"]), int(app_slice[1]),
                                    int(fk.get("bomb_tasks_peak", 0)), mem)
                and fk.get("session_can_start") == "yes"
                and fk.get("bomb_left") == "0"
                and float(fk.get("probe_worst_ms", 1e9)) < M1_PROBE_WORST_MS)
        ev.append(f"-- fork bomb ({'ok' if f_ok else 'NOT OK'})\n{f}")
        ok &= f_ok
        v.run("/usr/libexec/rouge/test-memory cleanup", timeout=60)
        v.poweroff()
    record("M1", "Compressed memory, and the session's layout under memory pressure and a fork bomb", crit, ok,
           "\n".join(ev))


# Every check of os/tests/memory-guard-guest.py: one that was not reached fails.
MG1_CHECKS = """
account signed-in image-pausing-files image-pauses desktop-keeps-memory oomd-later shipped-watches shipped-no-capability shipped-no-socket trigger shipped-says
shipped-freezes-nothing pausing-starts leader-answered root-refused accounts-socket-roots-own healthy-load-not-paused
paused-and-listed install-not-paused frozen-not-ended says-pausing loop-first-in-line manager-answers
pushed-out rename-refused held-ready held-answered enough-at-first enough-in-the-end
password-check still-paused end-gives-memory-back go-on-thaws paused-again killed-then-thawed
stopped-leaves-nothing-frozen desktop-gone-lets-go other-person-paused programs-cannot-end-others-pause guard-stops-first shut-down-app-sees-term paused-before-sign-out sign-out sign-out-told-the-guard nothing-left
""".split()


def t_memory_guard():
    """MG1: the memory guard only watching and pausing (T1308,
    spec 32 section 2.2), in a 4 GiB machine with no desktop."""
    crit = ("as the image has it, rouge-memory pauses, keeps the desktop 700 MiB and systemd-oomd acts later; without "
            "the drop-ins, as an image without the desktop, it watches with no capability and no socket, writes to the "
            "journal when it would pause apps and freezes nothing; pausing, a program that takes all memory is paused and not ended, "
            "the person's manager answers, its memory is pushed out and its group cannot be "
            "renamed, a password is checked in under 5 s, End gives its "
            "memory back, Resume thaws the rest, a load of the machine's memory is not paused, nothing stays frozen "
            "when the service is killed or stopped or the desktop goes, the guard stops before a person's manager and session, so that a "
            "paused app sees SIGTERM when both are stopped, and a sign-out while paused ends in under 10 s; with a second person paused too, a program of "
            "the first that is not their desktop cannot end that pause")
    d = overlay("MG1")
    with vm(d, "MG1", memory=4096) as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "memory-guard-guest.py"), "/run/memory-guard-guest.py")
        _, out = v.run("python3 -I /run/memory-guard-guest.py", timeout=900)
        v.poweroff()
    try:
        checks = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        checks = {}
    bad = [c for c in MG1_CHECKS if checks.get(c) is not True] + [c for c, good in checks.items() if not good]
    record("MG1", "The memory guard: apps are paused and the person chooses", crit, not bad,
           f"failed or not reached: {sorted(set(bad))}\n{out}")


def t_memory_question():
    """MG2: memory runs out under the desktop, with everything as the image
    ships it (T1622): the question, apps ended by the keyboard, the rest on."""
    title = "Memory runs out: the desktop asks, the chosen app is ended, the others go on"
    crit = ("in a 4 GiB machine with a person's desktop, one app takes memory without end: the desktop's question comes "
            "and lists it beside an app with a window and one without; nothing of the desktop's own is paused, nor the app "
            "of a second person who has no desktop; on the "
            "machine's keyboard its Force Quit ends that app and no other; so does the one of an app of ours, which opens "
            "again with a window once the rest have gone on; Resume thaws the rest, whose window is still there")
    ev, checks = [], {}
    t0 = time.time()

    def note(text):
        ev.append(f"[{time.time() - t0:.0f} s] {text}")
        print(ev[-1], flush=True)

    def check(name, held):
        checks[name] = bool(held)
        note(f"check {name}: {bool(held)}")

    def guest(word, timeout=600):
        return v.run(f"python3 -I /run/mg2/memory-question-guest.py {word} 2>&1", timeout=timeout)

    def until(is_so, seconds, what):
        """The first state of which IS_SO holds, or the last one, and whether it held."""
        end = time.time() + seconds
        while True:
            try:
                s = json.loads(guest("state", timeout=90)[1].replace("\r", "").strip().splitlines()[-1])
                held = bool(is_so(s))
            except (vmtest.NotRead, ValueError, IndexError, KeyError):
                s, held = {}, False
            if held or time.time() > end:
                note(f"{what}: {'yes' if held else 'NO'}\n    {json.dumps(s)}")
                return s, held
            time.sleep(0.5)

    def press_on(target, key):
        """Tab until the keyboard is on TARGET, then KEY."""
        for _ in range(8):
            s, on = until(lambda s: s["focus"] == target, 3, f"the keyboard is on {target}")
            if on:
                keys(qsock, *strokes([key]))
                return True
            keys(qsock, *strokes(["tab"]))
        return False

    def of(s, app):
        """Whether that app's unit is frozen; None where it has no process."""
        return next((frozen for path, frozen in s["units"].items() if path.endswith(f"app-com.rougeos.{app}@1.service")), None)

    qsock = os.path.join(tempfile.mkdtemp(prefix="mg2-"), "qmp")
    v = vm(overlay("MG2"), "MG2", memory=4096,
           extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci", "-device", "usb-kbd",
                       "-qmp", f"unix:{qsock},server=on,wait=off"])
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/mg2 && chmod 755 /run/mg2", check=True)
        for name in ("memory-question-guest.py", "first-question-guest.py", "guest_lib.py"):
            push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), name), f"/run/mg2/{name}")
        v.run("chmod 644 /run/mg2/*", check=True)
        rc, out = guest("sign-in")
        note(out[-600:])
        check("signed-in", rc == 0)
        check("desktop-ready", until(lambda s: s["surface"], 120, "the question's surface is made")[1])
        guest("load")
        s, came = until(lambda s: s["question"] and {"app com.rougeos.Hog", "app com.rougeos.Window", "app com.rougeos.Idle",
                                                     "app com.rougeos.Settings"} <= set(s["rows"]), 120, "the question lists the four apps")
        check("asked", came)
        check("person-with-no-desktop-not-paused", came and s.get("nobody") is False)
        screendump(qsock, "MG2-question")
        # Files runs with no window.
        others = [path for path, frozen in s.get("units", {}).items()
                  if frozen and not any(n in path for n in ("com.rougeos.Window", "com.rougeos.Idle", "com.rougeos.Hog", "com.rougeos.Settings",
                                                                  "com.rougeos.Files"))]
        check("nothing-of-the-desktop-paused", came and not others)
        note(f"paused beside the apps: {others}")
        # A row that is no app's is a service of the desktop's, which nobody can judge.
        check("only-apps-are-offered", came and all(r.startswith("app ") for r in s["rows"]))
        # A press that began within half a second of the question does nothing.
        time.sleep(1.5)
        pressed = came and press_on("memory-end-app com.rougeos.Hog", "spc")
        s, ended = until(lambda s: of(s, "Hog") is None, 30, "the chosen app is ended")
        check("chosen-app-ended", pressed and ended)
        # An app of ours, ended while it is paused (T1622).
        def ours(s):
            return next((frozen for path, frozen in s["units"].items() if path.endswith("/app-com.rougeos.Settings.service")), None)

        was_paused = came and ours(s) is True
        pressed = came and press_on("memory-end-app com.rougeos.Settings", "spc")
        s, ended = until(lambda s: ours(s) is None, 30, "the app of ours is ended")
        check("app-of-ours-ended-while-paused", was_paused and pressed and ended)
        time.sleep(3)
        s, waits = until(lambda s: s["question"] and of(s, "Window") is True and of(s, "Idle") is True, 20, "the others wait for an answer")
        check("others-wait", waits)
        pressed = press_on("memory-question-confirm", "ret")
        s, on = until(lambda s: not s["question"] and of(s, "Window") is False and of(s, "Idle") is False and s["windows"] >= 1,
                      30, "the others go on")
        check("others-go-on", pressed and on)
        time.sleep(5)
        windows = s.get("windows", 0)
        rc, out = guest("open-ours", timeout=120)
        s, again = until(lambda s: ours(s) is False and s["windows"] > windows, 60, "the app of ours is open again")
        note(f"asked to open it: {rc} {out[-300:]}")
        check("ended-app-of-ours-opens-again", ended and rc == 0 and again)
        check("window-kept", until(lambda s: of(s, "Window") is False and s["windows"] >= 1, 5, "the window is still there")[1])
        screendump(qsock, "MG2-after")
        v.poweroff()
    except (vmtest.Timeout, vmtest.NotRead, RuntimeError, OSError, KeyError) as e:
        note(f"the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran-to-its-end"] = False
    v.stop()
    record("MG2", title, crit, bool(checks) and all(checks.values()), f"checks: {json.dumps(checks)}\n" + "\n".join(ev))


NODE_VERSION = "v26.15.0"   # rouge/nodejs.bst
NODE_CHECKS = ("esm", "sqlite", "crypto", "zlib", "fs", "child_process", "intl", "addon", "worker_threads", "net")
# The framework's launcher's refusals (T257): rouge-test-node's case, and what its one line says.
LAUNCHER_REFUSALS = {"not_start": "only 'start", "no_app": "is required", "app_outside": "not under",
                     "app_below": "not a folder directly under", "app_dotdot": "not under",
                     "bundle_absolute": "without '..'", "bundle_dotdot": "without '..'"}


def check_attach(v):
    """AT1, in N1's machine: only a parent may attach to a running program
    (files/hardening/60-rouge-ptrace.conf), tried as a user that is not root."""
    title = "Only a parent may attach to a running program"
    if A.kernel != "rouge":
        record("AT1", title, "Not judged on freedesktop-sdk's kernel, which is built without Yama", "recorded", A.kernel)
        return
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "attach-guest.py"), "/run/attach-guest.py")
    _, sysctl = v.run("echo scope=$(cat /proc/sys/kernel/yama/ptrace_scope); "
                      "echo \"set_by=$(grep -l '^kernel.yama.ptrace_scope' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"")
    _, out = v.run("setpriv --reuid=65534 --regid=65534 --clear-groups python3 -I /run/attach-guest.py", timeout=90)
    s, k = kv(sysctl), kv(out)
    ok = (s.get("scope") == "1" and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-ptrace.conf"]
          and k.get("uid") == "65534" and k.get("other") == "EPERM" and k.get("parent") == "ok" and k.get("traced") == "ok")
    record("AT1", title,
           "kernel.yama.ptrace_scope reads 1, set by our file under /usr/lib/sysctl.d alone; as a user that is not root, a "
           "program attaching to another running program of the same user, not its child, is refused (EPERM); that "
           "program's parent attaches to it; a program started under a tracer stops for it and runs to its end",
           ok, f"{sysctl}\n{out}")


def check_kernel_reach(v):
    """KR1, in N1's machine: a program without rights reads nothing of the
    kernel's log and loads no module by opening a socket (files/hardening,
    task T513); root and an administrator go on reading the log."""
    title = "A program without rights reads no kernel log and loads no unused module by a socket"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "kernel-reach-guest.py"), "/run/kernel-reach-guest.py")
    _, root = v.run("echo restrict=$(cat /proc/sys/kernel/dmesg_restrict); "
                    "echo \"set_by=$(grep -l '^kernel.dmesg_restrict' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"; "
                    "echo root_dmesg=$(dmesg | wc -l); "
                    "echo admin_journal=$(setpriv --reuid=65534 --regid=65534 --groups=wheel journalctl -k -b -q --no-pager | wc -l); "
                    "echo other_journal=$(setpriv --reuid=65534 --regid=65534 --clear-groups journalctl -k -b -q --no-pager 2>/dev/null | wc -l)")
    _, out = v.run("setpriv --reuid=65534 --regid=65534 --clear-groups python3 -I /run/kernel-reach-guest.py", timeout=120)
    s, k = kv(root), kv(out)
    count = lambda t: int(s.get(t) or 0)
    ok = (s.get("restrict") == "1" and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-kernel-log.conf"]
          and count("root_dmesg") > 0 and count("admin_journal") > 0 and s.get("other_journal") == "0"
          and k.get("uid") == "65534" and k.get("dmesg", "0") != "0" and k.get("kmsg") == "EPERM"
          and k.get("control") == "ok" and k.get("loaded") == ""
          # What this kernel does have modules for must include these, or the line above says little.
          and not {"qrtr", "rfcomm", "scsi_transport_iscsi", "nbd", "algif_aead"} & set(k.get("no_module", "").split()))
    record("KR1", title,
           "kernel.dmesg_restrict reads 1, set by our file under /usr/lib/sysctl.d alone; as a user that is not root, "
           "dmesg fails and /dev/kmsg does not open (EPERM); root's dmesg and a member of wheel's `journalctl -k` show "
           "the kernel's lines, another user's journalctl none; asking for a kind left on (WireGuard) still loads its "
           "module, and none for CAN, Bluetooth's protocols, NFC, QRTR, the netlink families of iSCSI, crypto, IPVS, "
           "NBD and NFC, or AF_ALG's authenticated ciphers and random numbers",
           ok, f"{root}\n{out}")


def check_kernel_stays(v):
    """KX1, in N1's machine: the running kernel is not replaced by another
    (files/hardening/60-rouge-kernel-stays.conf, task T1673), and root cannot
    allow it again."""
    _, out = v.run("f=/proc/sys/kernel/kexec_load_disabled; echo off=$(cat $f); echo 0 2>/dev/null > $f && echo undone=yes || echo undone=no; "
                   "echo then=$(cat $f); "
                   "echo \"set_by=$(grep -l '^kernel.kexec_load_disabled' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"")
    s = kv(out)
    record("KX1", "The running kernel is not replaced by another",
           "kernel.kexec_load_disabled reads 1, set by our file under /usr/lib/sysctl.d alone; root writing 0 is refused, and it still reads 1",
           s.get("off") == "1" and s.get("undone") == "no" and s.get("then") == "1"
           and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-kernel-stays.conf"], out)


def check_device_memory(v):
    """DM1, in N1's machine, which has an emulated IOMMU: every device reaches
    only the memory its driver gave it (files/bootc/75-rouge-device-memory.toml,
    task T1673). A kind that says "identity" would reach all of it."""
    _, out = v.run("echo word=$(grep -c -w 'intel_iommu=on' /proc/cmdline); echo guards=$(ls /sys/class/iommu | wc -l); "
                   "echo groups=$(ls /sys/kernel/iommu_groups | wc -l); "
                   "echo kinds=$(cat /sys/kernel/iommu_groups/*/type | sort -u | tr '\\n' ',')")
    s = kv(out)
    kinds = {k for k in s.get("kinds", "").split(",") if k}
    record("DM1", "Every device reaches only the memory its driver gave it",
           "in a machine with an IOMMU, the signed command line switches it on, the kernel finds it and puts the devices in groups, and every group's "
           "kind is DMA or DMA-FQ, none identity",
           s.get("word") == "1" and int(s.get("guards") or 0) >= 1 and int(s.get("groups") or 0) >= 1 and bool(kinds) and kinds <= {"DMA", "DMA-FQ"}, out)


def t_node():
    """N1 (task T231): Node in the TEST image, built from source
    (rouge/nodejs.bst), runs what the desktop's shell and apps use; and
    what the Noto fonts added beside it give fontconfig (recorded)."""
    crit = (f"`node --version` is {NODE_VERSION}; a trivial script prints its result; check.mjs, an ES module run as "
            "nobody, reports ok for " + ", ".join(NODE_CHECKS) + " (node:sqlite, node:crypto, node:zlib with Brotli and "
            "zstd, node:fs, node:child_process, Intl in French, Japanese and Polish, a native module built against the "
            "element's headers loaded through createRequire, node:worker_threads, node:net) and finishes; no npm, npx "
            "or corepack and no Node headers in the image. The framework's native module "
            "(/usr/lib/rouge/kit/kit_node_host.node, kit/node-host.bst, T257) is there and `node` loads it, with at "
            "least one export. Its launcher (/usr/bin/kit-react, kit/launcher.bst, T257), run as the session's user: a "
            "command other than start, no --app, an --app outside /usr/lib/rouge/apps, below a folder of it or out of "
            "it through '..', and a --bundle outside the app's folder (decided on its resolved path) or holding '..' each exit 2 with one line saying why; a "
            "start of the menu bar with no display exits 69 with its one line; and the same with "
            "NODE_OPTIONS and LD_PRELOAD set by the caller exits 69 the same way, neither reaching node. The fonts are "
            "recorded, not judged")
    d = overlay("N1")
    ev, ok = [], True
    # With an emulated IOMMU, for DM1.
    with vm(d, "N1", extra_args=["-device", "intel-iommu"]) as v:
        v.login(300)
        _, out = v.run("/usr/libexec/rouge-test/node/rouge-test-node", timeout=180)
        k = kv(out)
        checks = {c: k.get(c) for c in NODE_CHECKS}
        n_ok = (k.get("node_version") == NODE_VERSION
                and k.get("trivial") == "2,4,6"
                and all(r == "ok" for r in checks.values())
                and k.get("done") == "yes" and k.get("check_exit") == "0"
                and k.get("headers_in_image") == "no" and not k.get("npm_in_image", "").strip())
        # T257: the framework's native module, loaded by node.
        kit_ok = k.get("kit_module") == "present" and (k.get("kit_module_exports") or "").isdigit() \
            and int(k.get("kit_module_exports")) > 0
        n_ok = n_ok and kit_ok
        # T257: the framework's launcher, as the session's user: each refusal exits 2 with its
        # one line; the start with no display exits 69 with its one line; and with NODE_OPTIONS
        # and LD_PRELOAD set by the caller (to files that do not exist), still 69 and only the
        # launcher's own shell's ld.so line beside it (node given either would show it).
        def launched(name):
            code, _, err = (k.get("launcher_" + name) or "").partition("|")
            return code, [line for line in err.split(" | ") if line.strip()]
        launcher_ok = k.get("launcher") == "present"
        for name, reason in LAUNCHER_REFUSALS.items():
            code, lines = launched(name)
            launcher_ok &= code == "2" and len(lines) == 1 and lines[0].startswith("kit-react: ") and reason in lines[0]
        code, lines = launched("no_display")
        launcher_ok &= code == "69" and len(lines) == 1 and lines[0].startswith("kit: no shell surface: ")
        code, lines = launched("env_cleared")
        preload = [line for line in lines if "LD_PRELOAD" in line]
        rest = [line for line in lines if "LD_PRELOAD" not in line]
        launcher_ok &= code == "69" and len(preload) == 1 and len(rest) == 1 and rest[0].startswith("kit: no shell surface: ")
        n_ok = n_ok and launcher_ok
        ok &= n_ok
        ev.append(f"-- node ({'ok' if n_ok else 'NOT OK'}): " + ", ".join(f"{c} {r}" for c, r in checks.items()) + f"\n{out}")
        _, fonts = v.run("echo fc_list=$(fc-list | wc -l); echo fc_list_noto=$(fc-list | grep -ci noto); "
                         "echo \"sans=$(fc-match sans)\"; echo \"serif=$(fc-match serif)\"; "
                         "echo \"ja=$(fc-match sans:lang=ja)\"; echo \"zh=$(fc-match sans:lang=zh-cn)\"; "
                         "echo \"ko=$(fc-match sans:lang=ko)\"; echo \"ar=$(fc-match sans:lang=ar)\"; "
                         "echo \"he=$(fc-match sans:lang=he)\"; echo \"emoji=$(fc-match emoji)\"; "
                         "echo \"emoji_char=$(fc-match ':charset=1f600')\"; du -sh /usr/share/fonts/* 2>/dev/null", timeout=120)
        ev.append(f"-- fonts (recorded)\n{fonts}")
        check_attach(v)
        check_kernel_reach(v)
        check_kernel_stays(v)
        check_device_memory(v)
        v.poweroff()
    record("N1", "Node from source runs ES modules, SQLite, crypto, compression, Intl, workers, sockets and a native module; the framework's launcher refuses what it must",
           crit, ok, "\n".join(ev))


def t_delivery():
    """DL1 to DL5 (tasks T245, T701 and T1240; decisions D402 and D406; os/docs/app-delivery.md):
    an app of ours, built with the framework as one shared Flatpak extension
    (os/elements/delivery/), from a signed repository whose key is in the
    image's folder of trusted keys only. The machine's side is
    os/tests/app-delivery-guest.py, on the same disk as the
    repository; the keys are TEST keys it makes in the machine."""
    import random
    # With the stock Platform from Flathub in place of the stand-in (a download).
    stock = getattr(A, "stock_platform", False)
    crits = {
        "DL1": ("An app of ours on the shared framework installs and starts in a user's session, its key in the image only",
                "The image's folder of trusted keys and its folder of sources are empty but for their README; both stood in "
                "for in the machine, the user's sign-in adds our source with gpg-verify and gpg-verify-summary on, its "
                "address, and no key file in the account, and Flathub as before; the source's list says which steps of its "
                "interface the framework serves, and that each app on it needs one of them (T1183); `flatpak install --user` of the TEST app "
                "takes the app, the framework's extension and a stand-in platform from it, at the published commit; the "
                "exported desktop entry's command, run as a service of the user's manager, opens one window of the app on "
                "the compositor. From inside the app, the framework's picture helper is at the path the framework starts it "
                "from, and started as it does (flatpak-spawn, a sandbox for the one file, no network) gives the pixels of a "
                "JPEG and a PNG; started without that sandbox it refuses (T1017). The framework's own call for each, from inside the app, "
                "gives the file's size and then its pixels, within 5 and 10 s; both times are recorded (T1016). The app's own appHelper() names the compiled program its package "
                "holds, which reads the source's catalogue and lists the TEST app, and refuses it cut short (T2068). Started to show the "
                "framework's terminal control, the app takes what the keyboard types to a real program in its sandbox, and the "
                "program's answer, escape codes that fill the screen red, is what the screen then shows (T2811). Its command started "
                "again while it is open ends with 0, and there is still one window of it (T661). The image's Flatpak fetches the "
                "source's catalogue and finds in it the TEST app's name, summary, description, release and both icons (T669)"),
        "DL2": ("Updates follow the image's keys: a new key is taken, a withdrawn one refused, an older build can be published again",
                "An update signed with key B alone is taken while A and B are trusted; with A withdrawn, one signed with A "
                "alone is refused, also under a list of contents signed with B; the same version signed with both is taken; "
                "version 1 published again (a rollback) is taken and gives version 1's files; the same build published again is "
                "the same commit; os/tools/app-publish refuses a metainfo with another app's id (T669), a "
                "second publication at the same time, a single signature, and a list of contents that carries a key or another "
                "address"),
        "DL3": ("Our source is never left unchecked in an account",
                "Each of seven faults (a check off, both off or unset, another address, another key named, a key file in the "
                "account) is put right by the sign-in's unit; a source the user disabled stays disabled; the script killed at "
                "24 moments of its run leaves the source absent or checked, never unchecked; a .flatpakrepo with no key is "
                "not added; the only key files in the account are Flathub's and Flatport's"),
        "DL4": ("An app of ours that needs no folder does not get the person's, and reads the one file it is given",
                "The image links an override of its own for the TEST app (os/files/flatpak/no-folders.list): from inside it, "
                "~/files is not there and nothing can be written to it, and its seven folders in ~/apps/<id> (data, config, "
                ".local/state, sandbox, cache, tmp, reserved: T756, T2062) are each a mount of its own, where its variables lead, and take a "
                "file that is then in ~/apps/<id>; an ordinary app made in the machine, which asks for no permission, has the "
                "same seven and still reads and writes ~/files. Files, given a program that crashes before it has the app's name, "
                "answers a launch of it within 10 s with an error whose message is its id (DidNotStart's), and starts again once it has its own program "
                "(T714). The TEST app, open, refuses as not a copy of it a launch from the ordinary app's sandbox, which the bus "
                "proxy lets through (T661). A text file given to the TEST app "
                "with `gio launch` of its exported entry starts it with a path of the document portal; the app reads that "
                "file, and its neighbour is not there beside the document nor by its own path. Recorded: whether it can write "
                "to the document"),
        "DL5": ("An app of the image and a trial of the same app in the account keep apart, and share the person's folder",
                "Files packaged by the framework's own command under the id org.example.FilesTrial, from a repository that "
                "only this test publishes, is installed beside the image's Files; from its sandbox it reads a marker in the "
                "person's folder. Then a window of the image's is opened, one of the trial's, each closed by a press on its "
                "close button, both apps ended, and one of each opened again: after each step only that app's saved windows "
                "have changed, by that one, in a file of its own in ~/apps/<id>/data, with a key of its own "
                "(os/tests/app-data-apart.py, which reads both and prints counts only). Each app's window shows the "
                "person's folder: its picture changes when the marker there is renamed"),
    }
    if stock:
        crits["DL1"] = (crits["DL1"][0], crits["DL1"][1].replace("a stand-in platform from it", "the stock Platform from Flathub")
                        + ". On that Platform also os/tests/stock-platform.py's checks: the libraries, the framework's call with a "
                        "JPEG, a PNG, an AVIF, a broken file and no sandbox, and a probe in each decoder's place")
        crits["DL5"] = (crits["DL5"][0], crits["DL5"][1] + ". The trial opens with a picture in the person's folder, and the framework's call reads it from its sandbox (T1017)")
    user, pw = "dl", f"dl-{random.getrandbits(32):08x}"
    qsock = os.path.join(tempfile.mkdtemp(prefix="dl-"), "qmp.sock")
    # Written to by the test, for the room: QEMU throws the changes away.
    v = vm(overlay("DL1"), "DL1", extra_args=["-drive", f"file={A.app_repo_disk},format=raw,if=virtio,snapshot=on",
                       "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci",
                       "-device", "usb-tablet", "-device", "usb-kbd", "-qmp", f"unix:{qsock},server=on,wait=off"])
    guest = "python3 -I /run/apprepo/app-delivery-guest.py"
    done, place = set(), {}

    def phase(cmd, timeout):
        """One phase in the machine: its checks and what it printed."""
        t0 = time.time()
        v.run(f"{guest} {cmd} > /run/dl.out 2>&1", timeout=timeout)
        _, out = v.run("tail -n 1 /run/dl.out | fold -w 2000", timeout=60)
        try:
            r = json.loads("".join(out.splitlines()))
        except ValueError:
            _, out = v.run("tail -c 3000 /run/dl.out")
            r = {"checks": {f"{cmd.split()[0]} answered": False}, "evidence": out}
        place["close"] = r.get("close")
        place["window"] = r.get("window")
        return r["checks"], f"{r['evidence']}\n({cmd.split()[0]}, from outside: {time.time() - t0:.0f} s)"

    def judge(tid, checks, ev):
        done.add(tid)
        record(tid, *crits[tid], bool(checks) and all(checks.values()),
               "\n".join(f"{'ok' if ok else 'NOT OK'}: {n}" for n, ok in checks.items()) + "\n" + ev)

    def red(rect):
        """How much of the window's place on the screen is red, from 0 to 1."""
        w, _, px = screendump(qsock, "DL1-terminal")
        x0, y0, wide, high = rect
        n = 0
        for y in range(y0, y0 + high):
            row = px[(y * w + x0) * 3:(y * w + x0 + wide) * 3]
            n += sum(r > 120 and r > 2 * g and r > 2 * b for r, g, b in zip(row[::3], row[1::3], row[2::3]))
        return n / (wide * high)

    def terminal():
        """The terminal control of the installed app (T2811): open, typed into from the machine's keyboard, read."""
        checks, ev = phase(f"terminal {user} open", 300)
        rect = place["window"]
        if not rect:
            return checks, ev
        time.sleep(2)
        before = red(rect)
        press(qsock, rect[0] + rect[2] // 2, rect[1] + rect[3] // 2)
        keys(qsock, *strokes(["r", "o", "u", "g", "e", "ret"]))
        end, after = time.time() + 20, 0
        while after < 0.5 and time.time() < end:
            time.sleep(1)
            after = red(rect)
        checks["the program's answer changes the screen"] = before < 0.05 and after >= 0.5
        c, e = phase(f"terminal {user} read", 120)
        return {**checks, **c}, f"{ev}\nred part of the window: {before:.2f} before the keys, {after:.2f} after\n{e}"

    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/apprepo && mount LABEL=apprepo /run/apprepo", check=True)
        checks, ev = phase("setup /run/apprepo/repo /run/apprepo/app-publish" + (" --stock-platform" if stock else ""), 600)
        # The stock Platform and its graphics drivers are about 1.3 GB.
        for title, cmd in (("the user is made", f"NEWPASSWORD='{pw}' rouge-accounts create {user} --size {'8G' if stock else '2G'}"),
                           ("and signed in", f"PASSWORD='{pw}' rouge-accounts signin {user}"),
                           ("and has a session", f"rouge-session start {user}")):
            rc, _ = v.run(f"{cmd} > /run/dl.cmd 2>&1", timeout=300)
            checks[title] = rc == 0
            if rc:
                ev += f"\n--- {title}: rc {rc}\n" + v.run("tail -5 /run/dl.cmd")[1]
        c, e = phase(f"install {user}", 3600 if stock else 900)
        with contextlib.suppress(Exception):
            screendump(qsock, "DL1-window")
        t, et = terminal()
        judge("DL1", {**checks, **c, **{f"terminal: {n}": ok for n, ok in t.items()}}, ev + "\n" + e + "\n=== the terminal\n" + et)
        judge("DL2", *phase(f"update {user}", 900))
        judge("DL3", *phase(f"repair {user}", 900))
        judge("DL4", *phase(f"folder {user}", 600))
        checks, ev, buttons = {}, "", {}
        for step in ("baseline", "image", "trial", "close-image", "close-trial", "reopen-trial", "reopen-image"):
            app = step.rsplit("-", 1)[-1]
            if step.startswith("close"):
                press(qsock, *buttons[app])
            c, e = phase(f"beside {user} {step}", 300)
            checks.update(c)
            ev += f"\n=== {step}\n{e}"
            # What a later step stands on.
            if not all(c.values()):
                break
            if not step.startswith("close"):
                buttons[app] = place["close"]
        with contextlib.suppress(Exception):
            screendump(qsock, "DL5-windows")
        if stock:
            c, e = phase(f"trial {user}", 600)
            checks.update(c)
            ev += f"\n=== the trial and a picture\n{e}"
        judge("DL5", checks, ev)
        v.poweroff()
    finally:
        with contextlib.suppress(Exception):
            v.stop()
        for tid in crits:
            if tid not in done:
                record(tid, *crits[tid], False, "not reached")


def t_web_delivery():
    """DL6 to DL8 (task T1662) and DL10 (task T2378; os/docs/web-engine-delivery.md): the web engine as an extension of its own, from
    the same signed source as t_delivery's. The machine's side is os/tests/web-delivery-guest.py, on the disk
    with both repositories. The engine's files are not our build: for tests only."""
    import random
    crits = {
        "DL6": ("An app with a web view brings the web engine as an extension of its own, and no other app does",
                "Publishing the engine is refused without the flag for tests, as it holds a ready-made Chromium, and an "
                "app with a web view is refused when no repository holds its engine; published with the flag. Installing "
                "the TEST app without a web view brings no engine; installing the one with a web view brings it, in the "
                "branch of the interface's number, and from inside that app the engine's program is where the framework "
                "looks, with the lock file that keeps an open app its old files"),
        "DL7": ("The page is drawn by the engine out of the extension, and a page that crashes leaves the app",
                "The TEST app with a web view, opened in a person's session, says its page's title and first picture, and "
                "the screen shows the page's colour; the engine and the page's process run from /app/lib/web-engine. The "
                "page's process is then killed with SIGSEGV: the app and its window stay, and the view puts its "
                "notice over the page's last picture"),
        "DL8": ("A newer engine arrives under an open app, which keeps its old files until it is closed",
                "With the app open, another engine of the same branch (another program file) is published and installed: "
                "no app is replaced; the open app still reads the old program and library and finds .updated beside them; "
                "the next start reads the new program and draws the page; after the next operation nothing waits to be "
                "removed. Recorded: the disk that each of two accounts takes"),
        "DL10": ("The apps service updates the web engine by itself",
                 "A newer engine is published in the source and no command of Flatpak's asks for it. With the app open "
                 "and somebody at the computer the service's own round puts it off (D540); once nobody is there the service "
                 "fetches it, the app still open with its old files; no app is replaced, and the next start has the new engine"),
    }
    user, other, pw = "dl", "dl2", f"dl-{random.getrandbits(32):08x}"
    qsock = os.path.join(tempfile.mkdtemp(prefix="dl-"), "qmp.sock")
    # Written to by the test, for the room: QEMU throws the changes away.
    v = vm(overlay("DL6"), "DL6", extra_args=["-drive", f"file={A.app_repo_disk},format=raw,if=virtio,snapshot=on",
                       "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci",
                       "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"])
    guest = "python3 -I /run/apprepo/web-delivery-guest.py"
    done = set()

    def phase(cmd, timeout):
        v.run(f"{guest} {cmd} > /run/dl.out 2>&1", timeout=timeout)
        _, out = v.run("tail -n 1 /run/dl.out | fold -w 2000", timeout=60)
        try:
            r = json.loads("".join(out.splitlines()))
        except ValueError:
            _, out = v.run("tail -c 3000 /run/dl.out")
            r = {"checks": {f"{cmd.split()[0]} answered": False}, "evidence": out}
        return r["checks"], r["evidence"]

    def judge(tid, checks, ev):
        done.add(tid)
        record(tid, *crits[tid], bool(checks) and all(checks.values()),
               "\n".join(f"{'ok' if ok else 'NOT OK'}: {n}" for n, ok in checks.items()) + "\n" + ev)

    def of_the_page(name):
        """The screen's pixels, and which of them have the page's colour, rgb(200,60,40)."""
        _, _, rgb = screendump(qsock, name)
        at = [i for i in range(0, len(rgb), 3) if abs(rgb[i] - 200) < 8 and abs(rgb[i + 1] - 60) < 8 and abs(rgb[i + 2] - 40) < 8]
        return rgb, at

    def person(name):
        checks, ev = {}, ""
        for title, cmd in ((f"the user {name} is made", f"NEWPASSWORD='{pw}' rouge-accounts create {name} --size 4G"),
                           ("and signed in", f"PASSWORD='{pw}' rouge-accounts signin {name}"),
                           ("and has a session", f"rouge-session start {name}")):
            rc, _ = v.run(f"{cmd} > /run/dl.cmd 2>&1", timeout=300)
            checks[title] = rc == 0
            if rc:
                ev += f"\n--- {title}: rc {rc}\n" + v.run("tail -5 /run/dl.cmd")[1]
        return checks, ev

    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/apprepo && mount LABEL=apprepo /run/apprepo", check=True)
        checks, ev = phase("setup /run/apprepo/repo /run/apprepo/app-publish", 900)
        c, e = person(user)
        checks.update(c)
        c, e2 = phase(f"install {user}", 1800)
        judge("DL6", {**checks, **c}, ev + e + "\n" + e2)

        checks, ev = phase(f"draws {user}", 600)
        _, page = of_the_page("DL7-page")
        drawn = len(page)
        checks["the screen shows the page's colour"] = drawn > 50000
        c, e = phase(f"crash {user}", 600)
        rgb, at = of_the_page("DL7-stopped")
        stopped = len(at)
        # The notice is a thin veil over the page's last picture: where the page was, the screen is
        # still reddened by it. Without the window it is the desktop's own colour there.
        reddened = sum(1 for i in page if rgb[i] - rgb[i + 1] >= 10 and rgb[i] - rgb[i + 2] >= 10)
        checks.update(c)
        checks["and the view says something over the page's last picture"] = stopped < drawn - 500 and reddened > drawn // 2
        judge("DL7", checks, f"{ev}\n{e}\npixels of the page's colour: {drawn} drawn, {stopped} after the crash, {reddened} of the drawn ones still reddened")

        checks, ev = {}, ""
        for step in ("replace", "after"):
            c, e = phase(f"{step} {user}", 1800)
            checks.update(c)
            ev += f"\n=== {step}\n{e}"
        # Last, the first person's session ended (one is at the screen at a time): a second account, with an
        # engine of its own.
        checks["the first person's session ends"] = v.run(f"rouge-session stop {user} > /run/dl.cmd 2>&1", timeout=300)[0] == 0
        c, e = person(other)
        checks.update(c)
        c2, e2 = phase(f"install {other}", 1800)
        checks.update(c2)
        ev += f"\n=== a second account\n{e}\n{e2}\n" + phase(f"sizes {user} {other}", 600)[1]
        judge("DL8", checks, ev)
        # The first person again, for the service of theirs.
        c, e = {}, ""
        for title, cmd in (("the second person's session ends", f"rouge-session stop {other}"),
                           ("and the first is signed in", f"PASSWORD='{pw}' rouge-accounts signin {user}"),
                           ("with a session", f"rouge-session start {user}")):
            c[title] = v.run(f"{cmd} > /run/dl.cmd 2>&1", timeout=300)[0] == 0
            if not c[title]:
                e += f"\n--- {title}\n" + v.run("tail -5 /run/dl.cmd")[1]
        c2, e2 = phase(f"itself {user}", 1800)
        judge("DL10", {**c, **c2}, e + "\n" + e2)
        v.poweroff()
    finally:
        with contextlib.suppress(Exception):
            v.stop()
        for tid in crits:
            if tid not in done:
                record(tid, *crits[tid], False, "not reached")


# F1 (task T373): the image's font preferences (rouge/fonts.bst,
# os/files/fonts/52-rouge-fonts.conf), read through fc-match in the booted
# TEST image. Each case is a pattern and the family the file means it to
# give. A Han or script case carries one of its characters (U+76F4 直, and
# the first letter of each script), as a program drawing that text asks; a
# family alone would be answered with Noto Sans, the first of the list.
F1_HAN = {"ja": "JP", "ko": "KR", "zh-cn": "SC", "zh-tw": "TC", "zh-hk": "HK", "zh": "SC",
          "zh-Hant-HK": "HK", "zh-Hans": "SC"}
F1_HAN_FAMILY = {"": "Noto Sans CJK {}", "sans-serif": "Noto Sans CJK {}",
                 "serif": "Noto Serif CJK {}", "monospace": "Noto Sans Mono CJK {}"}
F1_SCRIPTS = {"ar": ("627", "Noto Sans Arabic", "Noto Naskh Arabic"),
              "he": ("5d0", "Noto Sans Hebrew", "Noto Serif Hebrew"),
              "th": ("e01", "Noto Sans Thai", "Noto Serif Thai"),
              "hi": ("915", "Noto Sans Devanagari", "Noto Serif Devanagari")}
# Asked and recorded, not judged: Han with no language at all (the file's
# floor, Simplified Chinese, does not reach a pattern with no family, where
# fontconfig's own 65-nonlatin.conf puts the Korean variant first; T251),
# and an emoji with no family.
F1_RECORDED = [":charset=76f4", ":charset=1f600"]
# The sans families with a SemiBold file of their own (rouge/noto-semibold.bst, T374).
F1_SEMIBOLD = 51
F1_CONF = "/etc/fonts/conf.d/52-rouge-fonts.conf"
F1_FILE = "/usr/share/fontconfig/conf.avail/52-rouge-fonts.conf"


def f1_cases(families):
    """(pattern, the family it must give)."""
    ui = next((f for f in ("Inter", "Inter Variable") if f in families), "Noto Sans")
    # The code font (D492) where the image has it; what it lacks is Noto Sans
    # Mono's, and what that lacks too DejaVu Sans Mono's.
    code = "CommitMonoV143" if "CommitMonoV143" in families else "Noto Sans Mono"
    cases = [("sans-serif", "Noto Sans"), ("serif", "Noto Serif"), ("monospace", code), ("Commit Mono", code),
             ("monospace:charset=436", "Noto Sans Mono"), ("monospace:charset=276f", "DejaVu Sans Mono"),
             # A bare hyphen starts a size in a pattern: `system-ui` asks for
             # the family "system", and any fallback answers (T341).
             ("system\\-ui", ui), ("emoji", "Noto Color Emoji")]
    # The interface font, by both its names (D232): Inter, then our files for
    # Thai and Korean, then Noto in the text's Han variant.
    for name in ("system\\-ui", "Rouge System"):
        cases += [(f"{name}:lang=th:charset=e01", "Rouge System Thai"), (f"{name}:lang=ko:charset=d55c", "Rouge System Korean"),
                  (f"{name}:lang=ja:charset=76f4", "Noto Sans CJK JP"), (f"{name}:lang=zh-cn:charset=76f4", "Noto Sans CJK SC")]
    for lang, v in F1_HAN.items():
        for fam, name in F1_HAN_FAMILY.items():
            if lang.startswith("zh-H") and fam != "sans-serif":
                continue  # the BCP 47 spellings: one generic each is enough
            cases.append((f"{fam}:lang={lang}:charset=76f4", name.format(v)))
    for lang, (ch, sans, serif) in F1_SCRIPTS.items():
        cases += [(f":lang={lang}:charset={ch}", sans), (f"sans-serif:lang={lang}:charset={ch}", sans),
                  (f"serif:lang={lang}:charset={ch}", serif)]
    return cases


def t_fonts():
    """F1 (task T373): the image's font preferences give each generic family,
    each script and each Han variant by language the family the file means;
    the file is read without a word from fontconfig; the font caches the
    image carries are valid, so that no program builds its own; and a cache
    made under an older image, with other fonts, hides none of this image's
    and names none that is gone (T1147)."""
    crit = ("fc-match gives Noto Sans, Noto Serif, Commit Mono (if fontconfig has it) or Noto Sans Mono, and Noto Color "
            "Emoji for sans-serif, serif, monospace and emoji, Noto Sans Mono and DejaVu Sans Mono in turn for what the "
            "code font lacks, and Inter (if fontconfig has it) or Noto Sans for system-ui; a Thai letter, a Korean "
            "one and a Han one in Japanese and in Chinese give Rouge System Thai, Rouge System Korean and the Noto CJK "
            "variant by system-ui and by Rouge System, and a program that is not ours (pango-view) draws Latin, Thai "
            "and Korean in system-ui with the desktop's own files, by their sha256; the file fc-match gives for emoji "
            "is our emoji font, at version 3.054 and with the sha256 its element checks (T131); for a Han character with "
            "the language ja, ko, zh-cn, zh-tw, zh-hk, bare zh (and zh-Hant-HK, zh-Hans), with no family, sans-serif, "
            "serif or monospace, the Noto CJK variant of that language (Simplified for bare zh); for an Arabic, Hebrew, "
            "Thai or Devanagari letter with its language, Noto Sans <script> with no family or sans-serif and the "
            "file's serif (Noto Naskh Arabic, Noto Serif Hebrew, Thai, Devanagari) with serif. "
            f"{F1_CONF} leads to {F1_FILE} and fc-conflist lists it as read; no fontconfig call writes anything on "
            "stderr; a first fontconfig call with an empty cache folder writes no cache (every cache in the image is "
            "valid), and the image has caches under one version's name only (T1169); with an "
            "old cache, made under an older image with other fonts, a person's fontconfig and a "
            "sandboxed app's give every font of this image and none that is gone; "
            "one font has every character of a text in each language of the first release (D262), Traditional Chinese "
            "and Japanese, for sans-serif, serif and monospace, with the language's own Han shapes, and the C library "
            "has each language's regions (T172); "
            "at weight 600 fc-match gives each of the sans families' own SemiBold files (T374); "
            "no line of this boot's journal names fontconfig. A family the file names that the image lacks is "
            "listed")
    d = overlay("F1")
    with vm(d, "F1") as v:
        v.login(300)
        here = os.path.dirname(os.path.abspath(__file__))
        push_file(v, os.path.join(here, "fonts-guest.sh"), "/run/f1.sh")
        push_file(v, os.path.join(here, "fonts-old-cache.sh"), "/run/f1-old.sh")
        push_file(v, os.path.join(here, "languages-guest.sh"), "/run/f1-languages.sh")
        push_file(v, os.path.join(here, "..", "files", "oci", "content-dates.py"), "/run/content-dates.py")
        # The families first, for system-ui's case; the queries then go in
        # a file (one line each, through the console).
        _, fam_out = v.run("fc-list : family 2>/dev/null | tr ',' '\\n' | sort -u", timeout=60)
        families = {l.strip() for l in fam_out.splitlines() if l.strip()}
        cases = f1_cases(families)
        v.run(": > /run/f1.q")
        for q, _ in cases:
            v.run(f"printf '%s\\n' '{q}' >> /run/f1.q")
        for q in F1_RECORDED:
            v.run(f"printf '%s\\n' '{q}' >> /run/f1.q")
        _, out = v.run("bash /run/f1.sh /run/f1.q", timeout=300)
        _, old = v.run("bash /run/f1-old.sh /run/content-dates.py 2>&1", timeout=300)
        rc, languages = v.run("bash /run/f1-languages.sh 2>&1", timeout=300)
        v.poweroff()
    ok, ev = f1_verdict(out + "\n" + old, cases, families)
    good, said = f1_languages(rc, languages)
    ok, ev = ok and good, ev + "\n" + said
    record("F1", "The image's font preferences: each generic family, script and Han variant by language gives the "
           "file's family; the file is read cleanly; the font caches are valid", crit, ok, ev)


# The system's emoji font (task T131; os/docs/fonts.md): freedesktop-sdk's file
# name, our font, whose version 3.054 fontconfig writes as this number.
EMOJI_FILE = "/usr/share/fonts/noto-emoji/NotoColorEmoji.ttf"


def emoji_sum():
    """The font's sha256, as its element checks what it made."""
    element = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "elements", "rouge", "emoji-font.bst")
    with open(element) as f:
        return re.search(r"echo '([0-9a-f]{64})  made[.]ttf'", f.read()).group(1)


# The languages of the first release (D262), and two whose Han shapes the
# image has beside them.
F1_LANGUAGES = ("en", "de", "fr", "es", "pt-br", "it", "zh-cn", "ko", "zh-tw", "ja")
F1_REGIONS = ("en", "de", "fr", "es", "pt", "it", "zh", "ko")


def f1_languages(rc, out):
    """languages-guest.sh's lines (T172): (passed, evidence). Every language
    must have been asked, three generic families each, and its regions."""
    rows = [l.split("\t") for l in out.replace("\r", "").splitlines() if l.startswith(("ok\t", "BAD\t"))]
    asked = [(r[1], r[2]) for r in rows if len(r) == 4]
    want = [("font", l) for l in F1_LANGUAGES for _ in range(3)] + [("locale", l) for l in F1_REGIONS]
    ok = rc == 0 and asked == want and all(r[0] == "ok" for r in rows)
    return ok, "\n".join([f"{'ok ' if ok else 'BAD'} a text of each language is drawn by one font, in its own shapes, "
                          f"and its regions are there ({len(asked)} of {len(want)} asked, exit {rc})"]
                         + [f"{r[0]:<3} " + " ".join(r[1:]) for r in rows])


def f1_verdict(out, cases, families):
    """F1's verdict on fonts-guest.sh's output: (passed, evidence)."""
    rows = [l.split("\t") for l in out.replace("\r", "").splitlines() if "\t" in l]
    got = {r[1]: (r[2] if len(r) > 2 else "", r[3] if len(r) > 3 else "") for r in rows if r[0] == "match"}
    other = {r[0] + " " + r[1]: (r[2] if len(r) > 2 else "") for r in rows if r[0] in ("cache", "stderr")}
    val = {r[0]: (r[1] if len(r) > 1 else "") for r in rows if r[0] in ("link", "journal_lines")}
    conf = [r[1] for r in rows if r[0] == "conf"]
    # With an old cache: who asked -> (fonts found, hidden, named but gone).
    old = {r[1]: tuple(r[2:5]) for r in rows if r[0] == "old" and len(r) == 5}
    ev, ok = [], True
    for q, want in cases:
        fam, err = got.get(q, ("(not asked)", ""))
        good = fam == want and not err
        ok &= good
        ev.append(f"{'ok ' if good else 'BAD'} {q:<42} {fam:<26} want {want}" + (f"  stderr: {err}" if err else ""))
    for q in F1_RECORDED:
        fam, err = got.get(q, ("(not asked)", ""))
        ev.append(f"rec {q:<42} {fam}" + (f"  stderr: {err}" if err else ""))
    read = any(c.startswith(f"+ {F1_CONF}:") for c in conf)
    checks = {
        f"{F1_CONF} leads to {F1_FILE}": val.get("link") == F1_FILE,
        "fc-conflist lists it as read": read,
        "nothing on stderr (fc-conflist, fc-list)": not other.get("stderr fc-conflist") and not other.get("stderr fc-list"),
        "a first call wrote no cache": other.get("cache written") == "0",
        f"the caches have one version's name only ({other.get('cache versions') or 'not read'})":
            len((other.get("cache versions") or "").split()) == 1,
        "an old cache hides no font and names none that is gone (a person, an app, an app with only its own caches)":
            all(who in old and old[who][0] != "0" and old[who][1:] == ("0", "0") for who in ("person", "app", "app-own")),
        "no journal line names fontconfig": val.get("journal_lines") == "0",
    }
    files = {r[1]: r[2] for r in rows if r[0] == "file" and len(r) == 3}
    drawn = [r[1:] for r in rows if r[0] == "drawn"]
    ours = [files.get(f"{f}.ttf") for f in ("InterVariable", "RougeSystemThai", "RougeSystemKorean")]
    checks["a program that is not ours draws Latin, Thai and Korean in system-ui with our files"] = (
        None not in ours and {r[1] for r in drawn if len(r) == 2 and r[0] != "picture"} == set(ours)
        and any(r[0] == "picture" and len(r) > 1 and r[1].isdigit() and int(r[1]) > 0 for r in drawn))
    for name, good in checks.items():
        ok &= good
        ev.append(f"{'ok ' if good else 'BAD'} {name}")
    semi = next((r[1:] for r in rows if r[0] == "semibold" and len(r) > 2), ["0", "0"])
    good = semi[0] == semi[1] == str(F1_SEMIBOLD)
    ok &= good
    ev.append(f"{'ok ' if good else 'BAD'} fc-match gives the SemiBold file at 600 for {semi[1]} of {semi[0]} "
              f"sans families, want {F1_SEMIBOLD}" + "".join(f"; not: {n.strip()}" for n in semi[2:3] if n.strip()))
    emoji = next((tuple(r[1:]) for r in rows if r[0] == "emoji"), ())
    good = emoji == (EMOJI_FILE, EMOJI_VERSION, emoji_sum())
    ok &= good
    ev.append(f"{'ok ' if good else 'BAD'} emoji is our font, by its file, version and sha256: {emoji}")
    ev.append(f"drawn by pango-view: {drawn}; the desktop's files: {files}")
    ev.append(f"cache files a first call wrote: {other.get('cache written')}; folders it rebuilt: "
              f"{other.get('cache rebuilt') or 'none'}")
    ev.append("with an old cache (found, hidden, gone): " + (", ".join(f"{w} {' '.join(n)}" for w, n in old.items()) or "not read")
              + "; the folders' dates: " + next((r[1] for r in rows if r[0] == "dates"), "not read"))
    src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "fonts", "52-rouge-fonts.conf")
    named = re.findall(r"<(?:family|string)>([^<]+)</(?:family|string)>", open(src).read()) if os.path.exists(src) else []
    named = sorted({n for n in named if n not in ("sans-serif", "serif", "monospace", "system-ui", "emoji")
                    and not n.startswith(("zh", "ja", "ko"))})
    ev.append("families the file names that the image lacks: " + (", ".join(n for n in named if n not in families) or "none"))
    ev.append(f"fontconfig's lines in the journal: {val.get('journal_lines')}")
    ev += [f"journal: {r[1]}" for r in rows if r[0] == "journal"]
    ev.append(f"rouge lines of fc-conflist: {[c for c in conf if 'rouge' in c]}")
    return ok, "\n".join(ev)
