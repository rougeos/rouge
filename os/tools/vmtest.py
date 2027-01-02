#!/usr/bin/env python3
"""Boot a disk under QEMU and talk to its serial console.

A small library for os/tests/integrity.py, standard library only. The serial
console is a Unix socket; everything read from it is also written to a log
file. With the TEST image, root is logged in automatically on the serial
console, so `run()` can execute shell commands inside the booted system.

Firmware (x86_64): OVMF from Ubuntu's ovmf package. With secure_boot=True
the Secure Boot build (needs SMM) and a variable store with our test keys
enrolled are used.
"""
import base64
import glob
import gzip
import hashlib
import json
import os
import re
import shutil
import signal
import socket
import subprocess
import threading
import time


# systemd's terminal context sequences (OSC 3008), which its shell profile
# and services write around every command; they are not command output.
OSC = re.compile(r"\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)")


def split(words):
    """A regex for `words` on a console, where messages of the kernel's can fall
    between any two letters, each to the end of its line."""
    return r"(?:\[ *\d+\.\d+\][^\n]*\n)*".join(map(re.escape, words))


# root's own login on a console. Either half will do, and either may be split.
LOGIN = split("(automatic login)") + "|" + split("login: root")


# What VM.failed_units() asks the guest: nothing when no unit failed. %d is the
# most bytes of it that come back.
FAILED_UNITS = r"""{ u=$(systemctl list-units --state=failed --plain --no-legend | cut -d' ' -f1)
if [ -n "$u" ]; then
  echo failed: $u
  journalctl -b -q -o cat _PID=1 | grep -F 'Dependency failed' | head -n 10
  for x in $u; do echo "--- $x"; journalctl -b -q --no-pager -o short-monotonic -n 25 -u "$x"; done
fi; } 2>&1 | head -c %d | base64 | tr -d '\n'; echo"""


# The drop-in that a test's machine is given for its person's desktops.
STARTS_OPEN = "systemd.unit-dropin.rouge-session@.service~41-rouge-test-open=" + base64.b64encode(
    b"[Service]\nExecStart=\nExecStart=/usr/libexec/rouge-compositor --control --start open"
    b" --cursor-theme /usr/share/icons/rouge\n").decode()


class Timeout(Exception):
    pass


class NotRead(Exception):
    """Something a test asked for is not in the answer. It says nothing
    about the machine: the test is inconclusive (task T1108)."""


class Facts(dict):
    """The lines `name=value` of an answer. Asking for a name the answer
    does not hold raises NotRead, with the answer; a name in `maybe` is one
    the command prints only sometimes, and is looked up as in a dict."""

    def __init__(self, out, maybe=()):
        super().__init__(re.findall(r"^(\w+)=(.*)$", out, re.M))
        self.out, self.maybe = out, frozenset(maybe)

    def get(self, name, default=None):
        if name not in self and name not in self.maybe:
            raise NotRead(f"not read: {name}; the answer:\n{self.out}")
        return super().get(name, default)

    def __missing__(self, name):
        raise NotRead(f"not read: {name}; the answer:\n{self.out}")


