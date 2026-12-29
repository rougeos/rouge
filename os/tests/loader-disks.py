#!/usr/bin/env python3
"""Our boot loader and a Windows on another disk (T2493), in a virtual machine
with two disks, x86_64, without Secure Boot.

    python3 -I os/tests/loader-disks.py LOADER.efi WORKFOLDER

LOADER.efi: our systemd-boot as the image under test holds it
(os/elements/rouge/start-up-loader.bst); integrity.yml runs this once a run.
Both "systems" are
small EFI programs made here: each says its name and the number of the
firmware's entry that started it, then switches the machine off. The entry for
Windows is made by the firmware's own shell, as an installer of Windows would
have made it. Needs qemu-system-x86_64, OVMF, mkfs.vfat, mtools, sfdisk,
clang and lld-link.
"""
import hashlib
import os
import re
import shutil
import subprocess
import sys
import threading
import time

OVMF = "/usr/share/OVMF/OVMF_{}_4M.fd"
ESP_TYPE = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B"
MIB = 1 << 20
ESP_MIB = 64
WINDOWS = "EFI/Microsoft/Boot/bootmgfw.efi"

# The firmware's tables by their offsets, so that no header is needed.
PROGRAM = r"""
typedef unsigned long long u64;
typedef unsigned short c16;
struct guid { unsigned a; unsigned short b, c; unsigned char d[8]; };
static const struct guid global = {0x8be4df61, 0x93ca, 0x11d2, {0xaa, 0x0d, 0x00, 0xe0, 0x98, 0x03, 0x2b, 0x8c}};
typedef u64 (*output_t)(void *, const c16 *);
typedef u64 (*get_t)(const c16 *, const struct guid *, unsigned *, u64 *, void *);
typedef void (*reset_t)(int, u64, u64, void *);
u64 efi_main(void *image, char *table) {
    void *out = *(void **) (table + 64);
    char *runtime = *(char **) (table + 88);
    unsigned short current = 0xffff;
    u64 size = sizeof(current);
    static c16 line[] = u"\r\nSTAND-IN " NAME u" entry=0000\r\n";
    (*(get_t *) (runtime + 72))(u"BootCurrent", &global, 0, &size, &current);
    for (int i = 0; i < 4; i++)
        line[sizeof(line) / 2 - 4 - i] = u"0123456789ABCDEF"[(current >> (4 * i)) & 15];
    (*(output_t *) ((char *) out + 8))(out, line);
    (*(reset_t *) (runtime + 104))(2, 0, 0, 0);
    return 0;
}
"""

SHELL_SCRIPT = r"""@echo -off
for %i in 0 1 2 3
  if exist FS%i:\EFI\Microsoft\Boot\bootmgfw.efi then
    bcfg boot add 99 FS%i:\EFI\Microsoft\Boot\bootmgfw.efi "Windows Boot Manager"
  endif
endfor
echo SETUP-DONE
reset -s
"""


def run(*args, **kw):
    return subprocess.run(args, check=True, **kw)


