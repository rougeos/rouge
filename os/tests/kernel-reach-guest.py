#!/usr/bin/env python3
"""What a program without rights reaches of the kernel (os/files/hardening).

Run in the TEST image as a user that is not root. Prints key=value lines:

    uid        who it ran as
    dmesg      `dmesg`'s exit status, and `kmsg` what opening /dev/kmsg says:
               both must be refused
    control    a netlink family that is left on (WireGuard) was asked for, and
               its module, not there before, is there afterwards: asking does
               load modules here, so that the next lines are about the rule
    early      the modules below that were loaded before anything was asked
    loaded     the ones that are loaded after everything was asked: none
    no_module  the ones this kernel has no module for (nothing to prove)
"""
import errno
import os
import socket
import subprocess

# Each request, and the module the kernel would load for it.
MODULES = ["can", "bluetooth", "nfc", "qrtr", "rfcomm", "bnep", "hidp", "scsi_transport_iscsi", "crypto_user",
           "ip_vs", "nbd", "algif_aead", "algif_rng"]


def attempt(fn):
    try:
        fn()
        return "ok"
    except OSError as e:
        return errno.errorcode.get(e.errno, str(e.errno))


def open_socket(family, kind, protocol=0):
    return lambda: socket.socket(family, kind, protocol).close()


def pair(family, kind):
    return lambda: socket.socketpair(family, kind)


def cipher(kind, name):
    def fn():
        with socket.socket(socket.AF_ALG, socket.SOCK_SEQPACKET) as s:
            s.bind((kind, name))
    return fn


def loaded():
    return [m for m in MODULES if os.path.isdir(f"/sys/module/{m}")]


def modules_of_this_kernel():
    """The names in modules.dep, which the image's own aliases do not touch."""
    with open(f"/usr/lib/modules/{os.uname().release}/modules.dep") as f:
        return {os.path.basename(line.split(":")[0]).split(".ko")[0].replace("-", "_") for line in f}


print(f"uid={os.getuid()}")
r = subprocess.run(["dmesg"], capture_output=True)
print(f"dmesg={r.returncode}")
print(f"kmsg={attempt(lambda: os.close(os.open('/dev/kmsg', os.O_RDONLY | os.O_NONBLOCK)))}")
early = loaded()
print(f"early={' '.join(early)}")
control = os.path.isdir("/sys/module/wireguard")
subprocess.run(["genl", "ctrl", "get", "name", "wireguard"], capture_output=True)
print(f"control={'ok' if not control and os.path.isdir('/sys/module/wireguard') else 'no'}")
for family, kind, protocol in [(29, socket.SOCK_RAW, 1), (31, socket.SOCK_STREAM, 3), (31, socket.SOCK_RAW, 4),
                               (31, socket.SOCK_RAW, 6), (39, socket.SOCK_SEQPACKET, 0), (42, socket.SOCK_DGRAM, 0),
                               (socket.AF_NETLINK, socket.SOCK_RAW, 8), (socket.AF_NETLINK, socket.SOCK_RAW, 21)]:
    attempt(open_socket(family, kind, protocol))
attempt(pair(42, socket.SOCK_DGRAM))
for name in ("IPVS", "nbd", "nfc"):
    subprocess.run(["genl", "ctrl", "get", "name", name], capture_output=True)
attempt(cipher("aead", "gcm(aes)"))
attempt(cipher("rng", "stdrng"))
print(f"loaded={' '.join(m for m in loaded() if m not in early)}")
print(f"no_module={' '.join(m for m in MODULES if m not in modules_of_this_kernel())}")
