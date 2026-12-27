"""integrity_lib.py: what integrity.py's tests share: the arguments, the results, record(), and the
disk and machine helpers. Part of integrity.py, which lists its files."""
import contextlib
import glob
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
import vmtest  # noqa: E402
import person_times  # noqa: E402


A = None  # parsed arguments
RESULTS = []
CURRENT = None  # the test running now (a key of TESTS)
TIMES = []      # one entry per test run: its key, seconds and number of results
KERNEL_UP = r"Linux version \d"
LOGIN = vmtest.LOGIN


def sh(*cmd, check=True, capture=True, **kw):
    r = subprocess.run(cmd, check=False, text=True,
                       stdout=subprocess.PIPE if capture else None,
                       stderr=subprocess.STDOUT if capture else None, **kw)
    if check and r.returncode != 0:
        raise RuntimeError(f"{' '.join(cmd)} failed: {r.stdout}")
    return r.stdout or ""


# --- disks -----------------------------------------------------------------

def overlay(name, base=None):
    path = os.path.join(A.work, f"{name}.qcow2")
    if os.path.exists(path):
        os.unlink(path)
    sh("qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.path.abspath(base or A.disk), path)
    return path


@contextlib.contextmanager
def attached(image):
    """Attach a disk image with qemu-nbd; yield the device."""
    dev = "/dev/nbd0"
    sh("qemu-nbd", "--disconnect", dev, check=False)
    fmt = "qcow2" if image.endswith(".qcow2") else "raw"
    sh("qemu-nbd", "--connect", dev, "-f", fmt, image)
    try:
        for _ in range(100):
            if os.path.exists(dev + "p2"):
                break
            sh("partprobe", dev, check=False)
            time.sleep(0.1)
        yield dev
    finally:
        sh("sync")
        sh("qemu-nbd", "--disconnect", dev, check=False)
        time.sleep(0.5)


@contextlib.contextmanager
def mounted(device, opts=None):
    mnt = tempfile.mkdtemp(prefix="rouge-it-", dir="/var/tmp")
    cmd = ["mount"] + (["-o", opts] if opts else []) + [device, mnt]
    sh(*cmd)
    try:
        yield mnt
    finally:
        sh("umount", mnt, check=False)
        os.rmdir(mnt)


@contextlib.contextmanager
def os_root(image):
    """Mount the disk's btrfs top level; yield (top, osroot, esp)."""
    with attached(image) as dev, mounted(dev + "p2") as top, mounted(dev + "p1") as esp:
        osroot = os.path.join(top, "@os") if os.path.isdir(os.path.join(top, "@os")) else top
        yield top, osroot, esp


def esp_ukis(esp):
    return sorted(p for p in glob.glob(os.path.join(esp, "EFI", "Linux", "**", "*.efi"), recursive=True)
                  if not p.endswith(".addon.efi"))


# --- recording ---------------------------------------------------------------

def record(tid, title, criterion, passed, evidence, **extra):
    r = {"id": tid, "title": title, "criterion": criterion,
         "result": "pass" if passed is True else ("fail" if passed is False else str(passed)),
         "evidence": evidence, "test": CURRENT}
    r.update(extra)
    RESULTS.append(r)
    print(f"== {tid}: {r['result'].upper()} - {title}\n{evidence}\n", flush=True)
    write_results()


def verdict(checks, lost):
    """A test's result from its checks. With a fact that was not read
    (vmtest.NotRead) it is inconclusive, unless a check had failed before."""
    if lost and all(checks.values()):
        return "inconclusive"
    return all(checks.values()) and bool(checks)


def write_results():
    with open(os.path.join(A.out, "results.json"), "w") as f:
        json.dump(RESULTS, f, indent=2)
    with open(os.path.join(A.out, "tests.json"), "w") as f:
        json.dump(TIMES, f, indent=2)
    with open(os.path.join(A.out, "results.md"), "w") as f:
        f.write("| Test | Result | What | Pass criterion |\n| --- | --- | --- | --- |\n")
        for r in RESULTS:
            f.write(f"| {r['id']} | **{r['result']}** | {r['title']} | {r['criterion']} |\n")
        for r in RESULTS:
            f.write(f"\n### {r['id']}: {r['title']} ({r['result']})\n\n```\n{r['evidence']}\n```\n")


def vm(disk, tid, secure=True, vars_file=None, **kw):
    log = os.path.join(A.out, f"serial-{tid}.log")
    if os.path.exists(log):
        os.unlink(log)
    code, template = vmtest.firmware_x86(secure)
    if vars_file is None:
        vars_file = os.path.join(A.work, f"vars-{tid}.fd")
        if secure:
            shutil.copyfile(A.enrolled_vars, vars_file)
        else:
            shutil.copyfile(template, vars_file)
    tpm = os.path.join(A.work, f"tpm-{tid}")
    shutil.rmtree(tpm, ignore_errors=True)
    return vmtest.VM(disk, log, vars_file=vars_file, code=code, secure_boot=secure,
                     tpm_dir=tpm, **kw)


def tail(v, n=25):
    lines = [l for l in v.text().replace("\r", "").splitlines() if l.strip()]
    return "\n".join(lines[-n:])


def grep(v, pattern, n=8):
    lines = [l for l in v.text().replace("\r", "").splitlines() if re.search(pattern, l)]
    return "\n".join(lines[:n])


def push_file(v, src, dst):
    """Copy a small file into the guest through the serial console."""
    import base64
    raw = open(src, "rb").read()
    data = base64.b64encode(raw).decode()
    v.run(f": > {dst}.b64")
    for i in range(0, len(data), 3000):
        v.run(f"printf '%s' '{data[i:i + 3000]}' >> {dst}.b64")
    v.run(f"base64 -d {dst}.b64 > {dst} && rm {dst}.b64", check=True)
    # A guest script that imports guest_lib.py finds it in its own folder.
    if b"\nimport guest_lib" in raw:
        lib = os.path.join(os.path.dirname(dst), "guest_lib.py")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "guest_lib.py"), lib)
        v.run(f"chmod 644 {lib}", check=True)