class Disk:
    """One disk with one start-up partition, filled from outside."""

    def __init__(self, work, name):
        self.path = f"{work}/{name}.img"
        self.part = f"{work}/{name}.esp"
        with open(self.part, "wb") as f:
            f.truncate(ESP_MIB * MIB)
        run("mkfs.vfat", "-F", "32", self.part, stdout=subprocess.DEVNULL)
        with open(self.path, "wb") as f:
            f.truncate((ESP_MIB + 2) * MIB)
        run("sfdisk", "-q", self.path, input=f"label: gpt\nstart=2048, size={ESP_MIB * 2048}, type={ESP_TYPE}\n",
            text=True)
        self.write()

    def write(self):
        with open(self.path, "r+b") as disk, open(self.part, "rb") as part:
            disk.seek(MIB)
            shutil.copyfileobj(part, disk)

    def read(self):
        """Takes back what the virtual machine wrote there."""
        with open(self.path, "rb") as disk, open(self.part, "wb") as part:
            disk.seek(MIB)
            part.write(disk.read(ESP_MIB * MIB))

    def put(self, source, to):
        self.read()
        parts = to.split("/")[:-1]
        for n in range(len(parts)):
            subprocess.run(["mmd", "-i", self.part, "-D", "s", "::" + "/".join(parts[:n + 1])],
                           stdin=subprocess.DEVNULL, capture_output=True)
        run("mcopy", "-o", "-i", self.part, source, "::" + to)
        self.write()

    def remove(self, path):
        self.read()
        run("mdel", "-i", self.part, "::" + path)
        self.write()

    def digest(self):
        with open(self.path, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()


class Machine:
    def __init__(self, work):
        self.work = work
        self.vars = f"{work}/vars.fd"
        shutil.copy(OVMF.format("VARS"), self.vars)

    def start(self, disks, keys=(), limit=90):
        """What the screen showed until the machine switched itself off. keys:
        (what to wait for, what to type then)."""
        args = ["qemu-system-x86_64", "-machine", "q35", "-m", "256", "-nic", "none", "-display", "none",
                "-serial", "stdio", "-monitor", "none",
                "-drive", f"if=pflash,format=raw,readonly=on,file={OVMF.format('CODE')}",
                "-drive", f"if=pflash,format=raw,file={self.vars}"]
        if os.access("/dev/kvm", os.W_OK):
            args += ["-enable-kvm", "-cpu", "host"]
        for disk in disks:
            args += ["-drive", f"if=virtio,format=raw,file={disk.path}"]
        p = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        seen = bytearray()

        def reader():
            while chunk := p.stdout.read1(4096):
                seen.extend(chunk)

        t = threading.Thread(target=reader, daemon=True)
        t.start()
        end = time.monotonic() + limit
        todo = list(keys)
        while p.poll() is None and time.monotonic() < end:
            if todo and todo[0][0].encode() in seen:
                time.sleep(0.5)
                for key in todo.pop(0)[1]:
                    p.stdin.write(key)
                    p.stdin.flush()
                    time.sleep(0.4)
            time.sleep(0.1)
        off = p.poll() is not None
        if not off:
            p.kill()
        p.wait()
        t.join(5)
        text = re.sub(r"\x1b\[[0-9;=?]*[A-Za-z]", "\n", seen.decode("utf-8", "replace"))
        if not off:
            text += "\nSTILL-ON"
        return text


def started(text):
    return re.findall(r"STAND-IN ([A-Z]+) entry=([0-9A-F]{4})", text)


failed = []


def check(name, good, text=""):
    print(("ok   " if good else "FAIL ") + name)
    if not good:
        failed.append(name)
        print("\n".join(line for line in text.splitlines() if line.strip())[-3000:])


def main():
    loader, work = sys.argv[1], os.path.abspath(sys.argv[2])
    os.makedirs(work, exist_ok=True)
    program = {}
    for name in ("OURS", "WINDOWS", "OTHER"):
        with open(f"{work}/{name}.c", "w") as f:
            f.write(PROGRAM)
        run("clang", "-target", "x86_64-unknown-windows", "-ffreestanding", "-fshort-wchar", "-mno-red-zone",
            "-fno-stack-protector", f'-DNAME=u"{name}"', "-c", f"{work}/{name}.c", "-o", f"{work}/{name}.obj")
        program[name] = f"{work}/{name}.efi"
        run("lld-link", "/subsystem:efi_application", "/entry:efi_main", "/nodefaultlib",
            f"/out:{program[name]}", f"{work}/{name}.obj")
    with open(f"{work}/startup.nsh", "w", newline="\r\n") as f:
        f.write(SHELL_SCRIPT)
    with open(f"{work}/ours.conf", "w") as f:
        f.write("title Our stand-in\nefi /ours.efi\n")

    ours, other = Disk(work, "ours"), Disk(work, "other")
    machine = Machine(work)
    other.put(program["OTHER"], WINDOWS)
    ours.put(f"{work}/startup.nsh", "startup.nsh")
    text = machine.start([ours, other])
    check("set up: the firmware's shell made the entry for the Windows on the second disk", "SETUP-DONE" in text, text)
    ours.put(loader, "EFI/BOOT/BOOTX64.EFI")
    ours.put(program["OURS"], "ours.efi")
    ours.put(f"{work}/ours.conf", "loader/entries/ours.conf")
    before = other.digest()

    listed = "Windows Boot Manager"
    text = machine.start([ours, other])
    check("two disks: the list shows the Windows of the other one", listed in text, text)
    check("two disks, no key: our system starts", [s[0] for s in started(text)] == ["OURS"], text)
    mine = [s[1] for s in started(text)]

    pick = [("Our stand-in", [b"w", b"\r"])]
    text = machine.start([ours, other], pick)
    got = started(text)
    check("chosen: that Windows starts, by an entry of the firmware other than ours",
          [s[0] for s in got] == ["OTHER"] and [got[0][1]] != mine, text)

    text = machine.start([ours])
    check("the other disk taken out: no row, our system starts",
          listed not in text and [s[0] for s in started(text)] == ["OURS"], text)

    text = machine.start([ours, other], pick)
    check("the disk back: the row is back and starts it", [s[0] for s in started(text)] == ["OTHER"], text)
    check("nothing was written to the other disk", other.digest() == before)

    # A Windows beside our system as well: two rows, each starting its own.
    ours.put(program["WINDOWS"], WINDOWS)
    ours.put(f"{work}/startup.nsh", "startup.nsh")
    ours.remove("EFI/BOOT/BOOTX64.EFI")
    machine = Machine(work)
    text = machine.start([ours, other])
    check("set up again: an entry for each Windows", "SETUP-DONE" in text, text)
    ours.put(loader, "EFI/BOOT/BOOTX64.EFI")
    text = machine.start([ours, other], pick)
    check("two Windows: the one beside us is as before", [s[0] for s in started(text)] == ["WINDOWS"], text)
    check("two Windows: the other one is named apart", "(another disk)" in text, text)
    # Down from our own entry: the Windows beside us, then the other one.
    text = machine.start([ours, other], [("Our stand-in", [b"\x1b[B", b"\x1b[B", b"\r"])])
    check("two Windows: the other one starts from its row", [s[0] for s in started(text)] == ["OTHER"], text)

    # The disk is there and the firmware lists it, but Windows is gone from it.
    other.remove(WINDOWS)
    ours.remove(WINDOWS)
    text = machine.start([ours, other])
    check("Windows gone from the disk: no row", listed not in text and [s[0] for s in started(text)] == ["OURS"], text)

    print(f"{len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
