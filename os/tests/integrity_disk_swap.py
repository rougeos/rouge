"""integrity_disk_swap.py: M2, swap on the disk (task T086). Part of
integrity.py."""
import base64
import hashlib
import os
import re
import shlex
import shutil

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402

TYPE = "BC2FDF53-86F8-4C70-8013-660B36E36A98"
USER = "m2"
PASSWORD = "m2-throwaway-words"

# In the guest: $1 the pattern's file (its 64 bytes are never on a command
# line). Writes 128 MiB of the pattern into memory that zswap may not take, has
# the kernel put it out, and says how many pages went to swap.
PRESS = r"""
import os, sys
mark = open(sys.argv[1], "rb").read()
group = "/sys/fs/cgroup" + open("/proc/self/cgroup").read().split("::")[1].strip()
open(group + "/memory.zswap.max", "w").write("0")
held = bytearray(mark * (128 * 1024 * 1024 // len(mark)))
out = lambda: int(dict(l.split() for l in open("/proc/vmstat"))["pswpout"])
before = out()
try:
    os.write(os.open(group + "/memory.reclaim", os.O_WRONLY), b"160M")
except OSError:
    pass  # less than asked: the figure says how much
os.sync()
print("pswpout=%d" % (out() - before), flush=True)
"""

# In the guest, where the machine area keeps them over a start: stands-in for
# one command of the service each, put first on its PATH by a drop-in.
# $1 the command, $2 what it does where the words name $3, after or instead.
HOOK = r"""
import os, shutil, sys
name, body = sys.argv[1], sys.argv[2]
real = shutil.which(name)
os.makedirs("/var/lib/rouge/machine/m2-hook", exist_ok=True)
with open("/var/lib/rouge/machine/m2-hook/" + name, "w") as f:
    f.write("#!/bin/sh\n" + body.replace("REAL", real) + "\n")
"""

# The drop-in that puts a stand-in in the service's way (the machine area is
# mounted noexec, so it is copied to /run first).
DROPIN = """[Unit]
After=rouge-machine-area.service
[Service]
Environment=PATH=/run/m2-bin:/usr/bin:/usr/sbin
ExecStartPre=/bin/sh -c 'mkdir -p /run/m2-bin && cp /var/lib/rouge/machine/m2-hook/* /run/m2-bin/ && chmod 755 /run/m2-bin/*'
"""

# How many times the pattern stands on the device $1, read past the cache.
SEARCH = r"""
import mmap, os, sys
mark = open(sys.argv[2], "rb").read()
fd = os.open(sys.argv[1], os.O_RDONLY | os.O_DIRECT)
block = mmap.mmap(-1, 1 << 20)
found = 0
while True:
    n = os.readv(fd, [block])
    if n <= 0:
        break
    at = block.find(mark, 0, n)
    while at >= 0:
        found += 1
        at = block.find(mark, at + len(mark), n)
print("found=%d" % found)
"""


