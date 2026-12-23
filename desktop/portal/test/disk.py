"""A file system of this check's own that can answer slowly, or stop answering: what a dead network
folder is to a program. A few files in one folder, served through FUSE's protocol
(linux/fuse.h) from a thread; mounted by fusermount3, as a person may."""
import array, errno, os, socket, stat, struct, subprocess, threading, time

LOOKUP, FORGET, GETATTR, STATFS, INIT, OPENDIR, ACCESS, INTERRUPT, BATCH_FORGET = 1, 2, 3, 17, 26, 27, 34, 36, 42
NO_ANSWER = (FORGET, INTERRUPT, BATCH_FORGET)


class Disk:
    def __init__(self, path, names):
        self.path, self.names, self.delay, self.is_dead, self.waiting = path, [os.fsencode(name) for name in names], 0, False, []
        self.is_nameless = False
        path.mkdir(parents=True, exist_ok=True)
        ours, theirs = socket.socketpair()
        subprocess.run(["fusermount3", "-o", "fsname=check,default_permissions", "--", str(path)], pass_fds=[theirs.fileno()],
                       env={**os.environ, "_FUSE_COMMFD": str(theirs.fileno())}, check=True)
        _, passed, _, _ = ours.recvmsg(1, socket.CMSG_SPACE(4))
        self.device = array.array("i", passed[0][2])[0]
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                call = os.read(self.device, 1 << 20)
            except OSError as error:
                if error.errno in (errno.EINTR, errno.ENOENT):
                    continue
                return  # it is no longer mounted
            if self.is_dead:
                self.waiting.append(call)
            else:
                self.answer(call)

    def answer(self, call):
        _, kind, unique, node = struct.unpack_from("<IIQQ", call)
        if kind in NO_ANSWER:
            return
        error, body = self.reply(kind, node, call[40:])
        try:
            os.write(self.device, struct.pack("<IiQ", 16 + len(body), -error, unique) + body)
        except OSError:
            pass  # who asked has gone

    def reply(self, kind, node, data):
        if kind == INIT:
            _, _, ahead, _ = struct.unpack_from("<IIII", data)
            return 0, struct.pack("<IIIIHHIIHHII", 7, 31, ahead, 0, 16, 12, 1 << 17, 1, 32, 0, 0, 0) + bytes(24)
        if kind == GETATTR:
            return 0, struct.pack("<QII", 0, 0, 0) + self.attributes(node)
        if kind == LOOKUP:
            time.sleep(self.delay)
            if (name := data.split(b"\0")[0]) not in self.names:
                return errno.ENOENT, b""
            node = self.names.index(name) + 2
            return 0, struct.pack("<QQQQII", node, 0, 0, 1, 0, 0) + self.attributes(node)
        if kind == STATFS and self.is_nameless:
            return errno.EIO, b""
        if kind == STATFS:
            return 0, struct.pack("<QQQQQIIII", 0, 0, 0, 0, 0, 4096, 255, 4096, 0) + bytes(24)
        if kind in (OPENDIR, ACCESS):
            return 0, bytes(16) if kind == OPENDIR else b""
        return errno.ENOSYS, b""

    def attributes(self, node):
        mode = stat.S_IFDIR | 0o700 if node == 1 else stat.S_IFREG | 0o600
        return struct.pack("<QQQQQQIIIIIIIIII", node, 0, 0, 0, 0, 0, 0, 0, 0, mode, 2 if node == 1 else 1, os.getuid(), os.getgid(), 0, 4096, 0)

    def die(self):
        self.is_dead = True

    def live(self):
        self.is_dead, waiting, self.waiting = False, self.waiting, []
        for call in waiting:
            self.answer(call)

    def close(self):
        self.live()
        subprocess.run(["fusermount3", "-u", "-z", str(self.path)], stderr=subprocess.DEVNULL)