class VM:
    def __init__(self, disk, log, *, arch="x86_64", vars_file, code, secure_boot=False,
                 tpm_dir=None, memory=4096, extra_drives=(), accel="kvm", drive_opts="",
                 uefi_vars_json=None, console_log=None, netdev_opts="", extra_args=(), cpu=None,
                 usb=False):
        self.disk, self.log_path = disk, log
        self.arch, self.vars_file, self.code = arch, vars_file, code
        self.secure_boot, self.tpm_dir = secure_boot, tpm_dir
        self.memory, self.extra_drives, self.accel = memory, list(extra_drives), accel
        self.drive_opts = drive_opts
        # aarch64 with Secure Boot: Fedora's edk2 keeps the variables on the
        # host (QEMU's uefi-vars device, a JSON file) instead of in pflash.
        self.uefi_vars_json = uefi_vars_json
        # A second, write-only console (virtio, /dev/hvc0 in the guest) logged
        # to a file on the host: the accounts tests forward the guest's
        # journal there, so a power cut does not lose its last messages.
        self.console_log = console_log
        # Extra options for QEMU's user network, for example a forwarded
        # port: ",hostfwd=tcp:127.0.0.1:2222-:22" (os/tests/updates.py).
        self.netdev_opts = netdev_opts
        # More QEMU arguments, appended last: for example a display device
        # and a QMP socket for screenshots (integrity test G1).
        self.extra_args = list(extra_args)
        # A USB controller, for disks that are plugged in and pulled out while
        # it runs: plug() and unplug().
        self.usb = usb
        # The CPU model; by default the host's, or QEMU's "max" when emulated.
        self.cpu = cpu
        self.buf = b""
        self.lock = threading.Lock()
        self.proc = None
        self.swtpm = None
        self.sock = None
        self.marker = 0

    # -- life cycle -------------------------------------------------------
    def start(self):
        work = os.path.dirname(os.path.abspath(self.log_path))
        sockpath = os.path.join(work, f".serial-{os.getpid()}-{id(self)}.sock")
        if os.path.exists(sockpath):
            os.unlink(sockpath)
        args = [f"qemu-system-{self.arch}", "-accel", self.accel, "-cpu", self.cpu or ("max" if self.accel == "tcg" else "host"),
                "-smp", "4", "-m", str(self.memory), "-display", "none", "-monitor", "none"]
        if self.arch == "aarch64":
            # Secure Boot on aarch64 needs no SMM: the variable store is
            # protected by the firmware itself (edk2 ArmVirtQemu).
            args += ["-machine", "virt"]
        elif self.secure_boot:
            args += ["-machine", "q35,smm=on",
                     "-global", "driver=cfi.pflash01,property=secure,value=on",
                     "-global", "ICH9-LPC.disable_s3=1"]
        else:
            args += ["-machine", "q35"]
        if self.uefi_vars_json:
            args += ["-bios", self.code, "-device", f"uefi-vars-sysbus,jsonfile={self.uefi_vars_json}"]
        else:
            args += ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={self.code}",
                     "-drive", f"if=pflash,format=raw,unit=1,file={self.vars_file}"]
        fmt = "qcow2" if self.disk.endswith(".qcow2") else "raw"
        args += ["-drive", f"file={self.disk},format={fmt},if=virtio{self.drive_opts}"]
        for d in self.extra_drives:
            dfmt = "qcow2" if d.endswith(".qcow2") else "raw"
            args += ["-drive", f"file={d},format={dfmt},if=virtio,readonly=on"]
        args += ["-netdev", f"user,id=n0{self.netdev_opts}", "-device", "virtio-net-pci,netdev=n0"]
        if self.tpm_dir:
            os.makedirs(self.tpm_dir, exist_ok=True)
            tsock = os.path.join(self.tpm_dir, "sock")
            # A swtpm that was killed (power_cut) leaves its socket's file,
            # which would be taken for the new one's before that listens.
            if os.path.exists(tsock):
                os.unlink(tsock)
            self.swtpm = subprocess.Popen(
                ["swtpm", "socket", "--tpm2", "--tpmstate", f"dir={self.tpm_dir}",
                 "--ctrl", f"type=unixio,path={tsock}", "--flags", "startup-clear"])
            for _ in range(50):
                if os.path.exists(tsock):
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError(f"swtpm did not create {tsock}")
            # aarch64: ppi=off, or QEMU 11.1 aborts under HVF (HV_BAD_ARGUMENT).
            tpmdev = "tpm-tis-device,ppi=off" if self.arch == "aarch64" else "tpm-tis"
            args += ["-chardev", f"socket,id=chrtpm,path={tsock}",
                     "-tpmdev", "emulator,id=tpm0,chardev=chrtpm",
                     "-device", f"{tpmdev},tpmdev=tpm0"]
        if self.console_log:
            args += ["-device", "virtio-serial-pci", "-chardev", f"file,id=con1,path={self.console_log},append=on",
                     "-device", "virtconsole,chardev=con1"]
        args += ["-chardev", f"socket,id=ser0,path={sockpath},server=on,wait=on",
                 "-serial", "chardev:ser0"]
        # QEMU's own control socket, for what_waits(), which works when the
        # guest's shell is gone, and for qmp().
        self.monitor = os.path.join(work, f".qmp-{os.getpid()}-{id(self)}.sock")
        if os.path.exists(self.monitor):
            os.unlink(self.monitor)
        args += ["-qmp", f"unix:{self.monitor},server=on,wait=off"]
        if self.usb:
            args += ["-device", "qemu-xhci,id=plug,p2=8,p3=8"]
        args += self.extra_args
        # A test's desktops start open: nothing is typed in most of them. The
        # image's own start locked (40-rouge-test-control.conf), and a test
        # that wants that names the command in a drop-in of its own, which
        # sorts after this one.
        args += ["-smbios", "type=11,value=io.systemd.credential.binary:" + STARTS_OPEN]
        # The TEST image shows the sign-in screen or, on a new computer, the
        # setup. A test that wants them says so with the credential
        # rouge.test.greeter, which images from before T2326 want for it; for
        # every other one terminal 1 keeps the text login.
        if not any("rouge.test.greeter=" in a for a in self.extra_args):
            args += ["-smbios", "type=11,value=io.systemd.credential:rouge.test.text-login=1"]
        self.logf = open(self.log_path, "ab")
        self.proc = subprocess.Popen(args, stdin=subprocess.DEVNULL)
        for _ in range(100):
            if os.path.exists(sockpath):
                break
            time.sleep(0.1)
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(sockpath)
        # QEMU waits for that connection before it makes its control socket,
        # which a test may want at once.
        for _ in range(100):
            if os.path.exists(self.monitor):
                break
            time.sleep(0.1)
        self.start_time = time.time()
        threading.Thread(target=self._reader, daemon=True).start()
        return self

    def _reader(self):
        while True:
            try:
                data = self.sock.recv(65536)
            except OSError:
                break
            if not data:
                break
            with self.lock:
                self.buf += data
            self.logf.write(data)
            self.logf.flush()

    def alive(self):
        return self.proc is not None and self.proc.poll() is None

    def stop(self):
        if self.proc and self.proc.poll() is None:
            self.proc.send_signal(signal.SIGTERM)
            try:
                self.proc.wait(20)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        if self.swtpm and self.swtpm.poll() is None:
            self.swtpm.terminate()
            try:
                self.swtpm.wait(10)
            except subprocess.TimeoutExpired:
                # Seen on macOS: swtpm sometimes ignores SIGTERM after QEMU
                # was killed. Its state is written as each command completes.
                self.swtpm.kill()
                self.swtpm.wait()
        if self.sock:
            self.sock.close()
        if hasattr(self, "logf"):
            self.logf.close()

    def what_waits(self):
        """Have the guest's kernel print what its tasks wait for on the serial
        console (and so in the log): the blocked ones, then every task with
        its stack. Asked from outside, as SysRq over the serial line (a break,
        then the letter), which login() allows in the guest."""
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(10)
            s.connect(self.monitor)
            f = s.makefile("rw")

            def ask(command, **arguments):
                f.write(json.dumps({"execute": command, **({"arguments": arguments} if arguments else {})}) + "\n")
                f.flush()
                while line := f.readline():
                    answer = json.loads(line)
                    if "error" in answer:
                        raise RuntimeError(f"QEMU, {command}: {answer['error']}")
                    if "return" in answer:
                        return
                raise RuntimeError(f"QEMU, {command}: no answer")

            f.readline()
            ask("qmp_capabilities")
            # "9": login() keeps the kernel's lines off the console, and
            # only the heading of a dump gets through that. "1": as it was.
            for letter in ("9", "w", "t", "1"):
                ask("chardev-send-break", id="ser0")
                time.sleep(0.2)
                self.send(letter)
                time.sleep(3)

    def power_cut(self):
        """Kill QEMU at once, as pulling the power would, and the software TPM
        with it: asked to stop (SIGTERM), swtpm would not be a chip that lost
        power. It keeps its state, written as each command completes, for the
        next boot."""
        if self.proc and self.proc.poll() is None:
            self.proc.kill()
        if self.swtpm and self.swtpm.poll() is None:
            self.swtpm.kill()
            self.swtpm.wait()
        if self.proc:
            self.proc.wait()
        self.stop()

    def __enter__(self):
        return self.start()

    def __exit__(self, *exc):
        self.stop()

    # -- disks that come and go --------------------------------------------
    def qmp(self, command, **arguments):
        """One command of the machine's monitor (QMP); what it returned. An
        error of QEMU's is a RuntimeError with its text."""
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(30)
            s.connect(self.monitor)
            with s.makefile("rw") as f:
                f.readline()  # the greeting
                for name, args in (("qmp_capabilities", {}), (command, arguments)):
                    f.write(json.dumps({"execute": name, "arguments": args}) + "\n")
                    f.flush()
                    while True:  # events come in between
                        r = json.loads(f.readline())
                        if "return" in r or "error" in r:
                            break
        if "error" in r:
            raise RuntimeError(f"{command}: {r['error'].get('desc')}")
        return r["return"]

    def plug(self, name, image, *, serial, read_only=False, write_rate=None, bad_sector=None, disc=False, case=False, memory=True):
        """Plug a USB stick in: IMAGE (raw) with that serial number. With
        WRITE_RATE it takes no more than so many bytes a second; writing to
        BAD_SECTOR fails. DISC: a drive for optical discs, with IMAGE in it.
        CASE: a hard disk in a USB case and no stick; it does not know the
        questions for one. Without MEMORY it says, as most sticks do, that what
        it has taken is on it.
        Needs usb=True."""
        disk = {"driver": "raw", "read-only": read_only,
                "file": {"driver": "file", "filename": image, "read-only": read_only}}
        if bad_sector:
            disk = {"driver": "blkdebug", "image": disk, "inject-error": [
                {"event": "none", "iotype": "write", "sector": bad_sector, "errno": 5, "once": False}]}
        if write_rate:
            self.qmp("object-add", **{"qom-type": "throttle-group", "id": f"{name}-rate",
                                      "limits": {"bps-write": write_rate}})
            disk = {"driver": "throttle", "throttle-group": f"{name}-rate", "read-only": read_only, "file": disk}
        self.qmp("blockdev-add", **{"node-name": name, **disk})
        if disc:
            self.qmp("device_add", driver="usb-bot", id=f"{name}-usb", bus="plug.0", serial=serial)
            self.qmp("device_add", driver="scsi-cd", id=f"{name}-disc", bus=f"{name}-usb.0", drive=name)
            self.qmp("qom-set", path=f"/machine/peripheral/{name}-usb", property="attached", value=True)
            return
        if not memory:
            # In two parts: QEMU before 9.0 does not pass "write-cache" on from usb-storage.
            self.qmp("device_add", driver="usb-bot", id=f"{name}-usb", bus="plug.0", serial=serial)
            self.qmp("device_add", driver="scsi-hd", id=f"{name}-disk", bus=f"{name}-usb.0", drive=name,
                     serial=serial, removable=not case, **{"write-cache": "off"})
            self.qmp("qom-set", path=f"/machine/peripheral/{name}-usb", property="attached", value=True)
            return
        self.qmp("device_add", driver="usb-storage", id=f"{name}-usb", bus="plug.0", drive=name,
                 serial=serial, removable=not case)

    def unplug(self, name, *, write_rate=None):
        """Pull it out, without a word to the system in the machine."""
        self.qmp("device_del", id=f"{name}-usb")
        for _ in range(100):  # the drive is let go a moment after the device
            try:
                self.qmp("blockdev-del", **{"node-name": name})
                break
            except RuntimeError as e:
                last = e
                time.sleep(0.1)
        else:
            raise last
        if write_rate:
            self.qmp("object-del", id=f"{name}-rate")

    # -- console ----------------------------------------------------------
    def text(self, since=0):
        """The console's output, from the place that mark() gave: a mark counts
        bytes, so it is not a place in this text, whose letters may be longer."""
        with self.lock:
            return self.buf[since:].decode("utf-8", "replace")

    def mark(self):
        """Position in the console output, for wait(since=...)."""
        with self.lock:
            return len(self.buf)

    def wait(self, patterns, timeout, since=0):
        """Wait until one of the regexes appears after `since`. Returns
        (pattern, match) or (None, None) on timeout or if QEMU exits."""
        if isinstance(patterns, str):
            patterns = [patterns]
        compiled = [re.compile(p) for p in patterns]
        end = time.time() + timeout
        while time.time() < end:
            with self.lock:
                t = self.buf[since:].decode("utf-8", "replace")
            for p, c in zip(patterns, compiled):
                m = c.search(t)
                if m:
                    return p, m
            if not self.alive():
                return None, None
            time.sleep(0.25)
        return None, None

    def send(self, s):
        self.sock.sendall(s.encode())

    def login(self, timeout=300):
        """Wait for the automatic root login, then make the shell quiet. Kernel
        messages stop going to the console, so they cannot split a command's
        output; read them with dmesg or journalctl."""
        p, _ = self.wait([LOGIN], timeout)
        if p is None:
            raise Timeout("no automatic login on the serial console")
        self.boot_seconds = time.time() - self.start_time
        time.sleep(2)
        for _ in range(20):
            m = self.mark()
            # kernel.sysrq: the image ships 16; the 8 and the 2 more are the
            # dumps and the log level of what_waits(), in this test guest alone.
            self.send("\nstty -echo; dmesg -n 1; sysctl -qw kernel.sysrq=26; unset PROMPT_COMMAND PS0; export TERM=dumb PS1='$ ' SYSTEMD_COLORS=0 SYSTEMD_PAGER= PAGER=cat; echo READY$((40+2))\n")
            p, _ = self.wait(r"READY42", 5, since=m)
            if p:
                self.failed_units()
                return self.boot_seconds
        raise Timeout("shell did not answer")

    def failed_units(self, limit=12000):
        """At a login, say why a unit failed at this start (task T3000): the
        journal of each failed one and what gave up because of it, at most
        LIMIT bytes, printed and added to the console's log. It judges nothing: a test that wants a failed unit goes
        on, and so does one whose guest cannot answer. The guest sends it as
        base64, so that no wait() on the console takes a line of the journal
        for the event itself."""
        try:
            rc, out = self.run(FAILED_UNITS % limit, timeout=60)
            text = "".join(l.strip() for l in out.splitlines() if re.fullmatch(r"[A-Za-z0-9+/=]+", l.strip()))
            if not text:
                return
            text = base64.b64decode(text + "=" * (-len(text) % 4)).decode("utf-8", "replace")
            text = f"[vmtest] units that failed at this start, as the guest's journal tells it:\n{text.rstrip()}\n[vmtest] end\n"
            print(text, end="", flush=True)
            if hasattr(self, "logf"):
                self.logf.write(text.encode())
                self.logf.flush()
        except Exception as e:  # noqa: BLE001
            print(f"[vmtest] the failed units were not read: {e!r}", flush=True)

    def run(self, cmd, timeout=120, check=False):
        """Run a shell command as root in the guest. Returns (rc, output).

        The output stands between two marks. The marks and the command are
        one command to the shell, so its prompt comes before the first or
        after the second, never between them."""
        self.marker += 1
        tag = f"__END{self.marker}__"
        m = self.mark()
        self.send(f"{{ printf '\\n%s\\n' '{tag}BEGIN'\n{cmd}\n}}; printf '\\n%s %s\\n' '{tag}' \"$?\"\n")
        p, match = self.wait(rf"{tag} (\d+)\s", timeout, since=m)
        if p is None:
            raise Timeout(f"command did not finish: {cmd}")
        with self.lock:
            out = self.buf[m:].decode("utf-8", "replace")
        out = answer(out, tag)
        rc = int(match.group(1))
        if check and rc != 0:
            raise RuntimeError(f"{cmd} failed ({rc}): {out}")
        return rc, out

    def poweroff(self, timeout=120):
        self.send("\nsystemctl poweroff\n")
        end = time.time() + timeout
        while time.time() < end and self.alive():
            time.sleep(0.5)
        self.stop()