DEFAULT_NAME = r"rouge-[0-9a-f]{4}"


def esp_fields(out):
    f = {}
    for line in out.splitlines():
        parts = line.split(None, 1)
        if parts:
            f[parts[0]] = parts[1].strip() if len(parts) > 1 else ""
    return f


CA_LIST = "/run/rouge-computer/answered.json"


def attacker_key():
    d = os.path.join(A.work, "attacker")
    if not os.path.exists(os.path.join(d, "a.key")):
        os.makedirs(d, exist_ok=True)
        sh("openssl", "req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "2",
           "-batch", "-subj", "/CN=attacker/", "-keyout", f"{d}/a.key", "-out", f"{d}/a.crt")
    return f"{d}/a.key", f"{d}/a.crt"


# The product image starts quietly (T217, D424), on the serial console too:
# "quiet" and "loglevel=3" are for every console. The starts that read the
# kernel's own lines there give it an add-on that its db signed, whose
# loglevel=7 is the last on the command line and so wins. The picture of
# start-up is judged on a start without it (P3).
VERBOSE_ADDON = "rouge-it-verbose.addon.efi"


def verbose_addon():
    """The add-on, built once with ukify from systemd's add-on stub."""
    d = os.path.join(A.work, "verbose-addon")
    out = os.path.join(d, VERBOSE_ADDON)
    if not os.path.exists(out):
        os.makedirs(d, exist_ok=True)
        sh("podman", "run", "--rm", "--network", "none",
           "-v", f"{os.path.abspath(A.product_keys or A.keys)}:/k:ro", "-v", f"{d}:/p",
           "--rootfs", f"{os.path.abspath(A.tools)}:O",
           "ukify", "build", "--stub", f"/usr/lib/systemd/boot/efi/addon{dict(x86_64='x64', aarch64='aa64')[os.uname().machine]}.efi.stub",
           "--cmdline", "loglevel=7", "--output", f"/p/{VERBOSE_ADDON}",
           "--signtool", "systemd-sbsign", "--secureboot-private-key", "/k/db.key",
           "--secureboot-certificate", "/k/db.crt")
    return out


def place_verbose(esp):
    pc_place(esp, "loader/addons", VERBOSE_ADDON, verbose_addon())


