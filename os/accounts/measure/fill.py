# Trial only (T1482): writes SIZE bytes, each part handed on with sync_file_range and waited for,
# with no flush: what then waits in the outer cache is what a grow or a shrink meets.
import ctypes, os, sys

libc = ctypes.CDLL(None, use_errno=True)
libc.sync_file_range.argtypes = [ctypes.c_int, ctypes.c_int64, ctypes.c_int64, ctypes.c_uint]
path, size = sys.argv[1], int(sys.argv[2])
block = os.urandom(8 << 20)
fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
at = 0
while at < size:
    n = os.write(fd, block[: min(len(block), size - at)])
    assert not libc.sync_file_range(fd, at, n, 7)
    at += n
