#!/usr/bin/env python3
"""fanotify attribution probe (spec 09 section 11 step 5), run as root.

  fanwatch.py probe PATH...          try each mark type on each path, report errno
  fanwatch.py watch MARKPATH OUT.tsv [--limited] [--slow]
        set the best mark that works, then log one line per event:
        mask, pid, cgroup id via pidfd (works after exit?), /proc cgroup at read
        time, directory path, name. Stops on SIGTERM.

Uses ctypes only: fanotify_init, fanotify_mark, open_by_handle_at, and the
PIDFD_GET_INFO ioctl (cgroup id of a process, also after it exited on new
kernels).
"""
import ctypes, ctypes.util, errno, fcntl, os, signal, struct, sys, time

libc = ctypes.CDLL(ctypes.util.find_library("c"), use_errno=True)
libc.fanotify_init.argtypes = [ctypes.c_uint, ctypes.c_uint]
libc.fanotify_mark.argtypes = [ctypes.c_int, ctypes.c_uint, ctypes.c_uint64, ctypes.c_int, ctypes.c_char_p]
libc.open_by_handle_at.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_int]

FAN_CLOEXEC, FAN_NONBLOCK, FAN_UNLIMITED_QUEUE = 0x1, 0x2, 0x10
FAN_REPORT_PIDFD, FAN_REPORT_FID, FAN_REPORT_DIR_FID, FAN_REPORT_NAME = 0x80, 0x200, 0x400, 0x800
FAN_REPORT_TARGET_FID = 0x1000
FAN_MODIFY, FAN_CLOSE_WRITE, FAN_MOVED_FROM, FAN_MOVED_TO = 0x2, 0x8, 0x40, 0x80
FAN_CREATE, FAN_DELETE, FAN_Q_OVERFLOW, FAN_ONDIR, FAN_RENAME = 0x100, 0x200, 0x4000, 0x40000000, 0x10000000
FAN_MARK_ADD, FAN_MARK_MOUNT, FAN_MARK_FILESYSTEM = 0x1, 0x10, 0x100
AT_FDCWD = -100
PIDFD_GET_INFO = 0xC040FF0B  # _IOWR(0xFF, 11, 64-byte struct pidfd_info)
PIDFD_INFO_CGROUPID, PIDFD_INFO_EXIT = 0x4, 0x8

DIRENT = FAN_CREATE | FAN_DELETE | FAN_MOVED_FROM | FAN_MOVED_TO | FAN_ONDIR
DATA = FAN_CLOSE_WRITE | FAN_MODIFY


def init(flags):
    fd = libc.fanotify_init(flags, os.O_RDONLY | os.O_LARGEFILE)
    if fd < 0:
        raise OSError(ctypes.get_errno(), "fanotify_init")
    return fd


def mark(fd, how, mask, path):
    r = libc.fanotify_mark(fd, FAN_MARK_ADD | how, mask, AT_FDCWD, path.encode())
    return 0 if r == 0 else ctypes.get_errno()


def probe(paths):
    fid = FAN_CLOEXEC | FAN_REPORT_DIR_FID | FAN_REPORT_NAME | FAN_REPORT_FID | FAN_REPORT_PIDFD
    for p in paths:
        st = os.stat(p)
        for name, how, flags, mask in [
            ("filesystem+fid (dirent+data)", FAN_MARK_FILESYSTEM, fid, DIRENT | DATA),
            ("mount+fid (dirent+data)", FAN_MARK_MOUNT, fid, DIRENT | DATA),
            ("mount+fid (data only)", FAN_MARK_MOUNT, fid, DATA),
            ("mount, fd mode (data only)", FAN_MARK_MOUNT, FAN_CLOEXEC | FAN_REPORT_PIDFD, DATA),
            ("inode+fid (dirent+data, dir only)", 0, fid, DIRENT | DATA | 0x08000000),
        ]:
            try:
                fd = init(flags)
            except OSError as e:
                print(f"{p}\t{name}\tinit {errno.errorcode[e.errno]}")
                continue
            e = mark(fd, how, mask, p)
            print(f"{p} (dev {st.st_dev})\t{name}\t{'OK' if e == 0 else errno.errorcode.get(e, e)}")
            os.close(fd)