def quiet(v):
    """Make the logged-in console shell quiet as VM.login does: no echo, no
    kernel messages, and no prompt hook (systemd's would print an OSC
    sequence onto the line a command's result is read from)."""
    for _ in range(20):
        m = v.mark()
        v.send("\nstty -echo; dmesg -n 1; unset PROMPT_COMMAND PS0; export TERM=dumb PS1='$ ' SYSTEMD_COLORS=0 SYSTEMD_PAGER= PAGER=cat; echo READY$((40+2))\n")
        p, _ = v.wait(r"READY42", 5, since=m)
        if p:
            ordering_cycles(v)
            return True
    return False


# Every start that reaches a login, in every test, is checked for an ordering
# cycle in its journal (task T270): systemd breaks a cycle by dropping a job,
# and a dropped mount or service makes a start that looks fine and is not
# (a unit of ours once dropped the EFI partition's automount and the
# machine's own subvolumes that way). A start with one adds a failing result
# <test>-OC after its test; every start checked is listed in
# OUT/ordering-cycles.txt.
CYCLES = {}     # boot id -> (test, serial log, the journal's lines)


def ordering_cycles(v):
    try:
        _, out = v.run("echo BOOTID $(cat /proc/sys/kernel/random/boot_id); "
                       "journalctl -b -o cat --no-pager | grep -iE 'ordering cycle' | head -12; echo CYCLES-END", timeout=120)
    except vmtest.Timeout:
        return
    m = re.search(r"BOOTID ([0-9a-f-]{36})", out)
    if not m or m.group(1) in CYCLES:
        return
    lines = out[m.end():].split("CYCLES-END")[0].strip()
    CYCLES[m.group(1)] = (CURRENT, os.path.basename(getattr(v, "log_path", "?")), lines)
    with open(os.path.join(A.out, "ordering-cycles.txt"), "a") as f:
        f.write(f"{CURRENT} {m.group(1)} {os.path.basename(getattr(v, 'log_path', '?'))}: "
                f"{'CYCLE' if lines else 'none'}\n" + "".join(f"    {l}\n" for l in lines.splitlines()))


_vm_login = vmtest.VM.login


def _login_and_check(self, timeout=300):
    secs = _vm_login(self, timeout)
    ordering_cycles(self)
    return secs


# Installed by main() only: other suites import this module for its helpers
# (updates.py, part I) and must keep vmtest's own login.


def sign_in_to_desktop(v, qsock, user, pw, folder):
    """USER signs in and their session starts, timed until the screen shows
    another picture than the console's (T1136). Returns (rc, output) of the
    sign-in and of the start."""
    rc = person_times.until_screen_changes(
        v, qsock, f"PASSWORD='{pw}' rouge-accounts signin {user} > {folder}/signin 2>&1; echo $? > {folder}/signin-rc; "
                  f"rouge-session start {user} > {folder}/start 2>&1", person_times.SIGNIN)
    _, signin = v.run(f"cat {folder}/signin-rc; cut -c1-300 {folder}/signin | tail -3")
    _, start = v.run(f"cut -c1-300 {folder}/start | tail -6")
    first, _, rest = signin.partition("\n")
    return (int(first) if first.strip().isdigit() else -1, rest), (rc, start)


def relogin(v, since, timeout=300):
    """After a restart in the same QEMU: wait for the automatic login that
    follows `since`, then make the shell quiet."""
    p, _ = v.wait([LOGIN], timeout, since=since)
    if p is None:
        return False
    time.sleep(2)
    return quiet(v)


def screendump(qsock, name):
    """The screen through QEMU's screendump (PPM), kept as OUT/NAME.png;
    returns (width, height, RGB bytes). Tests G1 and G3."""
    import socket
    import zlib
    ppm = os.path.join(A.work, f"{name}.ppm")
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(60)
    s.connect(qsock)
    f = s.makefile("rw")
    f.readline()
    for cmd in ({"execute": "qmp_capabilities"}, {"execute": "screendump", "arguments": {"filename": ppm}}):
        f.write(json.dumps(cmd) + "\n")
        f.flush()
        while True:
            r = json.loads(f.readline())
            if "return" in r or "error" in r:
                break
        if "error" in r:
            raise RuntimeError(f"QMP {cmd['execute']}: {r['error']}")
    s.close()
    data = open(ppm, "rb").read()
    os.unlink(ppm)
    toks, pos = [], 0
    while len(toks) < 4:
        while data[pos] in b" \t\r\n":
            pos += 1
        start = pos
        while data[pos] not in b" \t\r\n":
            pos += 1
        toks.append(data[start:pos])
    w, h = int(toks[1]), int(toks[2])
    px = data[pos + 1:pos + 1 + w * h * 3]
    raw = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))

    def chunk(t, b):
        return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b) & 0xffffffff)
    with open(os.path.join(A.out, f"{name}.png"), "wb") as out:
        out.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                  + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
    return w, h, px


