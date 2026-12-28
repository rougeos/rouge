#!/usr/bin/env python3
"""The screen of a computer that cannot start (tests C1 to C7, os/docs/cannot-start.md).

Boots systemd-boot and the screen's program in QEMU, from a small disk made
here whose boot entries stand in for installed versions. No system is needed:
the program runs before one. A machine without graphics shows the firmware's
plain text, read on the serial console; one with graphics is read from its
picture through QEMU. Keys go through QMP, and the firmware's variables are
read afterwards.

    cannot-start.py --arch x86_64|aarch64 --program cannot-start.efi \\
        --loader systemd-boot.efi --code CODE.fd --vars VARS.fd --out DIR [C1 ...]

Needs qemu, mkfs.vfat, mcopy, virt-fw-vars and zbarimg; no root.

Under Secure Boot (x86_64): --keys DIR (os/tools/test-keys), the Secure Boot
CODE.fd, a signed program and loader, and --unsigned the same program without
its signature, which the firmware must refuse.
"""
import argparse
import json
import os
import re
import shutil
import socket
import struct
import subprocess
import sys
import time
import zlib

HERE = os.path.dirname(os.path.realpath(__file__))
STOP = os.path.join(HERE, "..", "files", "stop")
OURS = "4466e527-f888-45c4-be44-918f1fb07fb6"
OVMF = "7235c51c-0c80-4cab-87ac-3b084a6304b1"
NEWEST, EARLIER = "1.20261224.2900", "1.20261201.2400"


def address():
    with open(os.path.join(STOP, "address")) as f:
        return [l.strip() for l in f if l.strip() and not l.startswith("#")][0]


def words(screen, code, earlier=True):
    """The screen's lines as words.en holds them, filled in, blank ones left out."""
    lines, on = [], False
    with open(os.path.join(STOP, "words.en")) as f:
        for line in f.read().split("\n"):
            if line.startswith("["):
                on = line == "[%s]" % screen
            elif on and line and not line.startswith("#"):
                if line.startswith("= "):
                    _, key, line = line.split(" ", 2)
                    if key == "try-earlier" and not earlier:
                        continue
                lines.append(line.replace("{code}", code).replace("{address}", address()))
    return lines


def check(what, ok):
    print(("  ok   " if ok else "  FAIL ") + what, flush=True)
    if not ok:
        raise SystemExit("FAIL: " + what)