# What unpacks a file that was sent over the console, in the guest: FILE.b64
# holds the gzipped file; FILE is written only if what comes out has the
# sha256 the host names.
UNPACK = """import base64, gzip, hashlib, sys
src, dst, want = sys.argv[1:]
try:
    raw = gzip.decompress(base64.b64decode(open(src, "rb").read()))
except Exception as e:
    sys.exit("push: " + dst + " cannot be unpacked: " + repr(e))
got = hashlib.sha256(raw).hexdigest()
if got != want:
    sys.exit("push: " + dst + " is not what the host sent: sha256 " + got + ", not " + want)
open(dst, "wb").write(raw)
"""


def packed(raw, dst):
    """A file's bytes to send over the console: the text to append to
    DST.b64, in pieces, and the command that then makes DST of it. Gzipped,
    because every character costs the console time, and a test types its
    scripts in after every boot (task T2270)."""
    text = base64.b64encode(gzip.compress(raw, 9, mtime=0)).decode()
    want = hashlib.sha256(raw).hexdigest()
    return text, f"python3 -I -c '{UNPACK}' {dst}.b64 {dst} {want} && rm {dst}.b64"


def answer(text, tag):
    """What a command printed: the console's text between its two marks."""
    out = OSC.sub("", text).replace("\r", "")
    m = re.search(rf"{tag}BEGIN\n(.*?)\n{tag} \d", out, re.S)
    if not m:
        raise NotRead(f"not read: an answer's marks are not there; the console: {out[-600:]!r}")
    return m.group(1).strip("\n")


