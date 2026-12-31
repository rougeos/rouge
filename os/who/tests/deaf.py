# A file system with one file, `a`, that stops answering at SIGUSR1: the stand-in for a disk that
# hangs (tests/real.rs). Run as root of a user and mount namespace of its own.
import ctypes, os, signal, struct, sys

folder, deaf = sys.argv[1], []
signal.signal(signal.SIGUSR1, lambda *_: deaf.append(1))
dev = os.open("/dev/fuse", os.O_RDWR)
libc = ctypes.CDLL(None, use_errno=True)
options = f"fd={dev},rootmode=40000,user_id=0,group_id=0".encode()
if libc.mount(b"deaf", folder.encode(), b"fuse", 0, options):
    sys.exit(f"mount: {os.strerror(ctypes.get_errno())}")
print("mounted", flush=True)


def attr(node):
    mode, size = (0o40755, 0) if node == 1 else (0o100644, 1)
    return struct.pack("<6Q10I", node, size, 0, 0, 0, 0, 0, 0, 0, mode, 1, 0, 0, 0, 4096, 0)


while True:
    request = os.read(dev, 1 << 17)
    _, opcode, unique, node = struct.unpack_from("<IIQQ", request)
    if deaf or opcode in (2, 36, 42):  # deaf, or forget and interrupt, which have no answer
        continue
    error, body = 0, b""
    if opcode == 26:  # init
        body = struct.pack("<4I2H2I2H8I", 7, 31, 0, 0, 12, 10, 4096, 1, 1, 0, *[0] * 8)
    elif opcode == 1 and request[40:].rstrip(b"\0") == b"a":  # lookup: not kept, so that a later one asks
        body = struct.pack("<4Q2I", 2, 0, 0, 0, 0, 0) + attr(2)
    elif opcode == 1:
        error = -2
    elif opcode == 3:  # getattr
        body = struct.pack("<Q2I", 0, 0, 0) + attr(node)
    elif opcode in (14, 27):  # open, opendir
        body = struct.pack("<QII", 1, 0, 0)
    elif opcode not in (18, 25, 29):  # release, flush, releasedir
        error = -38
    os.write(dev, struct.pack("<IiQ", 16 + len(body), error, unique) + body)