class Machine:
    def __init__(self, args, name, entries, variables=None, size=(1024, 768), graphics=True):
        self.args, self.dir = args, os.path.join(args.out, name)
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir)
        self.disk = os.path.join(self.dir, "disk.img")
        self.vars = os.path.join(self.dir, "vars.fd")
        self.serial = os.path.join(self.dir, "serial.log")
        self.make_disk(entries)
        shutil.copy(args.vars, self.vars)
        if args.keys:
            self.enroll(args.keys)
        entries = [(n, OURS, v.encode()) for n, v in (variables or {}).items()]
        # x86 firmware (OVMF) takes its resolution from this variable, not
        # from the device.
        entries.append(("PlatformConfig", OVMF, struct.pack("<II", *size)))
        self.set_variables(entries)
        self.start(size if graphics else None)

    def mtools(self, *command):
        subprocess.run([command[0], "-i", self.disk] + list(command[1:]), check=True)

    def make_disk(self, entries):
        with open(self.disk, "wb") as f:
            f.truncate(64 << 20)
        subprocess.run(["mkfs.vfat", "-F", "32", self.disk], check=True, stdout=subprocess.DEVNULL)
        self.mtools("mmd", "::EFI", "::EFI/BOOT", "::EFI/rouge", "::EFI/Linux", "::loader", "::loader/entries")
        boot = {"x86_64": "BOOTX64.EFI", "aarch64": "BOOTAA64.EFI"}[self.args.arch]
        self.mtools("mcopy", self.args.loader, "::EFI/BOOT/" + boot)
        # As the computer has it, listed by the loader from EFI/Linux; and
        # where the versions' stand-in entries start it from.
        self.mtools("mcopy", self.args.program, "::EFI/Linux/rouge-cannot-start.efi")
        self.mtools("mcopy", self.args.program, "::EFI/rouge/cannot-start.efi")
        files = {"loader/loader.conf": "timeout 0\n"}
        for name, fields in entries.items():
            if name == WORDS:
                files[name] = fields
            else:
                files["loader/entries/" + name] = "".join("%s %s\n" % f for f in fields)
        for path, text in files.items():
            here = os.path.join(self.dir, os.path.basename(path))
            with open(here, "w") as f:
                f.write(text)
            self.mtools("mcopy", here, "::" + path)
            os.unlink(here)

    def enroll(self, keys):
        """Our test PK, KEK and db in the firmware's store, Secure Boot on."""
        with open(os.path.join(keys, "guid")) as f:
            guid = f.read().strip()
        command = ["virt-fw-vars", "--inplace", self.vars, "--sb"]
        for option, name in (("--set-pk", "PK"), ("--add-kek", "KEK"), ("--add-db", "db")):
            command += [option, guid, os.path.join(keys, name + ".crt")]
        subprocess.run(command, check=True, capture_output=True)

    def set_variables(self, variables):
        spec = os.path.join(self.dir, "set.json")
        with open(spec, "w") as f:
            json.dump({"version": 2, "variables": [
                {"name": n, "guid": g, "attr": 7 if g == OURS else 3, "data": v.hex()}
                for n, g, v in variables]}, f)
        subprocess.run(["virt-fw-vars", "--inplace", self.vars, "--set-json", spec],
                       check=True, capture_output=True)

    def variable(self, name):
        out = os.path.join(self.dir, "vars.json")
        subprocess.run(["virt-fw-vars", "-i", self.vars, "--output-json", out],
                       check=True, capture_output=True)
        with open(out) as f:
            for v in json.load(f)["variables"]:
                if v["name"] == name and v["guid"] == OURS:
                    return bytes.fromhex(v["data"]).decode()
        return None

    def start(self, size):
        kvm = os.access("/dev/kvm", os.R_OK | os.W_OK) and os.uname().machine == self.args.arch
        machine = {"x86_64": "q35", "aarch64": "virt"}[self.args.arch]
        video = {"x86_64": "VGA,vgamem_mb=64,edid=on", "aarch64": "virtio-gpu-pci"}[self.args.arch]
        sock = os.path.join(self.dir, "qmp")
        if self.args.keys:
            # The variable store is protected by SMM.
            machine += ",smm=on"
            secure = ["-global", "driver=cfi.pflash01,property=secure,value=on",
                      "-global", "ICH9-LPC.disable_s3=1"]
        else:
            secure = []
        self.process = subprocess.Popen(
            ["qemu-system-" + self.args.arch, "-machine", machine,
             "-accel", "kvm" if kvm else "tcg", "-cpu", "host" if kvm else "max", "-m", "256",
             *secure,
             "-drive", "if=pflash,format=raw,readonly=on,file=" + self.args.code,
             "-drive", "if=pflash,format=raw,file=" + self.vars,
             "-drive", "if=none,id=esp,format=raw,file=" + self.disk,
             "-device", "virtio-blk-pci,drive=esp,bootindex=0",
             "-vga", "none",
             *(["-device", "%s,xres=%d,yres=%d" % ((video,) + size)] if size else []),
             "-device", "qemu-xhci", "-device", "usb-kbd",
             "-display", "none", "-nic", "none", "-serial", "file:" + self.serial,
             "-qmp", "unix:%s,server=on,wait=off" % os.path.relpath(sock)],
            stdout=subprocess.DEVNULL, stderr=open(os.path.join(self.dir, "qemu.log"), "wb"))
        for _ in range(100):
            if os.path.exists(sock):
                break
            time.sleep(0.1)
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(os.path.relpath(sock))
        self.replies = self.socket.makefile()
        self.replies.readline()
        self.qmp("qmp_capabilities")

    def qmp(self, command, **arguments):
        self.socket.sendall(json.dumps({"execute": command, "arguments": arguments}).encode() + b"\n")
        while True:
            reply = json.loads(self.replies.readline())
            if "error" in reply:
                raise SystemExit("QMP %s: %s" % (command, reply["error"]))
            if "return" in reply:
                return reply["return"]

    def key(self, qcode):
        self.qmp("send-key", keys=[{"type": "qcode", "data": qcode}])
        time.sleep(0.5)

    def text(self):
        """The serial console without its terminal control sequences."""
        try:
            with open(self.serial, "rb") as f:
                raw = f.read().decode("utf-8", "replace")
        except FileNotFoundError:
            return ""
        return re.sub(r"\x1b\[[0-9;?=]*[A-Za-z]", "\n", raw).replace("\r", "")

    def wait_for(self, needle, times=1, limit=180):
        end = time.time() + limit
        while time.time() < end:
            if self.text().count(needle) >= times:
                return True
            if self.process.poll() is not None:
                break
            time.sleep(0.5)
        print(self.text()[-2000:])
        check("the console shows %r (%d)" % (needle, times), False)

    def shows(self, screen, code, earlier=True):
        lines = words(screen, code, earlier)
        self.wait_for(lines[-1])
        text, at = self.text(), 0
        for line in lines:
            at = text.find(line, at)
            check("shows %r, in order" % line, at >= 0)
            at += len(line)

    def dump(self):
        """The screen now: width, height, its RGB bytes."""
        ppm = os.path.join(self.dir, "screen.ppm")
        self.qmp("screendump", filename=os.path.abspath(ppm))
        with open(ppm, "rb") as f:
            data = f.read()
        os.unlink(ppm)
        head = re.match(rb"P6\n(\d+) (\d+)\n255\n", data)
        return int(head.group(1)), int(head.group(2)), data[head.end():]

    def drawn(self, limit=180):
        """Waits until our screen is drawn and stays the same."""
        end, before = time.time() + limit, None
        while time.time() < end:
            time.sleep(1.5)
            now = self.dump()
            if now == before and bar(now):
                return now
            before = now
        check("the screen is drawn", False)

    def picture(self, name):
        width, height, pixels = self.drawn()
        rows = b"".join(b"\0" + pixels[y * width * 3:(y + 1) * width * 3] for y in range(height))

        def chunk(kind, body):
            return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

        png = os.path.join(self.args.out, name + ".png")
        with open(png, "wb") as f:
            f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
                    + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))
        return png, (width, height)

    def off(self, limit):
        try:
            self.process.wait(limit)
            return True
        except subprocess.TimeoutExpired:
            return False

    def stop(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()


BAR = bytes((234, 234, 236))


def bar(screen):
    """The first row of the bar behind the chosen line, or None: a row with a
    long unbroken run of its colour, which no letter has."""
    width, height, pixels = screen
    run = BAR * (width // 10)
    for y in range(height):
        if run in pixels[y * width * 3:(y + 1) * width * 3]:
            return y


def margins(screen):
    """What is left black around everything drawn: left, right, top, bottom."""
    width, height, pixels = screen
    black = bytes(width * 3)
    rows = [y for y in range(height) if pixels[y * width * 3:(y + 1) * width * 3] != black]
    left, right = width, 0
    for y in rows:
        line = pixels[y * width * 3:(y + 1) * width * 3]
        left = min(left, (len(line) - len(line.lstrip(b"\0"))) // 3)
        right = max(right, (len(line.rstrip(b"\0")) + 2) // 3)
    return left, width - right, rows[0], height - rows[-1] - 1


WORDS = "EFI/rouge/cannot-start.words"


def screen_entry(*options):
    """What the screen is told (the loader lists it by itself): the words
    file, as the installer writes it."""
    return {WORDS: " ".join(options) + "\n"} if options else {}


def version_entry(number, version, *options, spent=True):
    """A version with no try left (spent), or a good one, as bootc names it. It starts our program,
    so that the console says which one the loader took: the words of an
    installation for the one marked so."""
    fields = [("title", "Rouge " + version), ("version", version),
              ("sort-key", "bootc-rouge-%d" % number), ("efi", "/EFI/rouge/cannot-start.efi")]
    if options:
        fields.append(("options", " ".join(options)))
    return {"bootc_rouge-%s-%d%s.conf" % (version, 1 - number, "+0-3" if spent else ""): fields}


def two_versions(newest=(), earlier=()):
    return {**screen_entry(), **version_entry(0, NEWEST, *newest),
            **version_entry(1, EARLIER, *earlier)}


INSTALLATION = "The installation did not finish."
LAST = "and give the code "


def c1(args):
    """No version has a try left: the screen, its words and its record; then
    with a failure written down, the letter and version of that."""
    for name, variables, code in (("C1", None, "A-" + NEWEST),
                                  ("C1-failed", {"RougeStartFailed": "B " + EARLIER + " rouge-test-fail.service"}, "B-" + EARLIER)):
        m = Machine(args, name, two_versions(), variables, graphics=False)
        try:
            m.shows("cannot-start", code)
            check("the first choice is marked", "  > Try again" in m.text())
            time.sleep(1)
        finally:
            m.stop()
        check("written down: " + code, m.variable("RougeStartScreen") == "cannot-start " + code)
        check("the screen leaves the count of restarts at 2", m.variable("RougeStartRetries") == "2")


def c2(args):
    """With graphics, at five sizes: the block is in the middle, a bar marks
    the chosen line and moves, and a decoder reads the QR code."""
    for size in ((1024, 768), (1920, 1080), (2560, 1600), (3840, 2160), (768, 1024)):
        m = Machine(args, "C2-%dx%d" % size, two_versions(), size=size)
        try:
            png, got = m.picture("cannot-start-%dx%d" % size)
            first = m.drawn()
            m.key("down")
            moved = bar(m.drawn())
        finally:
            m.stop()
        check("the picture is %dx%d" % size, got == size)
        left, right, top, bottom = margins(first)
        check("in the middle: %d left, %d right, %d above, %d below" % (left, right, top, bottom),
              min(left, right, top, bottom) > size[1] // 50
              and abs(left - right) < size[0] // 10 and abs(top - bottom) < size[1] // 10)
        check("the bar moves down", moved > bar(first))
        read = subprocess.run(["zbarimg", "-q", "--raw", png], capture_output=True, text=True).stdout
        want = "https://%s?code=A-%s\n" % (address(), NEWEST)
        check("a decoder reads exactly %r, got %r" % (want, read), read == want)


def c7(args):
    """A version with a try left: the loader takes it, not the screen."""
    m = Machine(args, "C7", version_entry(0, NEWEST, "installation", spent=False), graphics=False)
    try:
        m.wait_for(INSTALLATION)
        check("the loader took the version", True)
    finally:
        m.stop()


def refused(args):
    """Under Secure Boot the program without its signature is not run."""
    m = Machine(argparse.Namespace(**{**vars(args), "program": args.unsigned}),
                "refused", screen_entry(), graphics=False)
    try:
        # The loader ran and tried: its own words.
        m.wait_for("Error loading")
        time.sleep(5)
        check("the unsigned program shows nothing", "could not start" not in m.text())
    finally:
        m.stop()


def choose(args, name, keys, marked):
    entries = two_versions(**{marked: ("installation",)})
    m = Machine(args, name, entries, graphics=False)
    try:
        m.wait_for(LAST)
        for k in keys:
            m.key(k)
        m.wait_for(INSTALLATION)
        check("the loader took the %s version" % marked, True)
    finally:
        m.stop()


def c3(args):
    """Try the earlier version: it is started, once."""
    choose(args, "C3", ["down", "ret"], "earlier")


def c4(args):
    """Try again: the newest version is started, once; arrows stop at the ends."""
    choose(args, "C4", ["down", "down", "down", "up", "up", "up", "ret"], "newest")


def c5(args):
    """One version: no earlier one is offered. Nothing pressed: it turns off,
    and a key starts the wait again."""
    entries = {**screen_entry("wait=20"), **version_entry(0, NEWEST)}
    m = Machine(args, "C5", entries, graphics=False)
    try:
        m.shows("cannot-start", "A-" + NEWEST, earlier=False)
        check("no earlier version is offered", "Try the earlier version" not in m.text())
        shown = time.time()
        time.sleep(12)
        m.key("up")
        pressed = time.time()
        check("it is still on %.0f s after it was shown" % (pressed + 14 - shown),
              not m.off(14))
        check("it turns itself off", m.off(30))
        check("not before 20 s after the key", time.time() - pressed >= 19)
    finally:
        m.stop()
    check("written down", m.variable("RougeStartScreen") == "cannot-start A-%s chose nothing" % NEWEST)


def c6(args):
    """An installation that did not finish: its words, no version, Turn off,
    as plain text and drawn."""
    for name, graphics in (("C6", False), ("C6-drawn", True)):
        m = Machine(args, name, screen_entry("installation"), size=(1920, 1080), graphics=graphics)
        try:
            if graphics:
                m.picture("installation-1920x1080")
            else:
                m.shows("installation", "E")
            m.key("down")
            m.key("ret")
            t0 = time.time()
            check("it turns off", m.off(60))
            print("  off after %.0f s" % (time.time() - t0))
        finally:
            m.stop()
        check("written down", m.variable("RougeStartScreen") == "installation E chose turn-off")


def main():
    tests = {"C1": c1, "C2": c2, "C3": c3, "C4": c4, "C5": c5, "C6": c6, "C7": c7}
    p = argparse.ArgumentParser()
    p.add_argument("--arch", required=True, choices=("x86_64", "aarch64"))
    for name in ("program", "loader", "code", "vars", "out"):
        p.add_argument("--" + name, required=True)
    p.add_argument("--keys")
    p.add_argument("--unsigned")
    p.add_argument("tests", nargs="*", choices=[[]] + list(tests))
    args = p.parse_args()
    if args.keys and (args.arch != "x86_64" or not args.unsigned):
        p.error("--keys is for x86_64 and needs --unsigned")
    os.makedirs(args.out, exist_ok=True)
    failed = []
    if args.unsigned:
        tests = {**tests, "refused": refused}
    for name in args.tests or tests:
        print("%s: %s" % (name, " ".join(tests[name].__doc__.split())), flush=True)
        t0 = time.time()
        try:
            tests[name](args)
            print("PASS %s (%.0f s)" % (name, time.time() - t0), flush=True)
        except SystemExit as e:
            print("FAIL %s: %s" % (name, e), flush=True)
            failed.append(name)
    sys.exit("failed: " + " ".join(failed) if failed else 0)


if __name__ == "__main__":
    main()