def firmware_x86(secure):
    base = "/usr/share/OVMF"
    code = f"{base}/OVMF_CODE_4M.secboot.fd" if secure else f"{base}/OVMF_CODE_4M.fd"
    return code, f"{base}/OVMF_VARS_4M.fd"


def enrolled_vars(keys, out):
    """An OVMF variable store with our test PK, KEK and db, Secure Boot on.
    db holds the offline issuers, not the key that signs (D440)."""
    guid = open(os.path.join(keys, "guid")).read().strip()
    certificates = sorted(glob.glob(os.path.join(keys, "offline-*.crt")))
    subprocess.run(["virt-fw-vars", "--input", firmware_x86(True)[1], "--output", out,
                    "--set-pk", guid, os.path.join(keys, "PK.crt"),
                    "--add-kek", guid, os.path.join(keys, "KEK.crt")]
                   + [a for c in certificates for a in ("--add-db", guid, c)]
                   + ["--sb"], check=True)
    return out


def fresh_vars(template, out):
    shutil.copyfile(template, out)
    return out


def tidy_vars(path):
    """Rewrites an OVMF variable store with its live entries alone, each byte
    for byte: the machine must be off. The test firmware appends 21 entries at
    every start and rewrites the store by itself on the 40th, which then takes
    a minute (T2270)."""
    with open(path, "rb") as f:
        data = bytearray(f.read())
    start = int.from_bytes(data[0x30:0x32], "little")  # the volume's header
    # The store of authenticated variables: any other is not read here.
    if data[0x28:0x2C] != b"_FVH" or data[start:start + 16].hex() != "782cf3aa7b949a43a1802e144ec37792":
        raise ValueError(f"{path}: not an OVMF variable store")
    end = start + int.from_bytes(data[start + 16:start + 20], "little")
    at, kept = start + 28, bytearray()
    while True:
        at = (at + 3) & ~3
        if at + 60 > end or data[at:at + 2] != b"\xaa\x55":
            break
        total = 60 + int.from_bytes(data[at + 36:at + 40], "little") + int.from_bytes(data[at + 40:at + 44], "little")
        # Added, or being replaced with no successor yet.
        if data[at + 2] in (0x3F, 0x3E):
            kept += b"\xff" * (-len(kept) % 4) + data[at:at + total]
        at += total
    data[start + 28:end] = kept + b"\xff" * (end - start - 28 - len(kept))
    with open(path, "wb") as f:
        f.write(data)