def t_disk_swap():
    """M2: swap on the disk, behind its switch (T086)."""
    crit = ("with the switch off the swap partition of our type is not touched and zram is the swap; switched on, the "
            "only swap is that partition of the system's disk, under dm-crypt (aes-xts, 512 bits) with a key that nobody can read back, zswap is on, "
            "zram is no swap, and a partition of the same type on another disk keeps every byte; the units and the "
            "sessions that hold passwords have memory.swap.max 0; a pattern written to memory and put out to swap is "
            "not on the raw partition, before and after a restart (the same pattern put into a plain swap there by "
            "hand is found: the search works); with a file system on the partition, and with the partition gone, the "
            "computer starts with zram as before and says why in one line; the same with a partition that something "
            "holds open, with a table that is not the one in use, with two partitions of our type, with the service "
            "killed after the disk is on and with one that hangs (the start not held up), nothing of it left behind")
    ev, ok = [], True
    d = overlay("M2")
    sh("qemu-img", "resize", "-q", d, "+2G")
    other = os.path.join(A.work, "M2-other.raw")
    with open(other, "wb") as f:
        f.truncate(1 << 30)
    # A table with one partition of our type, and random bytes in it.
    sh("sh", "-c", f"printf 'label: gpt\\nstart=2048, size=1048576, type={TYPE}\\n' | sfdisk -q {other}")
    with open(other, "r+b") as f:
        f.seek(1 << 20)
        f.write(os.urandom(64 << 20))
    theirs = content(other)

    def step(name, good, text):
        nonlocal ok
        ok &= bool(good)
        ev.append(f"-- {name} ({'ok' if good else 'NOT OK'})\n{text.strip()[-1800:]}")

    extra = ["-drive", f"file={other},if=none,id=m2o,format=raw", "-device", "virtio-blk-pci,drive=m2o,serial=m2other"]
    # The TEST image's way to the switch (test/memory-tests.bst).
    on = ["-smbios", "type=11,value=io.systemd.credential.binary:rouge.test.disk-swap=" + base64.b64encode(b"1").decode()]
    code = vmtest.firmware_x86(True)[0]
    variables = os.path.join(A.work, "vars-M2.fd")
    shutil.copyfile(A.enrolled_vars, variables)
    v, starts = None, 0

    def start(switched, dropin=None):
        """The machine started anew, with its disks and its security chip."""
        nonlocal v, starts
        if v:
            v.poweroff()
            v.stop()
        starts += 1
        more = list(on if switched else [])
        for unit in ("rouge-disk-swap.service",) if dropin else ():
            more += ["-smbios", f"type=11,value=io.systemd.credential.binary:systemd.unit-dropin.{unit}="
                     + base64.b64encode(dropin.encode()).decode()]
        # discard=unmap: a discard by the guest is really done.
        v = vmtest.VM(d, os.path.join(A.out, f"serial-M2-{starts}.log"), vars_file=variables, code=code, secure_boot=True,
                      tpm_dir=os.path.join(A.work, "tpm-M2"), memory=4096, extra_args=extra + more,
                      drive_opts=",discard=unmap")
        v.start()
        v.login(600)
        tools()

    try:

        def run(cmd, timeout=180):
            return v.run(cmd, timeout=timeout)[1].replace("\r", "")

        def tools():
            run("mkdir -p /run/m2")
            for name, body in (("press", PRESS), ("search", SEARCH), ("hook", HOOK)):
                local = os.path.join(A.work, f"m2-{name}.py")
                with open(local, "w") as f:
                    f.write(body)
                push_file(v, local, f"/run/m2/{name}.py")
            # The same pattern over every start: the search after one looks
            # for what was written before it.
            run("test -s /var/lib/rouge/machine/m2-mark || head -c 48 /dev/urandom | base64 -w0 | head -c 64 "
                "> /var/lib/rouge/machine/m2-mark")

        def settled():
            run("for i in $(seq 100); do systemctl list-jobs --no-legend | grep -q rouge-disk-swap || break; sleep 1; done", timeout=200)

        def state():
            settled()
            return run("echo SWAPS; tail -n +2 /proc/swaps; echo ZSWAP=$(cat /sys/module/zswap/parameters/enabled); "
                       "journalctl -b -o cat --no-pager | grep -E '^rouge-(zram-setup|disk-swap): ' | tail -6; "
                       "systemctl is-system-running; systemctl --failed --plain --no-legend")

        def left():
            """What of a run that did not finish is still there."""
            return run("echo LEFT=$(ls /dev/mapper/rouge-swap /run/rouge-swap-header /run/systemd/system/*/50-rouge-no-swap.conf "
                       "2>/dev/null)")

        def clean(text):
            return zram_only(text) and re.search(r"LEFT=[ \t]*$", text, re.M)

        def hook(name, body):
            run(f"python3 -I /run/m2/hook.py {name} {shlex.quote(body)}")

        def by_hand(body=None):
            """The service started by hand, on a machine started with the switch
            off, with a stand-in in its way."""
            run("rm -rf /var/lib/rouge/machine/m2-hook /run/m2-bin")
            if body:
                hook(*body)
                local = os.path.join(A.work, "m2-dropin.conf")
                with open(local, "w") as f:
                    f.write(DROPIN)
                run("mkdir -p /run/systemd/system/rouge-disk-swap.service.d")
                push_file(v, local, "/run/systemd/system/rouge-disk-swap.service.d/60-m2.conf")
            run("mkdir -p /etc/rouge && touch /etc/rouge/disk-swap && systemctl daemon-reload && "
                "systemctl start rouge-disk-swap.service", timeout=200)

        def raw():
            """The partition's first 64 MiB, read past the cache."""
            return run(f"sync; dd if={part} bs=1M count=64 iflag=direct status=none | sha256sum").split()[-2]

        def zram_only(text):
            swaps = text.split("SWAPS\n")[1].split("ZSWAP=")[0].split()
            return swaps[:1] == ["/dev/zram0"] and sum(w.startswith("/dev/") for w in swaps) == 1 and "ZSWAP=N" in text

        def press():
            return run("sysctl -qw vm.swappiness=200; systemd-run -q --scope -p MemorySwapMax=infinity "
                       "python3 -I /run/m2/press.py /var/lib/rouge/machine/m2-mark; sysctl -qw vm.swappiness=100")

        def search():
            return run(f"sync; python3 -I /run/m2/search.py {part} /var/lib/rouge/machine/m2-mark")

        def figure(text, name):
            found = re.findall(rf"{name}=(\d+)", text)
            return int(found[-1]) if found else -1

        start(False)
        out = run("r=$(readlink -f $(findmnt -nvo SOURCE /sysroot)); disk=/dev/$(lsblk -ndo PKNAME $r); "
                  f"sfdisk --relocate gpt-bak-std $disk >/dev/null 2>&1; echo ',,{TYPE}' | sfdisk -q --append --no-reread --force $disk; "
                  "partx -u $disk; udevadm settle; echo DISK=$disk; "
                  f"echo PART=$(lsblk -lnpo NAME,PARTTYPE $disk | awk 'tolower($2)==\"{TYPE.lower()}\" {{print $1}}'); "
                  "echo OTHER=$(readlink -f /dev/disk/by-id/virtio-m2other)")
        disk = re.findall(r"DISK=(/dev/\w+)", out)[-1]
        found = re.findall(r"PART=(/dev/\w+)", out)
        if not found:
            record("M2", "swap on the disk", crit, False, "no partition could be made:\n" + out)
            return
        part = found[-1]

        # Off: as every image today.
        run(f"head -c 32M /dev/urandom > {part}; sync")
        before = run(f"sha256sum {part}")
        start(False)
        s, after = state(), run(f"sha256sum {part}")
        # And nothing is held out of zram that was not before.
        off = run("systemctl show -P MemorySwapMax user-849.slice rouge-greeter.service rouge-machine-area.service")
        step("switch off: zram, the partition as it was", zram_only(s) and before.split()[0] in after
             and off.split() == ["infinity"] * 3 and "rouge-disk-swap:" not in s, s + after + off)

        start(True)
        s = state()
        t = run("dmsetup table rouge-swap; echo UNDER=$(ls /sys/block/$(basename $(readlink -f /dev/mapper/rouge-swap))/slaves); "
                "cryptsetup status rouge-swap")
        swaps = s.split("SWAPS\n")[1].split("ZSWAP=")[0].split()
        z = run("echo ZRAM0=$(cat /sys/block/zram0/disksize)")
        dm = run("readlink -f /dev/mapper/rouge-swap").split()[-1]
        step("switch on: swap on our partition, encrypted, no zram",
             [w for w in swaps if w.startswith("/dev/")] == [dm] and "ZSWAP=Y" in s and "crypt aes-xts-plain64" in t
             and f"UNDER={os.path.basename(part)}" in t and re.search(r"cipher:\s+aes-xts-plain64", t)
             and re.search(r"keysize:\s+512", t) and not re.search(r"rouge-(disk-swap|zram-setup)\.service +loaded +failed", s) and "ZRAM0=0" in z, s + t + z)

        # The key is the kernel's: not even root reads it back.
        k = run("cat /sys/kernel/security/lockdown; dmsetup table --showkeys rouge-swap | awk '{print \"key=\" substr($5,1,7)}'; "
                "ls /run/rouge-swap-header 2>&1")
        step("the key cannot be read back", "key=:64:log" in k and "No such file" in k, k)

        # What holds passwords or keys, as systemd has it and as the kernel
        # does for the processes that run.
        run(f"NEWPASSWORD={PASSWORD} rouge-accounts create {USER} --size 1G; PASSWORD={PASSWORD} rouge-accounts signin {USER}; "
            f"rouge-session start {USER}", timeout=600)
        units = ("rouge-accounts.service rouge-accounts-ending@x.service rouge-greeter.service "
                 "rouge-setup-first.service rouge-setup-screen.service rouge-machine-area.service "
                 "polkit-agent-helper@x.service getty@tty9.service serial-getty@ttyS9.service user-849.slice user-855.slice")
        u = run(f"for u in {units}; do echo \"$u $(systemctl show -P MemorySwapMax $u)\"; done")
        listed = re.findall(r"^(\S+@?\S*\.(?:service|slice)) (\S+)$", u, re.M)
        # The kernel's figure: a 0 somewhere on the way from the group up.
        # Every session's scope, as the kernel has it: the serial login's, the
        # person's.
        sc = run("for f in /sys/fs/cgroup/user.slice/user-*.slice/session-*.scope/memory.swap.max; do echo \"SCOPE=$(cat $f)\"; done")
        scopes = re.findall(r"^SCOPE=(\S+)", sc, re.M)
        g = run("shut() { g=/sys/fs/cgroup$(cut -d: -f3 /proc/$1/cgroup); while [ $g != /sys/fs/cgroup ]; do "
                "[ \"$(cat $g/memory.swap.max 2>/dev/null)\" = 0 ] && { echo yes; return; }; g=${g%/*}; done; echo no; }; "
                "echo account=$(shut $(systemctl show -P MainPID rouge-accounts.service)); "
                f"c=$(pgrep -u {USER} -f rouge-compositor | head -1); echo session=$([ -n \"$c\" ] && shut $c || echo none); "
                "for p in $(pgrep -u rouge-greeter); do echo greeter=$(shut $p); done; "
                f"s=$(systemctl --user -M {USER}@.host show -P MemorySwapMax rouge-secrets.service); echo secrets=$s")
        step("no swap for what holds passwords",
             len(listed) == 11 and all(x == "0" for _, x in listed) and "account=yes" in g and "session=yes" in g
             and "greeter=no" not in g and "secrets=0" in g and len(scopes) >= 2 and set(scopes) == {"0"}, u + sc + g)

        p = press()
        f = search()
        step("put out to swap, not to be read on the partition",
             figure(p, "pswpout") > 16000 and figure(f, "found") == 0, p + f)

        # After a restart, with nothing writing there anew.
        start(False)
        s, f = state(), search()
        step("after a restart nothing of it can be read", figure(f, "found") == 0 and zram_only(s), s + f)
        # The next start takes the partition again, with what the last one
        # wrote still on it.
        start(True)
        s = state()
        step("the next start takes the partition again", "/dev/dm-" in s and "zram0" not in s.split("ZSWAP=")[0] and "ZSWAP=Y" in s, s)
        start(False)
        # The control: the same, into a plain swap there.
        run(f"swapoff /dev/zram0 && mkswap -q {part} && swapon {part}")
        p = press()
        f = search()
        step("control: a plain swap there shows the pattern", figure(p, "pswpout") > 16000 and figure(f, "found") > 0, p + f)
        run(f"swapoff {part}")

        # The partition empty again, as an installation makes it.
        run(f"wipefs -aq {part}; sync")

        # A run killed once the disk is on: zram, and nothing of the run.
        start(False)
        by_hand(("swapon", 'REAL "$@"; case "$*" in *rouge-swap*) kill -9 $PPID ;; esac'))
        s, l = state(), left()
        m = run("echo MAX=$(systemctl show -P MemorySwapMax user-849.slice) "
                "RESULT=$(systemctl show -P Result rouge-disk-swap.service)")
        step("killed after swapon: zram, nothing left",
             clean(s + l) and "MAX=infinity" in m and "RESULT=signal" in m, s + l + m)

        # A run that hangs, at a start: the start goes on without it, zram is
        # the swap, and the time limit ends it with nothing left.
        hook("swapon", 'case "$*" in *rouge-swap*) exec sleep 1000 ;; esac; exec REAL "$@"')
        start(True, DROPIN)
        during = run("echo NOW=$(systemctl is-active multi-user.target),$(systemctl is-active rouge-disk-swap.service); "
                     "tail -n +2 /proc/swaps")
        s, l = state(), left()
        t = run("echo T=$(systemctl show -P ActiveEnterTimestampMonotonic multi-user.target),"
                "$(systemctl show -P InactiveEnterTimestampMonotonic rouge-disk-swap.service) "
                "RESULT=$(systemctl show -P Result rouge-disk-swap.service)")
        times = re.findall(r"T=(\d+),(\d+)", t)
        step("hangs: the start is not held up, zram, nothing left",
             "/dev/zram0" in during and times and 0 < int(times[-1][0]) < int(times[-1][1]) and clean(s + l)
             and "RESULT=timeout" in t, during + s + l + t)
        run("rm -rf /var/lib/rouge/machine/m2-hook")

        # Something holds the partition open, with no signature to see: a plain
        # mapping with data in it.
        start(False)
        run(f"head -c 64M /dev/urandom > {part}; sync; head -c 32 /dev/urandom > /run/m2/plain.key; "
            f"cryptsetup open -q --type plain --cipher aes-xts-plain64 --key-size 256 --key-file /run/m2/plain.key {part} m2-held && "
            "head -c 32M /dev/urandom > /dev/mapper/m2-held; sync")
        was = raw()
        by_hand()
        s, l, now = state(), left(), raw()
        step("held open by another mapping: zram, untouched", clean(s + l) and was == now and "is in use" in s,
             s + l + f"{was} {now}")
        run("cryptsetup close m2-held")

        # The table on the disk is not the one the kernel works from.
        start(False)
        number = re.findall(r"(\d+)$", part)[0]
        was = raw()
        # (resizepart tells the kernel and leaves the table as it is.)
        t = run(f"resizepart {disk} {number} 1843200; echo TABLE=$(partx --show --noheadings --output SECTORS --nr {number} {disk}) "
                f"KERNEL=$(cat /sys/class/block/{os.path.basename(part)}/size)")
        by_hand()
        s, l, now = state(), left(), raw()
        step("a table that is not the one in use: zram, untouched",
             re.search(r"TABLE=(\d+) KERNEL=(?!\1\b)\d+", t) and clean(s + l) and was == now and "not the one in use" in s,
             t + s + l + f"{was} {now}")

        # Two of our type (the table is read by the kernel again at this
        # start), and the second cannot be asked about by itself.
        start(False)
        run(f"echo ', 900M' | sfdisk -q --no-reread --force -N {number} {disk}; partx -u {disk}; udevadm settle")
        run(f"echo ',600M,{TYPE}' | sfdisk -q --append --no-reread --force {disk}; partx -u {disk}; udevadm settle")
        two = run(f"echo PARTS=$(lsblk -lnpo NAME,PARTTYPE {disk} | awk 'tolower($2)==\"{TYPE.lower()}\" {{print $1}}')")
        parts = re.findall(r"PARTS=(.*)", two)[-1].split()
        if len(parts) == 2:
            second = re.findall(r"(\d+)$", parts[1])[0]
            was = raw()
            by_hand(("partx", f'case "$*" in *"--nr {second} "*) exit 1 ;; esac; exec REAL "$@"'))
            s, l, now = state(), left(), raw()
            step("two partitions of our type: zram, untouched",
                 clean(s + l) and was == now and "2 swap partitions of ours" in s, two + s + l + f"{was} {now}")
            run(f"sfdisk -q --delete --no-reread --force {disk} {second}; sync")
        else:
            step("two partitions of our type: zram, untouched", False, "no second partition: " + two)

        # The partition's first MiB, read past the cache: what is written
        # through the mapping does not show in the partition's own pages.
        first = f"dd if={part} bs=1M count=1 iflag=direct status=none | sha256sum"
        run(f"mkfs.ext4 -qF {part}; sync")
        held = run(first)
        start(True)
        s, now = state(), run(first)
        step("a partition that holds something: zram, one line, untouched",
             zram_only(s) and "not empty (ext4)" in s and held.split()[-2] in now, s + now)

        # Two file systems' signatures: blkid cannot choose, says nothing and
        # ends as for an empty partition.
        a = run(f"truncate -s 64M /run/m2/fat && mkfs.vfat /run/m2/fat >/dev/null && dd if=/run/m2/fat of={part} bs=512 "
                f"count=1 conv=notrunc status=none; sync; blkid -p -u filesystem,raid,crypto -o value -s TYPE {part}; echo blkid=$?; "
                f"{first}")
        start(True)
        s, now = state(), run(first)
        step("two signatures at once: zram, untouched",
             "blkid=2" in a and zram_only(s) and "not empty" in s and a.split()[-2] in now, a + s + now)

        run(f"sfdisk -q --delete --no-reread --force {disk} {re.findall(r'(\d+)$', part)[0]}; sync")
        start(True)
        s = state()
        step("no partition: zram, one line", zram_only(s) and "0 swap partitions of ours" in s, s)
        v.poweroff()
    finally:
        if v:
            v.stop()
    now = content(other)
    step("the other disk keeps every byte", now == theirs, f"{theirs} before, {now} after")
    record("M2", "swap on the disk: ours alone, encrypted, behind a switch; else zram", crit, ok,
           "\n".join(ev))


def content(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 22), b""):
            h.update(chunk)
    return h.hexdigest()