def comp_show(mgr, user, args):
    """systemctl show of the unit that runs the compositor in USER's session,
    with ARGS; `mgr` runs a command as that user."""
    return f"systemctl show {args} rouge-session@{user}.service"


# --- the development door (task T216, os/docs/dev-image.md) --------------------

DEV_PORT = 2224          # the host's port forwarded to the guest's SSH port


def ssh_keypair(d, name):
    """A throwaway ed25519 key pair in the test's own temporary folder."""
    k = os.path.join(d, name)
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", f"rouge-it-{name}", "-f", k)
    return k, open(k + ".pub").read().strip()


def ssh_try(key, cmd, port=DEV_PORT, known=None, extra=(), timeout=40):
    """One SSH command as root through the forwarded port. Returns (rc, output).
    With `known`, the host key must be the one in that file (strict)."""
    opts = ["-p", str(port), "-i", key, "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes",
            "-o", "ConnectTimeout=10", "-o", "LogLevel=ERROR"]
    if known:
        opts += ["-o", f"UserKnownHostsFile={known}", "-o", "StrictHostKeyChecking=yes"]
    else:
        opts += ["-o", "UserKnownHostsFile=/dev/null", "-o", "StrictHostKeyChecking=no"]
    try:
        r = subprocess.run(["ssh", *opts, *extra, "root@127.0.0.1", cmd], text=True, timeout=timeout,
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return r.returncode, r.stdout.strip()
    except subprocess.TimeoutExpired:
        return 124, "timed out"


def ssh_wait(v, key, seconds, **kw):
    """Try SSH until it answers, without touching the console. Returns
    (seconds since QEMU started, last output) or (None, last output)."""
    end, out = time.time() + seconds, ""
    while time.time() < end and v.alive():
        rc, out = ssh_try(key, "true", **kw)
        if rc == 0:
            return round(time.time() - v.start_time), out
        time.sleep(3)
    return None, out


def smbios_cred(name, value):
    """QEMU arguments that give a system credential through SMBIOS type 11
    (base64, so the value needs no escaping)."""
    import base64
    return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}="
            + base64.b64encode(value.encode()).decode()]


def press(qsock, x, y, size=(1280, 800)):
    """A press and release of the machine's pointer at a place on its screen."""
    import socket
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(30)
    s.connect(qsock)
    with contextlib.closing(s), s.makefile("rw") as f:
        f.readline()
        to = [{"type": "abs", "data": {"axis": a, "value": round(v * 32767 / (n - 1))}} for a, v, n in zip("xy", (x, y), size)]
        button = [[{"type": "btn", "data": {"down": down, "button": "left"}}] for down in (True, False)]
        for c in ({"execute": "qmp_capabilities"}, *({"execute": "input-send-event", "arguments": {"events": e}} for e in (to, *button))):
            f.write(json.dumps(c) + "\n")
            f.flush()
            while not {"return", "error"} & json.loads(f.readline()).keys():
                pass
            time.sleep(0.1)


EMOJI_VERSION = "200147"


def pc_place(esp, where, name, src):
    """Copy src onto the ESP: where is a loader/ folder or "extra.d" (the
    folder beside each UKI that systemd-stub reads for that UKI)."""
    if where == "extra.d":
        dirs = [u + ".extra.d" for u in esp_ukis(esp)]
    else:
        dirs = [os.path.join(esp, where)]
    if not dirs:
        raise RuntimeError("no UKI on the ESP to put a file beside")
    for dd in dirs:
        os.makedirs(dd, exist_ok=True)
        shutil.copyfile(src, os.path.join(dd, name))
    return [os.path.relpath(os.path.join(dd, name), esp) for dd in dirs]