def pidfd_cgroup(pidfd):
    buf = bytearray(64)
    struct.pack_into("Q", buf, 0, PIDFD_INFO_CGROUPID | PIDFD_INFO_EXIT)
    try:
        fcntl.ioctl(pidfd, PIDFD_GET_INFO, buf, True)
    except OSError as e:
        return f"ioctl-{errno.errorcode.get(e.errno, e.errno)}"
    m, cg = struct.unpack_from("QQ", buf, 0)
    return str(cg) if m & PIDFD_INFO_CGROUPID else "nocg"


def watch(markpath, out, limited, slow=0.0):
    flags = FAN_CLOEXEC | FAN_REPORT_DIR_FID | FAN_REPORT_NAME | FAN_REPORT_FID | FAN_REPORT_PIDFD
    if not limited:
        flags |= FAN_UNLIMITED_QUEUE
    fd = init(flags)
    how = "filesystem"
    if mark(fd, FAN_MARK_FILESYSTEM, DIRENT | DATA, markpath):
        how = "mount(data only)"
        e = mark(fd, FAN_MARK_MOUNT, DATA, markpath)
        if e:
            sys.exit(f"no mark possible: {errno.errorcode.get(e)}")
    mount_fd = os.open(markpath, os.O_RDONLY | os.O_DIRECTORY)
    dircache = {}
    stop = [False]
    signal.signal(signal.SIGTERM, lambda *a: stop.__setitem__(0, True))
    signal.signal(signal.SIGINT, lambda *a: stop.__setitem__(0, True))
    f = open(out, "w", buffering=1 << 20)
    f.write(f"# mark={how} on {markpath}\n")
    n = 0
    t0 = time.process_time()
    import select
    while not stop[0]:
        if not select.select([fd], [], [], 0.5)[0]:
            continue  # wake up regularly so SIGTERM ends the loop
        if slow:
            time.sleep(slow)  # simulate a reader that falls behind (overflow test)
        try:
            data = os.read(fd, 1 << 20)
        except InterruptedError:
            continue
        i = 0
        while i < len(data):
            ev_len, vers, _r, md_len, mask, efd, pid = struct.unpack_from("IBBHQii", data, i)
            j = i + md_len
            pidfd, dpath, name = -1, "", ""
            while j < i + ev_len:
                itype, _p, ilen = struct.unpack_from("BBH", data, j)
                if itype == 4:  # PIDFD
                    pidfd = struct.unpack_from("i", data, j + 4)[0]
                elif itype in (2, 6, 7):  # DFID_NAME, OLD_DFID_NAME, NEW_DFID_NAME
                    hb, ht = struct.unpack_from("Ii", data, j + 12)
                    handle = bytes(data[j + 12: j + 20 + hb])
                    rest = bytes(data[j + 20 + hb: j + ilen])
                    nm = rest.split(b"\0", 1)[0].decode(errors="replace")
                    if handle not in dircache:
                        hbuf = ctypes.create_string_buffer(handle)
                        dfd = libc.open_by_handle_at(mount_fd, hbuf, os.O_PATH)
                        if dfd >= 0:
                            dircache[handle] = os.readlink(f"/proc/self/fd/{dfd}")
                            os.close(dfd)
                        else:
                            dircache[handle] = "?"
                    if not dpath:
                        dpath, name = dircache[handle], nm
                j += ilen
            if mask & FAN_Q_OVERFLOW:
                f.write(f"OVERFLOW\t{pid}\t-\t-\t-\t-\n")
            else:
                try:
                    with open(f"/proc/{pid}/cgroup") as c:
                        proc_cg = c.read().strip().split("::", 1)[-1]
                except OSError:
                    proc_cg = "gone"
                cg = pidfd_cgroup(pidfd) if pidfd >= 0 else f"pidfd{pidfd}"
                f.write(f"{mask:#x}\t{pid}\t{cg}\t{proc_cg}\t{dpath}\t{name}\n")
            if pidfd >= 0:
                os.close(pidfd)
            n += 1
            i += ev_len
    cpu = time.process_time() - t0
    f.write(f"# events={n} cpu_seconds={cpu:.2f}\n")
    f.close()


if __name__ == "__main__":
    if sys.argv[1] == "probe":
        probe(sys.argv[2:])
    else:
        watch(sys.argv[2], sys.argv[3], "--limited" in sys.argv, 0.2 if "--slow" in sys.argv else 0.0)
