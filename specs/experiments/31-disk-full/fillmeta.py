# Fill a btrfs file system's metadata: files with a large xattr each, until ENOSPC.
import os, sys
d = sys.argv[1]; os.makedirs(d, exist_ok=True)
v = b"x" * 3000
n = 0
try:
    while n < 2_000_000:
        p = f"{d}/{n}"
        fd = os.open(p, os.O_CREAT | os.O_WRONLY, 0o600); os.close(fd)
        os.setxattr(p, "user.fill", v)
        n += 1
except OSError as e:
    print(f"metadata fill stopped after {n} files: {e}")
